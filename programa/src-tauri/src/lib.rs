// Chiptune Player (programa)
// Copyright (C) 2026 Luc Niemann — https://github.com/LucNiemann/chiptune-player
// SPDX-License-Identifier: GPL-3.0-or-later
// Licença GPL 3 com termos adicionais de crédito (seção 7): veja ADDITIONAL-TERMS.md no repositório.
//
// A janela é a mesma interface do Chiptune Player do site (ui/), e o som dos formatos de chip sai do motor
// nativo (motor.rs + player.rs). Os outros formatos (PSF, GSF, 2SF, USF, SSF, SNSF, Furnace, SAP, AHX,
// OpenMPT) continuam tocando pelos motores do player web dentro da janela, até ganharem versão nativa.
pub mod gz;
pub mod motor;
pub mod player;

use motor::Cls;
use player::{Evento, Player};
use serde_json::{json, Value};
use std::sync::Mutex;
use tauri::{Emitter, Manager};

struct Dados { musica: Vec<u8>, pdx: Option<(String, Vec<u8>)> }

/// bytes do arquivo (vêm crus, sem passar por JSON): 'musica' ou 'pdx' (samples do MDX), no cabeçalho rg-slot
#[tauri::command]
fn nativo_dados(req: tauri::ipc::Request, dados: tauri::State<Mutex<Dados>>) -> Result<(), String> {
    let tauri::ipc::InvokeBody::Raw(b) = req.body() else { return Err("esperava bytes".into()) };
    let slot = req.headers().get("rg-slot").and_then(|v| v.to_str().ok()).unwrap_or("musica").to_string();
    let mut d = dados.lock().unwrap();
    if slot == "pdx" {
        let nome = desfazer_url(req.headers().get("rg-nome").and_then(|v| v.to_str().ok()).unwrap_or(""));
        d.pdx = Some((nome, b.clone()));
    } else { d.musica = b.clone(); d.pdx = None; }
    Ok(())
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

#[tauri::command]
fn nativo_abrir(ext: String, nome: String, sub: i32, voltas: u32, p: tauri::State<Player>, dados: tauri::State<Mutex<Dados>>) -> Result<Value, String> {
    let cls = Cls::da_extensao(&ext).ok_or("formato não suportado no player nativo")?;
    let (musica, pdx) = { let mut d = dados.lock().unwrap(); (std::mem::take(&mut d.musica), d.pdx.take()) };
    p.abrir(cls, musica, &nome, sub, voltas, pdx)?;
    Ok(info(&p, voltas))
}

/// comandos: {op: dur|seek|pause|resume|stop|volume|eq|mask|sub|loops|speed|info, ...}
#[tauri::command]
fn nativo_cmd(c: Value, p: tauri::State<Player>) -> Result<Value, String> {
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
        "sub" => { p.subfaixa(num("index") as i32); return Ok(info(&p, num("loops").max(1.0) as u32)); }
        "loops" => { let mut e = p.estado.lock().unwrap(); if let Some(f) = e.faixa.as_mut() { f.voltas = num("count").max(1.0) as u32; f.motor.set_voltas(f.voltas); } }
        "speed" => { let e = p.estado.lock().unwrap(); if let Some(f) = e.faixa.as_ref() { f.motor.set_velocidade(num("v")); } }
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

/// arquivos passados ao abrir o programa (duplo clique num .nsf, "Abrir com...")
#[tauri::command]
fn arquivos_iniciais() -> Vec<String> {
    std::env::args().skip(1).filter(|a| !a.starts_with('-') && std::path::Path::new(a).is_file()).collect()
}

/// lê um arquivo do computador (para a lista LOCAL e o duplo clique)
#[tauri::command]
fn ler_arquivo(caminho: String) -> Result<tauri::ipc::Response, String> {
    std::fs::read(&caminho).map(tauri::ipc::Response::new).map_err(|e| e.to_string())
}

/// teste automático (variável RG_TESTE = arquivo .js rodado na janela): o script escreve aqui
#[tauri::command]
fn rg_log(msg: String) { println!("[ui] {}", msg); }

/// atualização automática: ao abrir, olha a última versão publicada no GitHub (Releases) e pergunta se instala
#[cfg(desktop)]
fn procurar_atualizacao(app: tauri::AppHandle) {
    use tauri_plugin_dialog::{DialogExt, MessageDialogButtons};
    use tauri_plugin_updater::UpdaterExt;
    tauri::async_runtime::spawn(async move {
        tokio_sleep().await;
        let Ok(up) = app.updater() else { return };
        let Ok(Some(nova)) = up.check().await else { return };
        let pt = std::env::var("LANG").map(|l| l.starts_with("pt")).unwrap_or(true) || sys_pt();
        let msg = if pt { format!("Tem uma versão nova do Chiptune Player: {} (você está com a {}).\n\nAtualizar agora? O programa fecha e abre de novo sozinho.", nova.version, nova.current_version) }
                  else { format!("A new Chiptune Player version is available: {} (you have {}).\n\nUpdate now? The program will close and reopen by itself.", nova.version, nova.current_version) };
        let (tx, rx) = std::sync::mpsc::channel();
        app.dialog().message(msg).title("Chiptune Player")
            .buttons(MessageDialogButtons::OkCancelCustom(if pt { "Atualizar".into() } else { "Update".into() }, if pt { "Depois".into() } else { "Later".into() }))
            .show(move |ok| { let _ = tx.send(ok); });
        if rx.recv().unwrap_or(false) {
            if nova.download_and_install(|_, _| {}, || {}).await.is_ok() { app.restart(); }
        }
    });
}
#[cfg(desktop)]
async fn tokio_sleep() { std::thread::sleep(std::time::Duration::from_secs(4)); }
#[cfg(desktop)]
fn sys_pt() -> bool { false }

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let b = tauri::Builder::default();
    #[cfg(desktop)]
    let b = b
        // um programa só: abrir outra música com o player já aberto manda para a janela que está aberta
        .plugin(tauri_plugin_single_instance::init(|app, args, _cwd| {
            let arqs: Vec<String> = args.into_iter().skip(1).filter(|a| !a.starts_with('-') && std::path::Path::new(a).is_file()).collect();
            if !arqs.is_empty() { let _ = app.emit("rg-abrir", arqs); }
            if let Some(w) = app.get_webview_window("main") { let _ = w.unminimize(); let _ = w.set_focus(); }
        }))
        .plugin(tauri_plugin_updater::Builder::new().build()).plugin(tauri_plugin_dialog::init()).plugin(tauri_plugin_process::init());
    b.setup(|app| {
            let h = app.handle().clone();
            let pasta = app.path().app_cache_dir().unwrap_or_else(|_| std::env::temp_dir());
            let _ = std::fs::create_dir_all(&pasta);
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
            app.manage(Mutex::new(Dados { musica: vec![], pdx: None }));
            if let Ok(js) = std::env::var("RG_TESTE").map(|f| std::fs::read_to_string(f).unwrap_or_default()) {
                let w = app.get_webview_window("main").unwrap();
                std::thread::spawn(move || { std::thread::sleep(std::time::Duration::from_secs(6)); let _ = w.eval(&js); });
            }
            #[cfg(desktop)]
            procurar_atualizacao(app.handle().clone());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![nativo_dados, nativo_suporta, nativo_abrir, nativo_cmd, nativo_amostras, arquivos_iniciais, ler_arquivo, rg_log])
        .run(tauri::generate_context!())
        .expect("erro ao iniciar o Chiptune Player");
}
