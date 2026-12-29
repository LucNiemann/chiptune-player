// Chiptune Player (programa) — o motor do Furnace (fork do Registro Gamer, tocador sem interface "rgfurnace").
// Fica numa biblioteca à parte (librgfurnace.so / rgfurnace.dll), carregada quando a primeira música de tracker
// toca: o Furnace traz os próprios núcleos de chip, que têm os mesmos nomes dos do libvgm e do Game Music Emu.
use libloading::{Library, Symbol};
use std::ffi::{c_char, c_double, c_float, c_int, CStr, CString};
use std::path::PathBuf;
use std::sync::OnceLock;

pub struct Fur {
    _lib: Library,
    /// onda de cada canal: (render, saída, salto). Não existe na biblioteca antiga
    pub scope: Option<(unsafe extern "C" fn(c_int) -> c_int, unsafe extern "C" fn() -> *mut c_float, unsafe extern "C" fn(c_double))>,
    pub init: unsafe extern "C" fn(c_int) -> c_int,
    pub load: unsafe extern "C" fn(*const u8, c_int, *const c_char) -> c_int,
    pub error: unsafe extern "C" fn() -> *const c_char,
    pub subsongs: unsafe extern "C" fn() -> c_int,
    pub subsong: unsafe extern "C" fn(c_int) -> c_int,
    pub seek: unsafe extern "C" fn(c_double) -> c_double,
    pub render: unsafe extern "C" fn(*mut c_float, *mut c_float, c_int) -> c_int,
    pub times: unsafe extern "C" fn(*mut c_double),
    pub info: unsafe extern "C" fn(c_int) -> *const c_char,
    pub channels: unsafe extern "C" fn() -> c_int,
    pub channel_name: unsafe extern "C" fn(c_int) -> *const c_char,
    pub mute: unsafe extern "C" fn(c_int, c_int),
    pub gain: Option<unsafe extern "C" fn(c_int, c_float)>,   // volume do canal (não existe na biblioteca antiga)
}
unsafe impl Send for Fur {}
unsafe impl Sync for Fur {}

/// onde procurar a biblioteca (o programa preenche com a pasta de recursos ao iniciar)
pub static PASTAS: OnceLock<Vec<PathBuf>> = OnceLock::new();
static FUR: OnceLock<Result<Fur, String>> = OnceLock::new();
static mut INICIADO: i32 = 0;

fn nome() -> &'static str {
    if cfg!(target_os = "windows") { "rgfurnace.dll" } else if cfg!(target_os = "macos") { "librgfurnace.dylib" } else { "librgfurnace.so" }
}

fn abrir() -> Result<Fur, String> {
    let mut tentativas: Vec<PathBuf> = vec![];
    if let Ok(p) = std::env::var("RG_FURNACE_LIB") { tentativas.push(p.into()); }
    if let Some(ps) = PASTAS.get() { for p in ps { tentativas.push(p.join(nome())); } }
    // os ajudantes (--rg-volume, --rg-onda, --rg-canais) não passam pela janela: o programa avisa a pasta por aqui
    if let Ok(r) = std::env::var("RG_RECURSOS") { let r = PathBuf::from(r); tentativas.push(r.join("rgfurnace").join(nome())); tentativas.push(r.join(nome())); }
    if let Ok(e) = std::env::current_exe() { if let Some(d) = e.parent() { tentativas.push(d.join(nome())); } }
    tentativas.push(nome().into());   // Android: vem dentro do APK (jniLibs), o sistema acha pelo nome
    let mut erro = String::new();
    for t in tentativas {
        if t.components().count() > 1 && !t.exists() { continue; }
        match unsafe { Library::new(&t) } {
            Ok(lib) => unsafe {
                macro_rules! f { ($n:literal) => {{ let s: Symbol<_> = lib.get($n).map_err(|e| format!("{}: {}", String::from_utf8_lossy($n), e))?; *s }}; }
                let gain: Option<unsafe extern "C" fn(c_int, c_float)> = lib.get::<unsafe extern "C" fn(c_int, c_float)>(b"rgf_gain").ok().map(|s| *s);
                let scope = match (lib.get::<unsafe extern "C" fn(c_int) -> c_int>(b"rgf_scope_render"), lib.get::<unsafe extern "C" fn() -> *mut c_float>(b"rgf_scope_out"), lib.get::<unsafe extern "C" fn(c_double)>(b"rgf_scope_seek")) {
                    (Ok(a), Ok(b), Ok(c)) => Some((*a, *b, *c)), _ => None };
                let fur = Fur {
                    gain, scope,
                    init: f!(b"rgf_init"), load: f!(b"rgf_load"), error: f!(b"rgf_error"), subsongs: f!(b"rgf_subsongs"),
                    subsong: f!(b"rgf_subsong"), seek: f!(b"rgf_seek"), render: f!(b"rgf_render"), times: f!(b"rgf_times"),
                    info: f!(b"rgf_info"), channels: f!(b"rgf_channels"), channel_name: f!(b"rgf_channel_name"), mute: f!(b"rgf_mute"),
                    _lib: lib,
                };
                crate::registra(&format!("Furnace carregado: {}", t.display()));
                return Ok(fur);
            },
            Err(e) => { erro = format!("{} ({})", e, t.display()); }
        }
    }
    Err(format!("motor do Furnace não encontrado: {}", erro))
}

/// o Furnace pronto na taxa sr (carrega a biblioteca na primeira vez)
pub fn furnace(sr: u32) -> Result<&'static Fur, String> {
    let f = FUR.get_or_init(abrir).as_ref().map_err(|e| e.clone())?;
    unsafe {
        if INICIADO == 0 {
            if (f.init)(sr as c_int) == 0 { return Err("Furnace não iniciou".into()); }
            INICIADO = sr as i32;
        }
    }
    Ok(f)
}

pub fn texto(p: *const c_char) -> String { if p.is_null() { String::new() } else { unsafe { CStr::from_ptr(p) }.to_string_lossy().to_string() } }
pub fn cstr(s: &str) -> CString { CString::new(s.replace('\0', "")).unwrap_or_default() }
