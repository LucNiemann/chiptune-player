// Chiptune Player (programa) — o que só existe no PC: ícone na bandeja do sistema, "sempre no topo", modo mini,
// fechar para a bandeja, status no Discord e a forma de onda da faixa inteira (calculada num processo à parte).
use serde_json::{json, Value};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
#[allow(unused_imports)]
use tauri::{Emitter, Manager};

pub static FECHAR_BANDEJA: AtomicBool = AtomicBool::new(true);
pub static BANDEJA_OK: AtomicBool = AtomicBool::new(false);
pub static MINI: AtomicBool = AtomicBool::new(false);
static TOPO: AtomicBool = AtomicBool::new(false);
#[allow(dead_code)]
static MINI_ANTES: Mutex<Option<(f64, f64, f64, f64)>> = Mutex::new(None);

// idioma dos textos do PC (menu da bandeja, Discord): a interface avisa qual é (janela_opcoes {pt})
static IDIOMA_PT: AtomicBool = AtomicBool::new(true);
#[allow(dead_code)]
pub(crate) fn pt() -> bool { IDIOMA_PT.load(Ordering::Relaxed) }
#[cfg(desktop)]
static ITENS: Mutex<Vec<(&'static str, &'static str, tauri::menu::MenuItem<tauri::Wry>)>> = Mutex::new(Vec::new());

#[cfg(desktop)]
pub fn mostrar_janela(app: &tauri::AppHandle) {
    if let Some(w) = app.get_webview_window("main") { let _ = w.show(); let _ = w.unminimize(); let _ = w.set_focus(); }
}

#[cfg(desktop)]
/// ícone perto do relógio: clique mostra a janela; menu com tocar/pausar, anterior, próxima e sair
pub fn iniciar_bandeja(app: &tauri::App) {
    use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
    use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
    let r: tauri::Result<()> = (|| {
        let p = pt();
        let mut its = vec![];
        for (id, a, b) in [("mostrar", "Mostrar o Chiptune Player", "Show Chiptune Player"), ("toggle", "Tocar / pausar", "Play / pause"),
                           ("prev", "Música anterior", "Previous track"), ("next", "Próxima música", "Next track"), ("atualizar", "Procurar atualização", "Check for updates"), ("sair", "Sair", "Quit")] {
            its.push((a, b, MenuItem::with_id(app, id, if p { a } else { b }, true, None::<&str>)?));
        }
        let (mostrar, pp, ant, prox, atu, sair) = (its[0].2.clone(), its[1].2.clone(), its[2].2.clone(), its[3].2.clone(), its[4].2.clone(), its[5].2.clone());
        *ITENS.lock().unwrap() = its;
        let s1 = PredefinedMenuItem::separator(app)?; let s2 = PredefinedMenuItem::separator(app)?;
        let menu = Menu::with_items(app, &[&mostrar, &s1, &pp, &ant, &prox, &s2, &atu, &sair])?;
        let mut b = TrayIconBuilder::with_id("rg").tooltip("Chiptune Player").menu(&menu).show_menu_on_left_click(false)
            .on_menu_event(|app, ev| match ev.id().as_ref() {
                "mostrar" => mostrar_janela(app),
                "sair" => app.exit(0),
                "atualizar" => { let a = app.clone(); std::thread::spawn(move || { crate::atualizar_agora(&a, true, ""); }); }
                a @ ("toggle" | "next" | "prev") => { let _ = app.emit("rg-midia", a); }
                _ => {}
            })
            .on_tray_icon_event(|tray, ev| {
                if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = ev { mostrar_janela(tray.app_handle()); }
            });
        if let Some(ic) = app.default_window_icon() { b = b.icon(ic.clone()); }
        b.build(app)?;
        Ok(())
    })();
    match r {
        Ok(()) => BANDEJA_OK.store(true, Ordering::SeqCst),
        Err(e) => crate::registra(&format!("sem ícone na bandeja: {}", e)),
    }
}

#[cfg(desktop)]
/// o que está tocando, no balão do ícone da bandeja
pub fn bandeja_dica(app: &tauri::AppHandle, txt: &str) {
    if let Some(t) = app.tray_by_id("rg") { let _ = t.set_tooltip(Some(if txt.is_empty() { "Chiptune Player".to_string() } else { format!("{}\nChiptune Player", txt) })); }
}

