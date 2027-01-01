// Busca por voz no PC. A janela do programa não tem reconhecimento de voz, e um reconhecedor junto pesaria centenas de MB.
// Então quem ouve é o navegador da pessoa (Chrome ou Edge): o programa abre uma janelinha com voz.html, do nosso site, e
// recebe de volta só o texto, por um endereço que existe só dentro do computador (127.0.0.1), com uma chave sorteada a
// cada vez, e que fecha assim que o texto chega.
use crate::registra;
use serde_json::{json, Value};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};
use tauri::{Emitter, Manager};

const PAGINA: &str = "https://lucniemann.github.io/chiptune-player/voz.html";
/// cada pedido tem um número: o texto de um pedido antigo ou cancelado é jogado fora
static PEDIDO: AtomicU32 = AtomicU32::new(0);

fn sorteio() -> String {
    use std::hash::{BuildHasher, Hasher};
    (0..2).map(|_| format!("{:016x}", std::collections::hash_map::RandomState::new().build_hasher().finish())).collect()
}

/// Chrome ou Edge, que têm o reconhecimento de voz
fn navegadores() -> Vec<std::path::PathBuf> {
    #[allow(unused_mut)]
    let mut v: Vec<std::path::PathBuf> = vec![];
    #[cfg(windows)]
    for fim in ["Google\\Chrome\\Application\\chrome.exe", "Microsoft\\Edge\\Application\\msedge.exe"] {
        for raiz in ["ProgramFiles", "ProgramFiles(x86)", "ProgramW6432", "LOCALAPPDATA"] {
            if let Some(r) = std::env::var_os(raiz) { v.push(std::path::Path::new(&r).join(fim)); }
        }
    }
    #[cfg(target_os = "macos")]
    for p in ["/Applications/Google Chrome.app/Contents/MacOS/Google Chrome", "/Applications/Microsoft Edge.app/Contents/MacOS/Microsoft Edge"] { v.push(p.into()); }
    #[cfg(all(unix, not(target_os = "macos")))]
    for n in ["google-chrome-stable", "google-chrome", "microsoft-edge-stable", "microsoft-edge"] {
        for d in std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()) { v.push(d.join(n)); }
    }
    v.retain(|p| p.is_file());
    v
}

fn roda(mut c: std::process::Command) -> bool {
    // AppImage: as bibliotecas de dentro do pacote não servem para o navegador
    #[cfg(target_os = "linux")]
    if std::env::var_os("APPIMAGE").is_some() {
        for k in ["LD_LIBRARY_PATH", "LD_PRELOAD", "GTK_PATH", "GTK_EXE_PREFIX", "GTK_DATA_PREFIX", "GTK_IM_MODULE_FILE", "GDK_PIXBUF_MODULE_FILE", "GIO_EXTRA_MODULES", "GSETTINGS_SCHEMA_DIR", "GST_PLUGIN_PATH", "GST_PLUGIN_SYSTEM_PATH", "GST_PLUGIN_SYSTEM_PATH_1_0", "PYTHONHOME", "PYTHONPATH"] { c.env_remove(k); }
    }
    c.stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null());
    match c.spawn() { Ok(mut f) => { std::thread::spawn(move || { let _ = f.wait(); }); true } Err(e) => { registra(&format!("voz: {}", e)); false } }
}

fn abre(url: &str) -> bool {
    for n in navegadores() {
        let mut c = std::process::Command::new(&n);
        c.arg(format!("--app={}", url)).arg("--window-size=440,420");
        if roda(c) { return true; }
    }
    // outro navegador: abre no padrão do sistema (no Mac, o Safari também reconhece voz; sem reconhecimento, a página avisa)
    #[cfg(windows)]
    { let mut c = std::process::Command::new("rundll32"); c.args(["url.dll,FileProtocolHandler", url]); return roda(c); }
    #[cfg(target_os = "macos")]
    { let mut c = std::process::Command::new("open"); c.arg(url); return roda(c); }
    #[cfg(all(unix, not(target_os = "macos")))]
    { let mut c = std::process::Command::new("xdg-open"); c.arg(url); return roda(c); }
}

