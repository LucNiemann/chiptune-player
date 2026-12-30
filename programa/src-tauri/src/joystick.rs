// Chiptune Player (programa) — joystick (biblioteca gilrs, MIT/Apache): no PC, no Raspberry Pi e no Batocera, o controle anda
// pela tela, aperta os botões e comanda a música. Aqui só se lê o controle; quem anda pela tela é o ui-extra/rg-programa.js.
//   direcional ou alavanca esquerda = andar     A (o de baixo) = apertar       B (o da direita) = voltar
//   X (o da esquerda) ou Start = tocar/pausar   L1/R1 = música anterior/próxima   L2/R2 = volume
//   Y (o de cima) = barra de tempo              Select + Start = sair do programa
use gilrs::{Axis, Button, EventType, Gilrs};
use std::time::{Duration, Instant};
use tauri::{Emitter, Manager};

/// Batocera e parecidos: só o programa está na tela, e nem sempre há quem diga qual janela tem o foco
fn aparelho_de_jogo() -> bool {
    std::env::args().any(|a| a == "--tela-cheia") || std::path::Path::new("/usr/share/batocera").exists() || std::path::Path::new("/userdata/system").exists()
}
/// com a janela atrás de outra, o controle é do jogo que está na frente
fn vale(app: &tauri::AppHandle, sempre: bool) -> bool {
    sempre || app.get_webview_window("main").map(|w| w.is_focused().unwrap_or(false)).unwrap_or(false)
}
fn dir_do_botao(b: Button) -> Option<usize> {
    match b { Button::DPadUp => Some(0), Button::DPadDown => Some(1), Button::DPadLeft => Some(2), Button::DPadRight => Some(3), _ => None }
}
const DIRS: [&str; 4] = ["c", "b", "e", "d"];

pub fn iniciar(app: tauri::AppHandle) {
    let sempre = aparelho_de_jogo();
    if sempre { if let Some(w) = app.get_webview_window("main") { let _ = w.set_fullscreen(true); let _ = w.set_focus(); } }
    let r = std::thread::Builder::new().name("rg-joystick".into()).spawn(move || {
        // sem suporte no sistema (NotImplemented) ou sem permissão: o programa segue normal, só sem controle
        let mut g = match Gilrs::new() { Ok(g) => g, Err(e) => { crate::registra(&format!("joystick: {}", e)); return; } };
        for (_, p) in g.gamepads() { crate::registra(&format!("joystick: {}", p.name())); }
        let mut botao = [false; 4];        // direcional
        let mut alav = [0f32; 2];          // alavanca esquerda
        let mut atual: Option<usize> = None;
        let mut repete = Instant::now();
        let (mut sel, mut start, mut combinou) = (false, false, false);
        let manda = |a: &str| { if vale(&app, sempre) { let _ = app.emit("rg-joy", a); } };
        loop {
            // parado, acorda só quando mexem no controle (ou a cada 2 s, para achar um que acabou de ser ligado)
            let espera = if atual.is_some() { repete.saturating_duration_since(Instant::now()).max(Duration::from_millis(5)) } else { Duration::from_secs(2) };
            let mut ev = g.next_event_blocking(Some(espera));
            while let Some(e) = ev {
                match e.event {
                    EventType::Connected => crate::registra(&format!("joystick: {}", g.gamepad(e.id).name())),
                    EventType::Disconnected => { botao = [false; 4]; alav = [0.0; 2]; sel = false; start = false; }
                    EventType::ButtonPressed(b, _) => match b {
                        _ if dir_do_botao(b).is_some() => botao[dir_do_botao(b).unwrap()] = true,
                        Button::South => manda("ok"), Button::East => manda("volta"), Button::North => manda("tempo"),
                        Button::West => manda("toggle"),
                        Button::LeftTrigger => manda("prev"), Button::RightTrigger => manda("next"),
                        Button::LeftTrigger2 => manda("voldown"), Button::RightTrigger2 => manda("volup"),
                        Button::Select => { sel = true; }
                        Button::Start => { start = true; }
                        _ => {}
                    },
                    EventType::ButtonReleased(b, _) => match b {
                        _ if dir_do_botao(b).is_some() => botao[dir_do_botao(b).unwrap()] = false,
                        Button::Select => sel = false,
                        // tocar/pausar só ao soltar o Start: assim Select + Start não mexe na música
                        Button::Start => { if start && !combinou { manda("toggle"); } start = false; combinou = false; }
                        _ => {}
                    },
                    EventType::AxisChanged(Axis::LeftStickX, v, _) => alav[0] = v,
                    EventType::AxisChanged(Axis::LeftStickY, v, _) => alav[1] = v,
                    // controles simples (USB de Super Nintendo): o direcional chega como eixo
                    EventType::AxisChanged(Axis::DPadX, v, _) => { botao[2] = v < -0.5; botao[3] = v > 0.5; }
                    EventType::AxisChanged(Axis::DPadY, v, _) => { botao[0] = v > 0.5; botao[1] = v < -0.5; }
                    _ => {}
                }
                if sel && start && !combinou { combinou = true; if vale(&app, sempre) { app.exit(0); return; } }
                ev = g.next_event();
            }
            // direção apertada agora; segurar repete
            let (x, y) = (alav[0], alav[1]);
            let quer = botao.iter().position(|b| *b).or(if x.abs().max(y.abs()) < 0.6 { None } else if x.abs() > y.abs() { Some(if x < 0.0 { 2 } else { 3 }) } else { Some(if y > 0.0 { 0 } else { 1 }) });
            if quer != atual {
                atual = quer; repete = Instant::now() + Duration::from_millis(400);
                if let Some(d) = quer { manda(DIRS[d]); }
            } else if let Some(d) = atual {
                if Instant::now() >= repete { repete = Instant::now() + Duration::from_millis(110); manda(DIRS[d]); }
            }
        }
    });
    if r.is_err() { crate::registra("joystick: não deu para iniciar"); }
}
