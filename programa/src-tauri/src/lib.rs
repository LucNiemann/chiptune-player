// Chiptune Player (programa)
// Copyright (C) 2026 Luc Niemann — https://github.com/LucNiemann/chiptune-player
// SPDX-License-Identifier: GPL-3.0-or-later
// Licença GPL 3 com termos adicionais de crédito (seção 7): veja ADDITIONAL-TERMS.md no repositório.
//
// A janela é a mesma interface do Chiptune Player do site (ui/), e o som dos formatos de chip sai do motor
// nativo (motor.rs + player.rs). Os outros formatos (PSF, GSF, 2SF, USF, SSF, SNSF, Furnace, SAP, AHX,
// OpenMPT) continuam tocando pelos motores do player web dentro da janela, até ganharem versão nativa.
pub mod canais;
pub mod furnace;
pub mod gz;
pub mod motor;
pub mod player;
pub mod tempo;
pub mod pc;
#[cfg(desktop)]
mod joystick;
#[cfg(desktop)]
mod voz;   // busca por voz (PC)
pub mod online;   // Online Archive: os acervos da internet
#[cfg(windows)]
mod miniatura;   // Windows: botões na miniatura da barra de tarefas

/// diário do programa (as últimas mensagens): para achar problema no celular sem ferramenta de programador.
/// Na tela: tocar 5 vezes no número da versão, no canto de baixo.
static DIARIO: Mutex<std::collections::VecDeque<String>> = Mutex::new(std::collections::VecDeque::new());
pub fn registra(m: &str) {
    eprintln!("{}", m);
    let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    if let Ok(mut d) = DIARIO.lock() { if d.len() >= 300 { d.pop_front(); } d.push_back(format!("{:02}:{:02}:{:02} {}", (t / 3600 + 21) % 24, t / 60 % 60, t % 60, m)); }
}
#[tauri::command]
fn diario() -> String { DIARIO.lock().map(|d| d.iter().cloned().collect::<Vec<_>>().join("\n")).unwrap_or_default() }

use motor::{Cls, Motor};
use player::{Evento, Player};
use serde_json::{json, Value};
use std::sync::Mutex;
use tauri::{Emitter, Manager};

// a música pedida por último (id) e a que foi medida (para terminar de medir depois que ela já estiver tocando)
struct Dados { musica: Vec<u8>, pdx: Option<(String, Vec<u8>)>, id: u32, medida: Option<std::sync::Arc<Vec<u8>>> }
/// abrir e medir mexem nos motores em C, que têm estado global: um de cada vez
static MOTORES: Mutex<()> = Mutex::new(());

/// bytes do arquivo (vêm crus, sem passar por JSON): 'musica' ou 'pdx' (samples do MDX), no cabeçalho rg-slot
/// (async = fora da linha da janela, como tudo que pode demorar: a janela nunca para esperando). Devolve o número do pedido.
#[tauri::command(async)]
fn nativo_dados(req: tauri::ipc::Request, dados: tauri::State<Mutex<Dados>>) -> Result<u32, String> {
    let tauri::ipc::InvokeBody::Raw(b) = req.body() else { return Err("esperava bytes".into()) };
    let slot = req.headers().get("rg-slot").and_then(|v| v.to_str().ok()).unwrap_or("musica").to_string();
    let mut d = dados.lock().unwrap();
    if slot == "pdx" {
        let nome = desfazer_url(req.headers().get("rg-nome").and_then(|v| v.to_str().ok()).unwrap_or(""));
        d.pdx = Some((nome, b.clone()));
    } else { d.musica = b.clone(); d.id = d.id.wrapping_add(1); }
    Ok(d.id)
}

/// o nome vem com encodeURIComponent (cabeçalho só aceita ASCII)
fn desfazer_url(s: &str) -> String {
    let b = s.as_bytes(); let mut o = Vec::with_capacity(b.len()); let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() { if let Ok(x) = u8::from_str_radix(&s[i + 1..i + 3], 16) { o.push(x); i += 3; continue; } }
        o.push(b[i]); i += 1;
    }
    String::from_utf8_lossy(&o).to_string()
}

fn info(p: &Player, voltas: u32) -> Value {
    let e = p.estado.lock().unwrap();
    match e.faixa.as_ref() {
        Some(f) => json!({"ok": true, "sr": e.sr, "cls": f.motor.cls.nome(), "voices": f.motor.vozes(), "numSubtunes": f.motor.num_subfaixas(),
            "subtune": f.motor.subfaixa(), "title": f.motor.titulo(), "durInfo": f.motor.dur_info(voltas, player::FADE_MS)}),
        None => json!({"ok": false}),
    }
}

/// o player nativo toca este formato? (a interface decide entre o nativo e o motor web)
#[tauri::command]
fn nativo_suporta(ext: String) -> bool { Cls::da_extensao(&ext).is_some() }

#[tauri::command(async)]
fn nativo_abrir(ext: String, nome: String, sub: i32, voltas: u32, id: Option<u32>, p: tauri::State<Player>, dados: tauri::State<Mutex<Dados>>, app: tauri::AppHandle) -> Result<Value, String> {
    #[cfg(not(desktop))]
    let _ = &app;
    let cls = Cls::da_extensao(&ext).ok_or("formato não suportado no player nativo")?;
    let _um = MOTORES.lock().unwrap_or_else(|e| e.into_inner());
    let (musica, pdx) = { let mut d = dados.lock().unwrap(); if id.map(|i| i != d.id).unwrap_or(false) { return Err("outra música foi pedida".into()); } (std::mem::take(&mut d.musica), d.pdx.take()) };
    registra(&format!("abrir {} ({}, {} bytes, faixa {})", nome, cls.nome(), musica.len(), sub));
    // (PC) guarda uma cópia para a forma de onda, calculada num processo à parte (pc.rs)
    #[cfg(desktop)]
    if let Some(u) = app.try_state::<pc::Ultima>() { *u.0.lock().unwrap() = Some((ext.clone(), nome.clone(), sub, musica.clone())); }
    if let Err(e) = p.abrir(cls, musica, &nome, sub, voltas, pdx) { registra(&format!("erro ao abrir: {}", e)); return Err(e); }
    Ok(info(&p, voltas))
}