/// opções da janela: {topo, fecharBandeja} (as que vierem); devolve o estado atual
#[tauri::command]
pub fn janela_opcoes(c: Value, app: tauri::AppHandle) -> Value {
    if let Some(v) = c["topo"].as_bool() {
        TOPO.store(v, Ordering::SeqCst);
        #[cfg(desktop)]
        if !MINI.load(Ordering::SeqCst) { if let Some(w) = app.get_webview_window("main") { let _ = w.set_always_on_top(v); } }
    }
    #[cfg(not(desktop))]
    let _ = &app;
    if let Some(v) = c["fecharBandeja"].as_bool() { FECHAR_BANDEJA.store(v, Ordering::SeqCst); }
    if let Some(v) = c["pt"].as_bool() {
        IDIOMA_PT.store(v, Ordering::Relaxed);
        #[cfg(desktop)]
        for (a, b, it) in ITENS.lock().unwrap().iter() { let _ = it.set_text(if v { *a } else { *b }); }
    }
    json!({"topo": TOPO.load(Ordering::SeqCst), "fecharBandeja": FECHAR_BANDEJA.load(Ordering::SeqCst),
           "bandeja": BANDEJA_OK.load(Ordering::SeqCst), "discord": !crate::pc::DISCORD_ID.is_empty()})
}

/// modo mini: a janela encolhe (400×170) e fica por cima das outras; ao sair, volta ao tamanho e lugar de antes
#[tauri::command]
pub fn janela_mini(on: bool, app: tauri::AppHandle) {
    #[cfg(not(desktop))]
    { let _ = (on, app); }
    #[cfg(desktop)]
    janela_mini_pc(on, app);
}
#[cfg(desktop)]
fn janela_mini_pc(on: bool, app: tauri::AppHandle) {
    let Some(w) = app.get_webview_window("main") else { return };
    let sf = w.scale_factor().unwrap_or(1.0);
    if on {
        if MINI.swap(true, Ordering::SeqCst) { return; }
        let _ = w.unmaximize();
        if let (Ok(t), Ok(p)) = (w.inner_size(), w.outer_position()) {
            *MINI_ANTES.lock().unwrap() = Some((t.width as f64 / sf, t.height as f64 / sf, p.x as f64 / sf, p.y as f64 / sf));
        }
        let _ = w.set_min_size(Some(tauri::LogicalSize::new(300.0, 130.0)));
        let _ = w.set_size(tauri::LogicalSize::new(400.0, 170.0));
        let _ = w.set_always_on_top(true);
        // canto de baixo à direita da tela
        if let Ok(Some(m)) = w.current_monitor() {
            let (ms, mp, s) = (m.size(), m.position(), m.scale_factor());
            let (mw, mh) = (ms.width as f64 / s, ms.height as f64 / s);
            let _ = w.set_position(tauri::LogicalPosition::new(mp.x as f64 / s + mw - 400.0 - 24.0, mp.y as f64 / s + mh - 170.0 - 72.0));
        }
    } else {
        if !MINI.swap(false, Ordering::SeqCst) { return; }
        let _ = w.set_always_on_top(TOPO.load(Ordering::SeqCst));
        let _ = w.set_min_size(Some(tauri::LogicalSize::new(380.0, 560.0)));
        if let Some((lw, lh, x, y)) = MINI_ANTES.lock().unwrap().take() {
            let _ = w.set_size(tauri::LogicalSize::new(lw, lh));
            let _ = w.set_position(tauri::LogicalPosition::new(x, y));
        }
    }
}

// ── status no Discord ("Ouvindo Chiptune Player: música — jogo") ──
// O ID do aplicativo do Discord vem na compilação (variável RG_DISCORD_ID); sem ele, a opção não aparece.
pub const DISCORD_ID: &str = match option_env!("RG_DISCORD_ID") { Some(s) => s, None => "" };
#[allow(dead_code)]
static DISCORD_TX: Mutex<Option<std::sync::mpsc::Sender<Option<(String, String, i64, i64)>>>> = Mutex::new(None);