/// lê um pedido do navegador; Some(resultado) se for o nosso, com a chave certa
fn atende(mut s: TcpStream, chave: &str) -> Option<Value> {
    let _ = s.set_nonblocking(false);
    let _ = s.set_read_timeout(Some(Duration::from_secs(2)));
    let _ = s.set_write_timeout(Some(Duration::from_secs(2)));
    let (mut b, mut t) = (Vec::new(), [0u8; 2048]);
    while b.len() < 16384 && !b.windows(4).any(|w| w == b"\r\n\r\n") {
        match s.read(&mut t) { Ok(0) | Err(_) => break, Ok(n) => b.extend_from_slice(&t[..n]) }
    }
    let txt = String::from_utf8_lossy(&b).to_string();
    let alvo = txt.lines().next().unwrap_or("").strip_prefix("GET ").and_then(|l| l.split(' ').next()).unwrap_or("").to_string();
    let r = alvo.strip_prefix(&format!("/{}?r=", chave)).and_then(|q| serde_json::from_str::<Value>(&crate::desfazer_url(q)).ok()).map(limpo);
    let (st, corpo) = if r.is_some() { ("200 OK", "<!DOCTYPE html><meta charset=utf-8><title>Chiptune Player</title><body style=\"background:#050a05;color:#9fe89f;font:15px sans-serif;text-align:center;padding-top:40px\"><script>window.close()</script>Pronto, pode fechar esta janela.<br>Done, you can close this window.") } else { ("404 Not Found", "") };
    let _ = write!(s, "HTTP/1.1 {}\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nCache-Control: no-store\r\nReferrer-Policy: no-referrer\r\nConnection: close\r\n\r\n{}", st, corpo.len(), corpo);
    let _ = s.flush();
    r
}

/// só o que interessa, com tamanho limitado: {t: [textos], l: idioma}
fn limpo(v: Value) -> Value {
    let t: Vec<String> = v["t"].as_array().map(|a| a.iter().filter_map(|x| x.as_str()).take(8).map(|x| x.chars().filter(|c| !c.is_control()).take(200).collect()).collect()).unwrap_or_default();
    json!({ "t": t, "l": if v["l"].as_str() == Some("pt-BR") { "pt-BR" } else { "en-US" } })
}

/// abre a janelinha e espera o texto, que chega pelo aviso "rg-voz" ({id, t, l}; t vazio = desistiu ou passou do tempo)
#[tauri::command(async)]
pub fn voz_ouvir(lingua: String, pt: bool, skin: String, app: tauri::AppHandle) -> Result<u32, String> {
    let id = PEDIDO.fetch_add(1, Ordering::SeqCst).wrapping_add(1);
    let srv = TcpListener::bind("127.0.0.1:0").map_err(|e| e.to_string())?;
    srv.set_nonblocking(true).map_err(|e| e.to_string())?;
    let porta = srv.local_addr().map_err(|e| e.to_string())?.port();
    let chave = sorteio();
    let skin: String = skin.chars().filter(|c| c.is_ascii_alphanumeric()).take(20).collect();
    #[allow(unused_mut)]
    let mut pagina = PAGINA.to_string();
    #[cfg(debug_assertions)]   // teste: a página do próprio computador
    if let Ok(p) = std::env::var("RG_VOZ_PAGINA") { pagina = p; }
    let url = format!("{}#porta={}&chave={}&lingua={}&l={}&skin={}", pagina, porta, chave, if lingua == "pt-BR" { "pt-BR" } else { "en-US" }, if pt { "pt" } else { "en" }, skin);
    if !abre(&url) { return Err("sem navegador".into()); }
    std::thread::spawn(move || {
        let t0 = Instant::now();
        let mut r = json!({ "t": [], "l": lingua });
        // mesmo cancelado continua atendendo, só para a janelinha fechar direito se a pessoa ainda falar nela
        while t0.elapsed() < Duration::from_secs(600) {
            match srv.accept() {
                Ok((s, _)) => if let Some(v) = atende(s, &chave) { r = v; break; },
                Err(_) => std::thread::sleep(Duration::from_millis(40)),
            }
        }
        if PEDIDO.load(Ordering::SeqCst) != id { return; }
        r["id"] = json!(id);
        if let Some(w) = app.get_webview_window("main") { let _ = w.set_focus(); }
        let _ = app.emit("rg-voz", r);
    });
    Ok(id)
}

/// desistiu: para de esperar
#[tauri::command]
pub fn voz_parar() { PEDIDO.fetch_add(1, Ordering::SeqCst); }