/// normalização de volume: mede a música que está em `nativo_dados` (sem tirar de lá: o nativo_abrir vem depois) tocando
/// sem som, o mais rápido possível, até `ms`; a faixa que estava tocando para (os motores em C têm estado global)
/// teto: tempo máximo de espera (ms). Se não der tempo, volta "cortada" e o nativo_volume termina a conta com a música tocando
#[tauri::command(async)]
fn nativo_medir(ext: String, nome: String, sub: i32, ms: f64, teto: Option<f64>, id: Option<u32>, p: tauri::State<Player>, dados: tauri::State<Mutex<Dados>>) -> Result<Value, String> {
    let cls = Cls::da_extensao(&ext).ok_or("formato não suportado no player nativo")?;
    let _um = MOTORES.lock().unwrap_or_else(|e| e.into_inner());
    let (musica, pdx) = { let mut d = dados.lock().unwrap(); if id.map(|i| i != d.id).unwrap_or(false) { return Err("outra música foi pedida".into()); } d.medida = Some(std::sync::Arc::new(d.musica.clone())); (d.musica.clone(), d.pdx.clone()) };
    p.parar();
    let sr = p.estado.lock().unwrap().sr;
    let t0 = std::time::Instant::now();
    let mut m = Motor::abrir(cls, musica, &nome, sub, 1, sr, pdx, p.pasta.clone())?;
    let (p90, pico, secs, cortada) = m.medir_volume(ms.clamp(1000.0, 300000.0), sr as f64, teto.map(|t| std::time::Duration::from_millis(t.max(0.0) as u64)));
    drop(m);
    registra(&format!("volume medido: {} ({:?} LUFS, pico {:.1} dB, {:.0} s em {} ms)", nome, p90.map(|v| (v * 10.0).round() / 10.0), pico, secs, t0.elapsed().as_millis()));
    Ok(serde_json::json!({ "p90": p90, "peakDb": pico, "secs": secs, "cortada": cortada }))
}

/// termina a medida de volume num processo à parte, com a música já tocando (só no PC)
#[tauri::command]
async fn nativo_volume(ext: String, nome: String, sub: i32, ms: f64, p: tauri::State<'_, Player>, dados: tauri::State<'_, Mutex<Dados>>) -> Result<Value, String> {
    let Some(d) = dados.lock().unwrap().medida.clone() else { return Err("nada para medir".into()) };
    #[cfg(not(desktop))]
    { let _ = (ext, nome, sub, ms, p, d); return Err("só no PC".into()); }
    #[cfg(desktop)]
    {
        let pasta = p.pasta.clone();
        let s = tauri::async_runtime::spawn_blocking(move || pc::ajudante("volume", &d, &[ext, nome, sub.to_string(), format!("{}", ms), pasta.display().to_string()], 90)).await.map_err(|e| e.to_string())??;
        serde_json::from_str(s.trim()).map_err(|_| "não mediu".to_string())
    }
}

/// o processo à parte (--rg-volume arquivo ext nome sub ms pasta)
pub fn volume_cli(a: &[String]) {
    pc::baixa_prioridade();
    let g = |i: usize| a.get(i).cloned().unwrap_or_default();
    let Some(cls) = Cls::da_extensao(&g(1)) else { return };
    let d = std::fs::read(g(0)).unwrap_or_default();
    let Ok(mut m) = Motor::abrir(cls, d, &g(2), g(3).parse().unwrap_or(0), 1, 44100, None, g(5).into()) else { return };
    let (p90, pico, secs, _) = m.medir_volume(g(4).parse().unwrap_or(120000.0), 44100.0, None);
    println!("{}", json!({ "p90": p90, "peakDb": pico, "secs": secs }));
}

/// um quadro da tela, tudo do mesmo instante: [amostras, canais, janela, RMS e, RMS d, pico e, pico d, 0], as amostras (mono),
/// a fração do gatilho de cada canal e a janela de cada canal, em f32 cru. Canais: -1 = abrindo, 0 = não separa
#[tauri::command(async)]
fn nativo_quadro(n: usize, canais: bool, p: tauri::State<Player>) -> Result<tauri::ipc::Response, String> {
    let (v, nv, ag) = p.quadro(n.min(16384));
    let j = match (canais, ag) { (true, Some(a)) => canais::quadro(&a), _ => canais::Janela { n: 0, frac: vec![], dados: vec![] } };
    let cab = [v.len() as f32, j.n as f32, canais::W as f32, nv[0], nv[1], nv[2], nv[3], 0.0];
    let mut b = Vec::with_capacity((8 + v.len() + j.frac.len() + j.dados.len()) * 4);
    for x in cab.iter().chain(&v).chain(&j.frac).chain(&j.dados) { b.extend_from_slice(&x.to_le_bytes()); }
    Ok(tauri::ipc::Response::new(b))
}