#[cfg(desktop)]
fn discord_thread() -> std::sync::mpsc::Sender<Option<(String, String, i64, i64)>> {
    use discord_rich_presence::{activity, DiscordIpc, DiscordIpcClient};
    let (tx, rx) = std::sync::mpsc::channel::<Option<(String, String, i64, i64)>>();
    std::thread::Builder::new().name("rg-discord".into()).spawn(move || {
        let mut cli: Option<DiscordIpcClient> = None;
        let mut quer: Option<(String, String, i64, i64)> = None;
        let mut sujo = false;
        loop {
            match rx.recv_timeout(std::time::Duration::from_secs(20)) {
                Ok(m) => { quer = m; sujo = true; }
                Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {}
                Err(_) => break,
            }
            if !sujo { continue; }
            // o Discord pode estar fechado: tenta de novo a cada 20 s
            if cli.is_none() && quer.is_some() {
                let mut c = DiscordIpcClient::new(DISCORD_ID);
                if c.connect().is_ok() { cli = Some(c); } else { continue; }
            }
            let Some(c) = cli.as_mut() else { sujo = false; continue };
            let r = match &quer {
                Some((tit, jogo, ini, fim)) => {
                    let pt = pt();
                    let mut ts = activity::Timestamps::new().start(*ini);
                    if *fim > *ini { ts = ts.end(*fim); }
                    let det: String = tit.chars().take(120).collect();
                    let est: String = jogo.chars().take(120).collect();
                    let mut a = activity::Activity::new().activity_type(activity::ActivityType::Listening).details(det).timestamps(ts)
                        .assets(activity::Assets::new().large_image("icone").large_text("Chiptune Player"))
                        .buttons(vec![activity::Button::new(if pt { "Chiptune Player" } else { "Chiptune Player" }, "https://lucniemann.github.io/chiptune-player/")]);
                    if !est.is_empty() { a = a.state(est); }
                    c.set_activity(a)
                }
                None => c.clear_activity(),
            };
            if r.is_err() { let _ = c.close(); cli = None; } else { sujo = false; }
        }
    }).expect("thread do Discord");
    tx
}

/// atalhos globais (valem com o programa em segundo plano): [ação, tecla] — ex.: ["toggle", "Ctrl+Alt+Space"].
/// Troca todos de uma vez; devolve as teclas que não deu para registrar (outro programa já usa, ou nome inválido).
/// A ação vai para a interface no evento "rg-atalho" ("janela" só mostra a janela, aqui mesmo).
#[tauri::command]
#[allow(unused_variables)]
pub fn atalhos_globais(app: tauri::AppHandle, lista: Vec<(String, String)>) -> Vec<String> {
    let mut falhas = vec![];
    #[cfg(desktop)]
    {
        use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};
        let gs = app.global_shortcut();
        let _ = gs.unregister_all();
        for (acao, tecla) in lista {
            if tecla.trim().is_empty() { continue; }
            let sc = match tecla.parse::<Shortcut>() { Ok(sc) => sc, Err(_) => { falhas.push(tecla); continue; } };
            let r = gs.on_shortcut(sc, move |app, _sc, ev| {
                if ev.state() != ShortcutState::Pressed { return; }
                if acao == "janela" { mostrar_janela(app); } else { let _ = app.emit("rg-atalho", acao.clone()); }
            });
            if r.is_err() { falhas.push(tecla); }
        }
    }
    falhas
}

/// atualiza o status no Discord (ligado=false apaga); ini/fim em ms (relógio do sistema)
#[tauri::command]
pub fn discord(ligado: bool, titulo: String, jogo: String, ini: f64, fim: f64) {
    #[cfg(not(desktop))]
    { let _ = (ligado, titulo, jogo, ini, fim); }
    #[cfg(desktop)]
    discord_pc(ligado, titulo, jogo, ini, fim);
}
#[cfg(desktop)]
fn discord_pc(ligado: bool, titulo: String, jogo: String, ini: f64, fim: f64) {
    if DISCORD_ID.is_empty() { return; }
    let mut g = DISCORD_TX.lock().unwrap();
    if g.is_none() { if !ligado { return; } *g = Some(discord_thread()); }
    let m = if ligado { Some((titulo, jogo, ini as i64, fim as i64)) } else { None };
    if let Some(tx) = g.as_ref() { let _ = tx.send(m); }
}

// ── forma de onda da faixa inteira ──
// O motor nativo de muitos formatos tem estado global em C: a faixa é renderizada de novo num processo à parte
// (o próprio programa com --rg-onda), bem mais rápido que o tempo real, sem atrapalhar o que está tocando.
pub struct Ultima(pub Mutex<Option<(String, String, i32, Vec<u8>)>>);   // (ext, nome, sub, dados)

