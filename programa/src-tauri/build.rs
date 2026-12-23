// Compila o motor de som (programa/motor, CMake) e liga todas as bibliotecas dele ao programa.
fn main() {
    let alvo = std::env::var("TARGET").unwrap();
    let mut cfg = cmake::Config::new("../motor");
    cfg.profile("Release").build_target("rgmotor_todas");
    // Windows (MSVC): o pacote cmake do Rust troca as opções do modo Release e perde o /O2: sem isto, todos os motores
    // de som saem SEM otimização nenhuma (o SID ficava várias vezes mais lento que no Linux)
    if alvo.contains("msvc") {
        cfg.define("CMAKE_C_FLAGS_RELEASE", "/MD /O2 /Ob3 /DNDEBUG").define("CMAKE_CXX_FLAGS_RELEASE", "/MD /O2 /Ob3 /EHsc /DNDEBUG");
    }
    if alvo.contains("android") {
        // Android: o toolchain do NDK (Tauri passa NDK_HOME), Android 8 (API 26) e a biblioteca C++ estática
        let ndk = std::env::var("NDK_HOME").or_else(|_| std::env::var("ANDROID_NDK_HOME")).expect("NDK_HOME");
        let abi = if alvo.starts_with("aarch64") { "arm64-v8a" } else if alvo.starts_with("armv7") { "armeabi-v7a" } else if alvo.starts_with("i686") { "x86" } else { "x86_64" };
        cfg.define("CMAKE_TOOLCHAIN_FILE", format!("{}/build/cmake/android.toolchain.cmake", ndk))
            .define("ANDROID_ABI", abi).define("ANDROID_PLATFORM", "android-26").define("ANDROID_STL", "c++_static");
    }
    let dst = cfg.build();
    let b = dst.join("build");
    // as bibliotecas estáticas ficam espalhadas pelas pastas do CMake: liga todas as que achar
    let mut achou = vec![];
    fn procura(d: &std::path::Path, v: &mut Vec<std::path::PathBuf>) {
        if let Ok(rd) = std::fs::read_dir(d) {
            for e in rd.flatten() {
                let p = e.path();
                if p.is_dir() { if !p.ends_with("CMakeFiles") { procura(&p, v); } }
                else if let Some(x) = p.extension() { if x == "a" || x == "lib" { v.push(p); } }
            }
        }
    }
    procura(&b, &mut achou);
    let mut dirs = std::collections::BTreeSet::new();
    let mut nomes = vec![];
    for p in &achou {
        dirs.insert(p.parent().unwrap().to_path_buf());
        let s = p.file_stem().unwrap().to_string_lossy().to_string();
        let n = if p.extension().unwrap() == "a" { s.trim_start_matches("lib").to_string() } else { s };
        nomes.push(n);
    }
    for d in dirs { println!("cargo:rustc-link-search=native={}", d.display()); }
    // a ordem importa no GCC: as ligações (rg_*) antes das bibliotecas de terceiros
    nomes.sort_by_key(|n| if n.starts_with("rg_") && n != "rg_z" { 0 } else if n == "rg_z" { 2 } else { 1 });
    let gnu = !alvo.contains("msvc") && !alvo.contains("apple");
    if gnu { println!("cargo:rustc-link-arg=-Wl,--start-group"); }
    for n in &nomes { println!("cargo:rustc-link-lib=static={}", n); }
    if gnu { println!("cargo:rustc-link-arg=-Wl,--end-group"); }
    if alvo.contains("linux") && !alvo.contains("android") { println!("cargo:rustc-link-lib=dylib=stdc++"); }
    // Android: a biblioteca C++ estática do NDK (o clang do NDK acha ela sozinho no sysroot)
    if alvo.contains("android") { println!("cargo:rustc-link-arg=-lc++_static"); println!("cargo:rustc-link-arg=-lc++abi"); }
    if alvo.contains("apple") { println!("cargo:rustc-link-lib=dylib=c++"); }
    println!("cargo:rerun-if-changed=../motor/CMakeLists.txt");
    println!("cargo:rerun-if-changed=../motor/ligacoes");
    println!("cargo:rerun-if-changed=../motor/fontes");
    println!("cargo:rerun-if-env-changed=RG_LOJA");
    tauri_build::build()
}