/// comandos: {op: dur|seek|pause|resume|stop|volume|eq|mask|sub|loops|speed|info, ...}
/// fora da linha da janela (async): o avanço do SID leva um tempo e a janela não pode parar enquanto isso
#[tauri::command(async)]
fn nativo_cmd(c: Value, p: tauri::State<Player>, ult: tauri::State<pc::Ultima>) -> Result<Value, String> {
    let op = c["op"].as_str().unwrap_or("");
    let num = |k: &str| c[k].as_f64().unwrap_or(0.0);
    match op {
        "dur" => { let mut e = p.estado.lock().unwrap(); if let Some(f) = e.faixa.as_mut() { f.set_duracao(num("durMs"), c["own"].as_bool().unwrap_or(false), num("report"), num("fadeMs")); } }
        "seek" => p.buscar(num("ms")),
        "pause" => p.pausar(true),
        "resume" => p.pausar(false),
        "stop" => p.parar(),
        "volume" => { p.estado.lock().unwrap().volume = num("level").clamp(0.0, 4.0) as f32; }
        "eq" => {
            let bs: Vec<(f64, f64, f64)> = c["bands"].as_array().map(|a| a.iter().filter_map(|b| Some((b[0].as_f64()?, b[1].as_f64()?, b[2].as_f64()?))).collect()).unwrap_or_default();
            p.eq(c["on"].as_bool().unwrap_or(false), num("pre"), &bs);
        }
        "mask" => {
            let m: Vec<bool> = c["mask"].as_array().map(|a| a.iter().map(|v| v.as_bool().unwrap_or(true)).collect()).unwrap_or_default();
            let mut e = p.estado.lock().unwrap(); if let Some(f) = e.faixa.as_mut() { f.motor.set_mascara(&m); }
        }
        // volume de cada canal: {gain: [1, 0.5, ...]} (1 = normal; o que faltar = 1)
        "gain" => {
            let g: Vec<f32> = c["gain"].as_array().map(|a| a.iter().map(|v| v.as_f64().unwrap_or(1.0) as f32).collect()).unwrap_or_default();
            let mut e = p.estado.lock().unwrap(); if let Some(f) = e.faixa.as_mut() { f.motor.set_ganhos(&g); }
        }
        // USF e V2M: que vozes já tocaram (bits); null nos outros formatos
        "usadas" => { let e = p.estado.lock().unwrap(); return Ok(json!({"usadas": e.faixa.as_ref().and_then(|f| f.motor.vozes_usadas())})); }
        "sub" => { if let Some(u) = ult.0.lock().unwrap().as_mut() { u.2 = num("index") as i32; } p.subfaixa(num("index") as i32); return Ok(info(&p, num("loops").max(1.0) as u32)); }
        "loops" => { let mut e = p.estado.lock().unwrap(); if let Some(f) = e.faixa.as_mut() { f.voltas = num("count").max(1.0) as u32; f.motor.set_voltas(f.voltas); } }
        "speed" => { let e = p.estado.lock().unwrap(); if let Some(f) = e.faixa.as_ref() { f.motor.set_velocidade(num("v")); } }
        "tempo" => {
            // velocidade e tom (WSOLA + reamostragem, tempo.rs); o que já estava pronto (0,3 s) toca como estava
            let (sp, se) = (num("speed"), num("semis"));
            let mut e = p.estado.lock().unwrap();
            if (e.tempo.speed - sp.clamp(0.25, 4.0)).abs() > 1e-6 || (e.tempo.semis - se).abs() > 1e-6 { e.tempo.set(sp, se); }
        }
        "info" => return Ok(info(&p, num("loops").max(1.0) as u32)),
        _ => return Err(format!("comando desconhecido: {}", op)),
    }
    Ok(json!({"tocado": p.tocados(), "pronto": p.prontos()}))
}

/// as últimas n amostras que estão saindo na caixa de som (mono, antes do volume), em f32 cru
#[tauri::command]
fn nativo_amostras(n: usize, p: tauri::State<Player>) -> tauri::ipc::Response {
    let v = p.amostras(n.min(16384));
    let mut b = Vec::with_capacity(v.len() * 4);
    for x in v { b.extend_from_slice(&x.to_le_bytes()); }
    tauri::ipc::Response::new(b)
}

/// níveis esquerdo e direito para o VU meter
#[tauri::command]
fn nativo_niveis(p: tauri::State<Player>) -> [f32; 4] { p.niveis() }

/// arquivos passados ao abrir o programa (duplo clique num .nsf, "Abrir com...")
#[tauri::command]
fn arquivos_iniciais() -> Vec<String> {
    std::env::args().skip(1).filter(|a| !a.starts_with('-') && std::path::Path::new(a).is_file()).collect()
}

/// lê um arquivo do computador (para a lista LOCAL e o duplo clique)
#[tauri::command(async)]
fn ler_arquivo(caminho: String) -> Result<tauri::ipc::Response, String> {
    std::fs::read(&caminho).map(tauri::ipc::Response::new).map_err(|e| e.to_string())
}