#[tauri::command]
/// (a interface só pede depois que a faixa abriu no motor nativo: é a última aberta)
pub async fn nativo_onda(dur_ms: f64, n: usize, ult: tauri::State<'_, Ultima>, p: tauri::State<'_, crate::Player>) -> Result<Vec<f32>, String> {
    let (ext, nome, sub, dados) = {
        let g = ult.0.lock().unwrap();
        match g.as_ref() { Some((e, nm, s, d)) => (e.clone(), nm.clone(), *s, d.clone()), None => return Err("nenhuma faixa".into()) }
    };
    if !(dur_ms > 0.0) { return Err("sem duração".into()); }
    #[cfg(not(desktop))]
    { let _ = (ext, nome, sub, dados, n, p); return Err("só no PC".into()); }
    #[cfg(desktop)]
    return onda_pc(ext, nome, sub, dur_ms, n, dados, p.pasta.clone()).await;
}

#[cfg(desktop)]
async fn onda_pc(ext: String, nome: String, sub: i32, dur_ms: f64, n: usize, dados: Vec<u8>, pasta: std::path::PathBuf) -> Result<Vec<f32>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let s = ajudante("onda", &dados, &[ext, nome, sub.to_string(), format!("{}", dur_ms), n.min(2000).to_string(), pasta.display().to_string()], 40)?;
        serde_json::from_str::<Vec<f32>>(s.trim()).map_err(|_| "sem forma de onda".to_string())
    }).await.map_err(|e| e.to_string())?
}


/// processo ajudante: sem janela de console; baixa = prioridade baixa (o som, a janela e o osciloscópio vêm primeiro)
#[cfg(desktop)]
pub fn discreto(cmd: &mut std::process::Command, baixa: bool) {
    #[cfg(target_os = "windows")]
    { use std::os::windows::process::CommandExt; cmd.creation_flags(0x0800_0000 | if baixa { 0x0000_4000 } else { 0 }); }
    #[cfg(not(target_os = "windows"))]
    let _ = (cmd, baixa);
}
/// (Linux e Mac: o próprio ajudante baixa a prioridade dele)
pub fn baixa_prioridade() {
    #[cfg(all(unix, desktop))]
    { extern "C" { fn nice(n: std::ffi::c_int) -> std::ffi::c_int; } unsafe { nice(10); } }
}

/// roda o próprio programa como ajudante (--rg-onda, --rg-volume) com os bytes da música num arquivo temporário e devolve o
/// que ele escreveu. Um de cada tipo: pedido novo (a pessoa passou para outra música) encerra o anterior na hora.
#[cfg(desktop)]
pub fn ajudante(tipo: &'static str, dados: &[u8], args: &[String], limite_s: u64) -> Result<String, String> {
    use std::io::Read;
    use std::sync::atomic::AtomicU32;
    static ONDA: AtomicU32 = AtomicU32::new(0);
    static VOLUME: AtomicU32 = AtomicU32::new(0);
    let vez = if tipo == "onda" { &ONDA } else { &VOLUME };
    let minha = vez.fetch_add(1, Ordering::SeqCst) + 1;
    let arq = std::env::temp_dir().join(format!("rg-{}-{}-{}.bin", tipo, std::process::id(), minha));
    std::fs::write(&arq, dados).map_err(|e| e.to_string())?;
    let r = (|| {
        // espera um instante: o começo da música é do som e da tela, e quem está passando de faixa em faixa nem chega aqui
        for _ in 0..if tipo == "onda" { 40 } else { 15 } { std::thread::sleep(std::time::Duration::from_millis(50)); if vez.load(Ordering::SeqCst) != minha { return Err("outra música".into()); } }
        let mut cmd = std::process::Command::new(std::env::current_exe().map_err(|e| e.to_string())?);
        cmd.arg(format!("--rg-{}", tipo)).arg(&arq).args(args)
            .stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::null()).stdin(std::process::Stdio::null());
        discreto(&mut cmd, true);
        let mut filho = cmd.spawn().map_err(|e| e.to_string())?;
        let mut saida = filho.stdout.take().unwrap();
        let leitor = std::thread::spawn(move || { let mut s = String::new(); let _ = saida.read_to_string(&mut s); s });
        let t0 = std::time::Instant::now();
        loop {
            if let Ok(Some(_)) = filho.try_wait() { break; }
            if t0.elapsed().as_secs() >= limite_s || vez.load(Ordering::SeqCst) != minha { let _ = filho.kill(); let _ = filho.wait(); break; }
            std::thread::sleep(std::time::Duration::from_millis(30));
        }
        Ok(leitor.join().unwrap_or_default())
    })();
    let _ = std::fs::remove_file(&arq);
    r
}