/// grava um download (áudio convertido, arquivo com tags) em Downloads/Chiptune Player; devolve o caminho
#[tauri::command(async)]
fn salvar_arquivo(req: tauri::ipc::Request, app: tauri::AppHandle) -> Result<String, String> {
    let tauri::ipc::InvokeBody::Raw(b) = req.body() else { return Err("esperava bytes".into()) };
    let nome = desfazer_url(req.headers().get("rg-nome").and_then(|v| v.to_str().ok()).unwrap_or("arquivo"));
    let nome: String = nome.chars().map(|c| if "/\\:*?\"<>|".contains(c) || c.is_control() { '_' } else { c }).collect();
    // no PC a pessoa escolhe onde salvar (janela "Salvar como" do sistema): grava exatamente ali
    if let Some(c) = req.headers().get("rg-caminho").and_then(|v| v.to_str().ok()) {
        let c = std::path::PathBuf::from(desfazer_url(c));
        // por cima de um arquivo que já existe (editor de tags): grava ao lado e troca no fim, para nunca ficar pela metade
        let ao_lado = c.with_file_name(format!("{}.rgnovo", c.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default()));
        let trocou = c.exists() && std::fs::write(&ao_lado, b).and_then(|_| std::fs::rename(&ao_lado, &c)).is_ok();
        if !trocou { let _ = std::fs::remove_file(&ao_lado); std::fs::write(&c, b).map_err(|e| format!("{} ({})", e, c.display()))?; }
        return Ok(c.display().to_string());
    }
    let base = pasta_downloads(&app).join("Chiptune Player");
    std::fs::create_dir_all(&base).map_err(|e| format!("{} ({})", e, base.display()))?;
    let (raiz, ext) = match nome.rfind('.') { Some(i) if i > 0 => (nome[..i].to_string(), nome[i..].to_string()), _ => (nome.clone(), String::new()) };
    let mut c = base.join(&nome);
    let mut k = 2;
    while c.exists() { c = base.join(format!("{} ({}){}", raiz, k, ext)); k += 1; }
    std::fs::write(&c, b).map_err(|e| format!("{} ({})", e, c.display()))?;
    Ok(c.display().to_string())
}

/// pasta sugerida na janela "Salvar como" (Downloads/Chiptune Player, criada se faltar)
#[tauri::command]
fn pasta_salvar(app: tauri::AppHandle) -> String {
    let base = pasta_downloads(&app).join("Chiptune Player");
    let _ = std::fs::create_dir_all(&base);
    base.display().to_string()
}

/// a janela já abriu e se ajustou (os redimensionamentos do início não são escolha da pessoa)
static JANELA_PRONTA: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// tamanho da janela guardado (pixels lógicos) em janela.json, na pasta de configurações do programa
#[allow(dead_code)]
fn janela_lida(app: &tauri::AppHandle) -> Option<(f64, f64)> {
    let c = app.path().app_config_dir().ok()?.join("janela.json");
    let v: Value = serde_json::from_slice(&std::fs::read(c).ok()?).ok()?;
    let (w, h) = (v["w"].as_f64()?, v["h"].as_f64()?);
    if w > 100.0 && h > 100.0 { Some((w, h)) } else { None }
}
#[allow(dead_code)]
fn janela_grava(app: &tauri::AppHandle, w: f64, h: f64) {
    if let Ok(d) = app.path().app_config_dir() {
        let _ = std::fs::create_dir_all(&d);
        let _ = std::fs::write(d.join("janela.json"), json!({"w": w.round(), "h": h.round()}).to_string());
    }
}

fn pasta_downloads(app: &tauri::AppHandle) -> std::path::PathBuf {
    #[cfg(target_os = "android")]
    { let _ = app; let p = std::path::PathBuf::from("/storage/emulated/0/Download"); if p.is_dir() { return p; } }
    app.path().download_dir().or_else(|_| app.path().home_dir()).unwrap_or_else(|_| std::env::temp_dir())
}

/// conteúdo de uma pasta (uma camada): pastas e arquivos, para abrir pastas inteiras de música
#[tauri::command(async)]
fn listar_pasta(caminho: String) -> Result<Value, String> {
    let mut dirs = vec![]; let mut arqs = vec![];
    for e in std::fs::read_dir(&caminho).map_err(|e| e.to_string())?.flatten() {
        let n = e.file_name().to_string_lossy().to_string();
        if n.starts_with('.') { continue; }
        let t = match e.file_type() { Ok(t) => t, Err(_) => continue };
        let t = if t.is_symlink() { match std::fs::metadata(e.path()) { Ok(m) => m.file_type(), Err(_) => continue } } else { t };
        if t.is_dir() { dirs.push(n); } else if t.is_file() { arqs.push(json!({"n": n, "t": e.metadata().map(|m| m.len()).unwrap_or(0)})); }
    }
    dirs.sort_by_key(|a| a.to_lowercase());
    arqs.sort_by_key(|a| a["n"].as_str().unwrap_or("").to_lowercase());
    Ok(json!({"dirs": dirs, "arqs": arqs}))
}

/// pastas para começar a escolher: a pasta pessoal, Música, Downloads e (no celular) o armazenamento
#[tauri::command]
fn pastas_iniciais(app: tauri::AppHandle) -> Value {
    let mut v = vec![];
    #[cfg(target_os = "android")]
    { for p in ["/storage/emulated/0/Music", "/storage/emulated/0/Download", "/storage/emulated/0"] { if std::path::Path::new(p).is_dir() { v.push(p.to_string()); } } }
    let pp = app.path();
    for p in [pp.audio_dir(), pp.download_dir(), pp.home_dir()] { if let Ok(p) = p { if p.is_dir() { let s = p.display().to_string(); if !v.contains(&s) { v.push(s); } } } }
    // Batocera, RetroPie e pen drives: as pastas de lá primeiro
    #[cfg(target_os = "linux")]
    {
        let casa = std::env::var("HOME").unwrap_or_default();
        let mut mais: Vec<String> = ["/userdata/music", "/userdata/roms", &format!("{}/RetroPie/roms", casa), "/media", "/run/media"].iter().map(|s| s.to_string()).collect();
        mais.retain(|p| std::path::Path::new(p).is_dir() && !v.contains(p)); mais.append(&mut v); v = mais;
    }
    json!(v)
}

/// teclas de mídia do teclado e o painel de mídia do sistema (Windows: controles de mídia; Linux: MPRIS)
#[cfg(desktop)]
pub struct Midia(Mutex<Option<souvlaki::MediaControls>>);
#[cfg(desktop)]
unsafe impl Send for Midia {}
#[cfg(desktop)]
unsafe impl Sync for Midia {}

#[cfg(desktop)]
fn iniciar_midia(app: &tauri::App) -> Midia {
    use souvlaki::{MediaControlEvent, MediaControls, PlatformConfig};
    #[cfg(target_os = "windows")]
    let hwnd = app.get_webview_window("main").and_then(|w| w.hwnd().ok()).map(|h| h.0 as *mut std::ffi::c_void);
    #[cfg(not(target_os = "windows"))]
    let hwnd = None;
    let cfg = PlatformConfig { display_name: "Chiptune Player", dbus_name: "chiptune_player", hwnd };
    let mc = match MediaControls::new(cfg) { Ok(mut m) => {
        let h = app.handle().clone();
        let _ = m.attach(move |e: MediaControlEvent| {
            let a = match e {
                MediaControlEvent::Play => "play", MediaControlEvent::Pause => "pause", MediaControlEvent::Toggle => "toggle",
                MediaControlEvent::Next => "next", MediaControlEvent::Previous => "prev", MediaControlEvent::Stop => "pause",
                _ => return,
            };
            let _ = h.emit("rg-midia", a);
        });
        Some(m)
    } Err(e) => { eprintln!("teclas de mídia: {:?}", e); None } };
    Midia(Mutex::new(mc))
}

/// saídas de som do sistema (MAIS > Saída de áudio): a lista, a padrão e a escolhida (null = padrão)
#[tauri::command(async)]
fn saidas_audio() -> serde_json::Value {
    let (lista, padrao, atual) = player::saidas();
    serde_json::json!({ "lista": lista, "padrao": padrao, "atual": atual })
}
/// escolhe a saída de som pelo nome (vazio = a padrão do sistema)
#[tauri::command]
fn saida_audio(nome: Option<String>) { player::escolher_saida(nome); }

/// o que está tocando (para o painel de mídia do sistema)
#[tauri::command]
fn midia_info(title: String, artist: String, album: String, playing: bool, app: tauri::AppHandle) {
    #[cfg(desktop)]
    {
        use souvlaki::{MediaMetadata, MediaPlayback};
        if let Some(m) = app.try_state::<Midia>() {
            if let Ok(mut g) = m.0.lock() { if let Some(c) = g.as_mut() {
                let _ = c.set_metadata(MediaMetadata { title: Some(&title), artist: Some(&artist), album: Some(&album), ..Default::default() });
                let _ = c.set_playback(if playing { MediaPlayback::Playing { progress: None } } else { MediaPlayback::Paused { progress: None } });
            } }
        }
        pc::bandeja_dica(&app, &if title.is_empty() { String::new() } else if album.is_empty() { title.clone() } else { format!("{} — {}", title, album) });
        #[cfg(windows)]
        miniatura::estado(&app, playing);
    }
    #[cfg(not(desktop))]
    { let _ = (title, artist, album, playing, app); }
}

/// teste automático (variável RG_TESTE = arquivo .js rodado na janela): o script escreve aqui
#[tauri::command]
fn rg_log(msg: String) { println!("[ui] {}", msg); registra(&msg); }

// ── atualização: olha a última versão publicada no GitHub (Releases). Sozinha ao abrir e a cada 6 horas; ou na hora,
// em MAIS > Procurar atualização e no ícone da bandeja ──
#[cfg(desktop)]
static ATUALIZANDO: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
#[cfg(desktop)]
const PAGINA: &str = "https://github.com/LucNiemann/chiptune-player/releases/latest";

#[cfg(desktop)]
fn vigiar_atualizacao(app: tauri::AppHandle) {
    // Batocera: quem atualiza é o instalador de lá (a janela de aviso do sistema não atende o joystick)
    if std::env::var_os("RG_SEM_ATUALIZAR").is_some() { return; }
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_secs(6));
        let mut deixada = String::new();   // "Depois": não pergunta de novo a mesma versão até reabrir o programa
        loop {
            if let Some(v) = atualizar_agora(&app, false, &deixada) { deixada = v; }
            std::thread::sleep(std::time::Duration::from_secs(6 * 3600));
        }
    });
}

/// MAIS > Procurar atualização
#[tauri::command]
fn atualizar(app: tauri::AppHandle) {
    #[cfg(desktop)]
    std::thread::spawn(move || { atualizar_agora(&app, true, ""); });
    #[cfg(not(desktop))]
    let _ = app;
}

/// procura e, se a pessoa quiser, instala. Devolve a versão que ela deixou para depois.
#[cfg(desktop)]
pub(crate) fn atualizar_agora(app: &tauri::AppHandle, manual: bool, deixada: &str) -> Option<String> {
    use std::sync::atomic::Ordering;
    use tauri_plugin_dialog::{DialogExt, MessageDialogButtons, MessageDialogKind};
    use tauri_plugin_updater::UpdaterExt;
    if ATUALIZANDO.swap(true, Ordering::SeqCst) { return None; }
    struct Solta; impl Drop for Solta { fn drop(&mut self) { ATUALIZANDO.store(false, Ordering::SeqCst); } }
    let _solta = Solta;
    let pt = pc::pt();
    let aviso = |m: String, erro: bool| { app.dialog().message(m).title("Chiptune Player").kind(if erro { MessageDialogKind::Error } else { MessageDialogKind::Info }).show(|_| {}); };
    let achou = match app.updater() { Ok(up) => tauri::async_runtime::block_on(up.check()), Err(e) => Err(e) };
    let nova = match achou {
        Ok(Some(n)) => n,
        Ok(None) => {
            let v = app.package_info().version.to_string();
            if manual { aviso(if pt { format!("Você já está com a versão mais nova ({}).", v) } else { format!("You already have the latest version ({}).", v) }, false); }
            return None;
        }
        Err(e) => {
            registra(&format!("atualização: {}", e));
            if manual { aviso(if pt { format!("Não deu para procurar a atualização agora. Tente de novo daqui a pouco.\n\n({})", e) } else { format!("Could not check for updates now. Please try again later.\n\n({})", e) }, true); }
            return None;
        }
    };
    if !manual && nova.version == deixada { return None; }
    // versão portable: não tem instalador; abre a página para baixar o .zip novo
    let portatil = cfg!(windows) && std::env::current_exe().ok().and_then(|e| e.parent().map(|d| eh_portable(d))).unwrap_or(false);
    // o que mudou: português antes da linha "---", inglês depois
    let nt = nova.body.clone().unwrap_or_default(); let mut ps = nt.split("\n---\n"); let (a, b) = (ps.next().unwrap_or(""), ps.next());
    let novidades = if pt { a } else { b.unwrap_or("") }.trim().to_string();
    let novidades = if novidades.is_empty() { novidades } else { format!("\n\n{}", novidades) };
    let fim = match (portatil, pt) {
        (true, true) => "Esta é a versão portable: abrir a página para baixar a nova?", (true, false) => "This is the portable version: open the page to download the new one?",
        (_, true) => "Atualizar agora? O programa fecha, instala e abre de novo.", _ => "Update now? The program will close, install and reopen.",
    };
    let msg = if pt { format!("Tem uma versão nova do Chiptune Player: {} (você está com a {}).{}\n\n{}", nova.version, nova.current_version, novidades, fim) }
              else { format!("A new Chiptune Player version is available: {} (you have {}).{}\n\n{}", nova.version, nova.current_version, novidades, fim) };
    let (tx, rx) = std::sync::mpsc::channel();
    app.dialog().message(msg).title("Chiptune Player")
        .buttons(MessageDialogButtons::OkCancelCustom(if pt { "Atualizar" } else { "Update" }.into(), if pt { "Depois" } else { "Later" }.into()))
        .show(move |ok| { let _ = tx.send(ok); });
    if !rx.recv().unwrap_or(false) { return Some(nova.version.clone()); }
    if portatil {
        #[cfg(windows)]
        let _ = std::process::Command::new("rundll32").args(["url.dll,FileProtocolHandler", PAGINA]).spawn();
        #[cfg(not(windows))]
        let _ = PAGINA;
        return Some(nova.version.clone());
    }
    let (mut feito, mut ult) = (0u64, 101u64);
    let r = tauri::async_runtime::block_on(nova.download_and_install(|n, total| {
        feito += n as u64;
        let p = total.map(|t| feito * 100 / t.max(1)).unwrap_or(0).min(100);
        if p != ult { ult = p; let _ = app.emit("rg-atualiza", p as i64); }
    }, || {}));
    let _ = app.emit("rg-atualiza", -1i64);
    match r {
        Ok(()) => app.restart(),
        Err(e) => {
            registra(&format!("atualização: {}", e));
            aviso(if pt { format!("Não deu para instalar a atualização.\n\n({})\n\nDá para baixar em:\n{}", e, PAGINA) } else { format!("Could not install the update.\n\n({})\n\nYou can download it from:\n{}", e, PAGINA) }, true);
            Some(nova.version.clone())
        }
    }
}

/// teste do volume dos canais (--rg-ganhos arquivo ext nome sub segundos pasta): para cada canal, compara a música com ele
/// em 0, 0,5 e 2 e com ele mudo. Escreve uma linha por canal: índice, quanto ele soa (dB abaixo da música) e os erros
pub fn ganhos_cli(a: &[String]) {
    let (d, s) = (std::fs::read(&a[0]).unwrap(), a[4].parse::<f64>().unwrap());
    let toca = |f: &dyn Fn(&mut motor::Motor, usize), i: usize| -> Vec<f32> {
        let mut m = motor::Motor::abrir(Cls::da_extensao(&a[1]).unwrap(), d.clone(), &a[2], a[3].parse().unwrap(), 9, 44100, None, a[5].clone().into()).unwrap();
        m.set_indefinido(true); f(&mut m, i);
        let (mut l, mut r, mut o) = (vec![0f32; 1024], vec![0f32; 1024], vec![]);
        for _ in 0..(s * 43.0) as usize { m.render(&mut l, &mut r); o.extend_from_slice(&l); o.extend_from_slice(&r); }
        o
    };
    let rms = |v: Vec<f32>| (v.iter().map(|x| (*x as f64).powi(2)).sum::<f64>() / v.len() as f64).sqrt();
    let dif = |x: &[f32], y: &[f32]| rms(x.iter().zip(y).map(|(a, b)| a - b).collect());
    let db = |x: f64| if x < 1e-9 { -999.0 } else { (200.0 * x.log10()).round() / 10.0 };
    let nada = |_: &mut motor::Motor, _: usize| {};
    if let Ok(p) = std::env::var("RG_SF") { unsafe { motor::MIDI_SF = Some(p.into()); } }
    let t0 = std::time::Instant::now(); let base = toca(&nada, 0); let t1 = t0.elapsed().as_secs_f64();
    let rb = rms(base.clone());
    let n = { let m = motor::Motor::abrir(Cls::da_extensao(&a[1]).unwrap(), d.clone(), &a[2], a[3].parse().unwrap(), 9, 44100, None, a[5].clone().into()).unwrap(); m.vozes()["names"].as_array().unwrap().len() };
    println!("{} canais, {:.1} dB, repete igual: {}, {:.0}x o tempo real", n, db(rb), dif(&base, &toca(&nada, 0)) == 0.0, s / t1);
    let g = |v: f32| move |m: &mut motor::Motor, i: usize| { let mut x = vec![1.0; i + 1]; x[i] = v; m.set_ganhos(&x); };
    for i in 0..n {
        let z = toca(&g(0.0), i); let canal = dif(&base, &z);
        if canal < rb * 1e-4 { continue; }
        let (h, d) = (toca(&g(0.5), i), toca(&g(2.0), i));
        if let Ok(p) = std::env::var("RG_DUMP") { for (k, v) in [("b", &base), ("z", &z), ("h", &h), ("d", &d)] { std::fs::write(format!("{}{}{}", p, i, k), v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>()).unwrap(); } }
        let mudo = toca(&|m: &mut motor::Motor, i: usize| { let mut x = vec![true; i + 1]; x[i] = false; m.set_mascara(&x); }, i);
        let meio: Vec<f32> = base.iter().zip(&z).map(|(a, b)| (a + b) / 2.0).collect(); let dobro: Vec<f32> = base.iter().zip(&z).map(|(a, b)| a * 2.0 - b).collect();
        println!("  {:2}: {:6.1} dB na mistura; erro 50% {:6.1}, 200% {:6.1}, 0% x mudo {:6.1} (dB em relação ao canal)", i, db(canal / rb), db(dif(&h, &meio) / canal), db(dif(&d, &dobro) / canal), db(dif(&z, &mudo) / canal));
    }
}

/// processo à parte (o próprio programa com --rg-onda): renderiza a faixa e escreve os picos em JSON
/// args: arquivo ext nome sub dur_ms n pasta
pub fn onda_cli(a: &[String]) {
    pc::baixa_prioridade();
    let g = |i: usize| a.get(i).cloned().unwrap_or_default();
    let dados = std::fs::read(g(0)).unwrap_or_default();
    let Some(cls) = Cls::da_extensao(&g(1)) else { println!("[]"); return; };
    let sub: i32 = g(3).parse().unwrap_or(0);
    let dur: f64 = g(4).parse().unwrap_or(0.0);
    let n: usize = g(5).parse().unwrap_or(240);
    let pasta = std::path::PathBuf::from(g(6));
    let Ok(p) = Player::novo(pasta, Box::new(|_| {}), false) else { println!("[]"); return; };
    if p.abrir(cls, dados, &g(2), sub, 1, None).is_err() { println!("[]"); return; }
    let mut e = p.estado.lock().unwrap();
    if let Some(f) = e.faixa.as_mut() { f.set_duracao(dur, false, dur, 0.0); }
    let v = player::picos(&mut e, dur / 1000.0, n);
    let s: Vec<String> = v.iter().map(|x| format!("{:.3}", x)).collect();
    println!("[{}]", s.join(","));
}

/// versão portable: o arquivo "portable.txt" ao lado do programa ("portatil.txt" era o nome até o build 89 e continua valendo)
fn eh_portable(pasta: &std::path::Path) -> bool {
    ["portable.txt", "portable", "portatil.txt", "portatil"].iter().any(|n| pasta.join(n).exists())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // versão portable: com um arquivo "portable.txt" ao lado do programa, tudo que ele guarda (configurações, playlists,
    // pastas abertas) fica na pasta "dados" junto dele, e nada no AppData do Windows
    #[cfg(target_os = "windows")]
    if let Ok(e) = std::env::current_exe() {
        if let Some(d) = e.parent() {
            if eh_portable(d) {
                std::env::set_var("WEBVIEW2_USER_DATA_FOLDER", d.join("dados"));
            }
        }
    }
    let b = tauri::Builder::default();
    #[cfg(desktop)]
    let b = b
        // um programa só: abrir outra música com o player já aberto manda para a janela que está aberta
        .plugin(tauri_plugin_single_instance::init(|app, args, _cwd| {
            let arqs: Vec<String> = args.into_iter().skip(1).filter(|a| !a.starts_with('-') && std::path::Path::new(a).is_file()).collect();
            if !arqs.is_empty() { let _ = app.emit("rg-abrir", arqs); }
            pc::mostrar_janela(app);
        }))
        .plugin(tauri_plugin_global_shortcut::Builder::new().build()).plugin(tauri_plugin_updater::Builder::new().build()).plugin(tauri_plugin_dialog::init()).plugin(tauri_plugin_process::init());
    b.setup(|app| {
            let h = app.handle().clone();
            online::iniciar(&h);
            // janela: cabe na tela (notebook de 768 px de altura) e abre sempre no meio
            #[cfg(desktop)]
            if let Some(w) = app.get_webview_window("main") {
                let m = w.current_monitor().ok().flatten().or_else(|| w.primary_monitor().ok().flatten());
                if let Some(m) = m {
                    // a posição é calculada aqui (no Linux o center() roda antes da janela ter tamanho e deixa o canto no meio)
                    let (sf, ms, mp) = (m.scale_factor(), m.size(), m.position());
                    let (mw, mh) = (ms.width as f64 / sf, ms.height as f64 / sf);
                    // tamanho de fábrica, ou o último que a pessoa deixou (sem maximizar), sempre cabendo na tela
                    let (mut lw, mut lh) = (1360f64.min(mw * 0.94), 860f64.min(mh * 0.90));
                    if let Some((gw, gh)) = janela_lida(app.handle()) { lw = gw.max(640.0).min(mw); lh = gh.max(420.0).min(mh * 0.96); }
                    let _ = w.set_size(tauri::LogicalSize::new(lw, lh));
                    let x = mp.x as f64 / sf + (mw - lw) / 2.0;
                    let y = mp.y as f64 / sf + ((mh - lh) / 2.0 - 16.0).max(0.0);   // um pouco acima do meio: a barra de tarefas fica embaixo
                    let _ = w.set_position(tauri::LogicalPosition::new(x, y));
                } else { let _ = w.center(); }
                std::thread::spawn(|| { std::thread::sleep(std::time::Duration::from_secs(3)); JANELA_PRONTA.store(true, std::sync::atomic::Ordering::Relaxed); });
            }
            let pasta = app.path().app_cache_dir().unwrap_or_else(|_| std::env::temp_dir());
            let _ = std::fs::create_dir_all(&pasta);
            // o Furnace guarda configurações na pasta pessoal: no celular ela não existe, usa a do programa
            #[cfg(target_os = "android")]
            if std::env::var("HOME").map(|h| h.is_empty() || h == "/").unwrap_or(true) { std::env::set_var("HOME", &pasta); }
            // motor do Furnace (biblioteca à parte, junto do programa)
            let mut ps = vec![];
            if let Ok(r) = app.path().resource_dir() { std::env::set_var("RG_RECURSOS", &r); ps.push(r.join("rgfurnace")); ps.push(r); }
            let _ = furnace::PASTAS.set(ps);
            // banco de sons do MIDI (vai junto do programa)
            if let Ok(r) = app.path().resolve("soundfonts/gmgsx-plus.sf2", tauri::path::BaseDirectory::Resource) {
                unsafe { motor::MIDI_SF = Some(r); }
            }
            let ev = move |e: Evento| {
                let v = match e {
                    Evento::Posicao { pos_ms, dur_ms, tocado, pronto } => json!({"t": "pos", "posMs": pos_ms, "durMs": dur_ms, "tocado": tocado, "pronto": pronto}),
                    Evento::Fim => json!({"t": "fim"}),
                };
                let _ = h.emit("rg-nativo", v);
            };
            let p = Player::novo(pasta, Box::new(ev), true).map_err(|e| Box::<dyn std::error::Error>::from(e))?;
            app.manage(p);
            app.manage(Mutex::new(Dados { musica: vec![], pdx: None, id: 0, medida: None }));
            if let Ok(js) = std::env::var("RG_TESTE").map(|f| std::fs::read_to_string(f).unwrap_or_default()) {
                let w = app.get_webview_window("main").unwrap();
                std::thread::spawn(move || { std::thread::sleep(std::time::Duration::from_secs(6)); let _ = w.eval(&js); });
            }
            #[cfg(desktop)]
            vigiar_atualizacao(app.handle().clone());
            #[cfg(desktop)]
            { let m = iniciar_midia(app); app.manage(m); }
            app.manage(pc::Ultima(Mutex::new(None)));
            // ícone na bandeja do sistema (PC)
            #[cfg(desktop)]
            pc::iniciar_bandeja(app);
            #[cfg(desktop)]
            joystick::iniciar(app.handle().clone());
            #[cfg(windows)]
            miniatura::iniciar(app);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![nativo_dados, nativo_suporta, nativo_abrir, nativo_medir, nativo_volume, nativo_quadro, nativo_cmd, nativo_amostras, nativo_niveis, arquivos_iniciais, ler_arquivo, rg_log, salvar_arquivo, pasta_salvar, listar_pasta, pastas_iniciais, midia_info, diario, saidas_audio, saida_audio, atualizar, #[cfg(desktop)] voz::voz_ouvir, #[cfg(desktop)] voz::voz_parar, pc::janela_opcoes, pc::janela_mini, pc::discord, pc::nativo_onda, pc::atalhos_globais, online::online_texto, online::online_ler, online::online_pacote, online::online_lista, online::online_buscar, online::online_guardado])
        .on_window_event(|w, ev| {
            // o tamanho da janela é uma preferência: guardado ao fechar (se não estiver maximizada nem minimizada)
            #[cfg(desktop)]
            {
            // (e também a cada redimensionamento depois de aberta: vale mesmo se o programa for fechado à força)
            let quer = match ev { tauri::WindowEvent::CloseRequested { .. } => true,
                tauri::WindowEvent::Resized(_) => JANELA_PRONTA.load(std::sync::atomic::Ordering::Relaxed), _ => false };
            if quer && w.label() == "main" && !pc::MINI.load(std::sync::atomic::Ordering::SeqCst) {
                if !w.is_maximized().unwrap_or(false) && !w.is_minimized().unwrap_or(false) {
                    if let (Ok(t), Ok(sf)) = (w.inner_size(), w.scale_factor()) {
                        janela_grava(w.app_handle(), t.width as f64 / sf, t.height as f64 / sf);
                    }
                }
            }
            // fechar a janela: o player continua tocando no ícone da bandeja (se a pessoa quiser assim)
            if let tauri::WindowEvent::CloseRequested { api, .. } = ev {
                if w.label() == "main" && pc::FECHAR_BANDEJA.load(std::sync::atomic::Ordering::SeqCst) && pc::BANDEJA_OK.load(std::sync::atomic::Ordering::SeqCst) {
                    api.prevent_close();
                    let _ = w.hide();
                }
            }
            }
            #[cfg(not(desktop))]
            { let _ = (w, ev); }
        })
        .run(tauri::generate_context!())
        .expect("erro ao iniciar o Chiptune Player");
}
