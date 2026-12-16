// Chiptune Player (programa) — Windows: botões na miniatura da barra de tarefas (anterior, tocar/pausar, próxima),
// como no Windows Media Player e no Winamp. ITaskbarList3 (ThumbBar) + subclasse da janela para receber os cliques
// (WM_COMMAND com THBN_CLICKED); o clique vai para a interface como as teclas de mídia ("rg-midia").
// Os ícones são desenhados aqui mesmo (16×16, brancos, com transparência).
// Copyright (C) 2026 Luc Niemann — SPDX-License-Identifier: GPL-3.0-or-later
use std::cell::RefCell;
use std::sync::OnceLock;
use tauri::{Emitter, Manager};
use windows::core::w;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_INPROC_SERVER};
use windows::Win32::UI::Shell::{DefSubclassProc, ITaskbarList3, SetWindowSubclass, TaskbarList, THUMBBUTTON, THBF_ENABLED, THBN_CLICKED, THB_FLAGS, THB_ICON, THB_TOOLTIP};
use windows::Win32::UI::WindowsAndMessaging::{CreateIcon, RegisterWindowMessageW, HICON, WM_COMMAND};

static APP: OnceLock<tauri::AppHandle> = OnceLock::new();

struct Est { hwnd: HWND, tb: Option<ITaskbarList3>, icones: [HICON; 4], tocando: bool, msg_criado: u32 }
thread_local! { static EST: RefCell<Option<Est>> = const { RefCell::new(None) }; }

// ícone 16×16: 0 anterior, 1 tocar, 2 pausar, 3 próxima
fn desenha(qual: usize) -> HICON {
    let dentro = |x: i32, y: i32| -> bool {
        let tri_dir = |x0: i32, x1: i32| x >= x0 && x <= x1 && (y - 8).abs() * (x1 - x0) <= (x1 - x) * 6 + (x1 - x0) / 2;
        let tri_esq = |x0: i32, x1: i32| x >= x0 && x <= x1 && (y - 8).abs() * (x1 - x0) <= (x - x0) * 6 + (x1 - x0) / 2;
        let barra = |x0: i32, x1: i32| x >= x0 && x <= x1 && (2..=14).contains(&y);
        match qual {
            0 => barra(2, 3) || tri_esq(4, 13),
            1 => tri_dir(4, 13),
            2 => barra(4, 6) || barra(9, 11),
            _ => tri_dir(2, 11) || barra(12, 13),
        }
    };
    let mut cor = vec![0u8; 16 * 16 * 4];
    for y in 0..16 { for x in 0..16 {
        if dentro(x, y) { let i = ((y * 16 + x) * 4) as usize; cor[i] = 255; cor[i + 1] = 255; cor[i + 2] = 255; cor[i + 3] = 255; }
    } }
    let mascara = vec![0u8; 16 * 2];   // 1 bit por ponto, tudo zero: a transparência vem do canal alfa
    unsafe { CreateIcon(None, 16, 16, 1, 32, mascara.as_ptr(), cor.as_ptr()).unwrap_or_default() }
}

fn texto(s: &str) -> [u16; 260] {
    let mut t = [0u16; 260];
    for (i, c) in s.encode_utf16().take(259).enumerate() { t[i] = c; }
    t
}

fn botoes(icones: &[HICON; 4], tocando: bool) -> [THUMBBUTTON; 3] {
    let pt = crate::pc::pt();
    let b = |id: u32, ic: HICON, dica: &str| THUMBBUTTON { dwMask: THB_ICON | THB_TOOLTIP | THB_FLAGS, iId: id, iBitmap: 0, hIcon: ic, szTip: texto(dica), dwFlags: THBF_ENABLED };
    [
        b(1, icones[0], if pt { "Anterior" } else { "Previous" }),
        if tocando { b(2, icones[2], if pt { "Pausar" } else { "Pause" }) } else { b(2, icones[1], if pt { "Tocar" } else { "Play" }) },
        b(3, icones[3], if pt { "Próxima" } else { "Next" }),
    ]
}

// põe os botões (de novo, se a barra de tarefas foi recriada: o Explorer reiniciou)
fn adicionar() {
    let dados = EST.with(|e| e.try_borrow().ok().and_then(|g| g.as_ref().map(|s| (s.hwnd, s.tb.clone(), s.icones, s.tocando))));
    let Some((hwnd, tb, icones, tocando)) = dados else { return };
    let tb = match tb {
        Some(t) => t,
        None => {
            let t: ITaskbarList3 = match unsafe { CoCreateInstance(&TaskbarList, None, CLSCTX_INPROC_SERVER) } { Ok(t) => t, Err(_) => return };
            if unsafe { t.HrInit() }.is_err() { return; }
            EST.with(|e| { if let Ok(mut g) = e.try_borrow_mut() { if let Some(s) = g.as_mut() { s.tb = Some(t.clone()); } } });
            t
        }
    };
    let _ = unsafe { tb.ThumbBarAddButtons(hwnd, &botoes(&icones, tocando)) };
}

unsafe extern "system" fn janela(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM, _id: usize, _dados: usize) -> LRESULT {
    if msg == WM_COMMAND && ((wp.0 >> 16) & 0xFFFF) as u32 == THBN_CLICKED {
        let a = match wp.0 & 0xFFFF { 1 => "prev", 2 => "toggle", 3 => "next", _ => "" };
        if !a.is_empty() {
            if let Some(app) = APP.get() { let _ = app.emit("rg-midia", a); }
            return LRESULT(0);
        }
    }
    let criado = EST.with(|e| e.try_borrow().ok().and_then(|g| g.as_ref().map(|s| s.msg_criado)).unwrap_or(0));
    if criado != 0 && msg == criado { adicionar(); }
    unsafe { DefSubclassProc(hwnd, msg, wp, lp) }
}

/// chamado no setup (linha principal da janela)
pub fn iniciar(app: &tauri::App) {
    let Some(w) = app.get_webview_window("main") else { return };
    let Ok(h) = w.hwnd() else { return };
    let hwnd = HWND(h.0 as _);
    let _ = APP.set(app.handle().clone());
    let icones = [desenha(0), desenha(1), desenha(2), desenha(3)];
    let msg_criado = unsafe { RegisterWindowMessageW(w!("TaskbarButtonCreated")) };
    EST.with(|e| *e.borrow_mut() = Some(Est { hwnd, tb: None, icones, tocando: false, msg_criado }));
    unsafe { let _ = SetWindowSubclass(hwnd, Some(janela), 0x5247, 0); }
    adicionar();
}

/// tocando ou parado: troca o botão do meio (vem de qualquer linha; o trabalho vai para a linha da janela)
pub fn estado(app: &tauri::AppHandle, tocando: bool) {
    let _ = app.run_on_main_thread(move || {
        let dados = EST.with(|e| e.try_borrow_mut().ok().and_then(|mut g| g.as_mut().and_then(|s| {
            if s.tocando == tocando { return None; }
            s.tocando = tocando;
            s.tb.clone().map(|tb| (tb, s.hwnd, s.icones))
        })));
        if let Some((tb, hwnd, icones)) = dados { let _ = unsafe { tb.ThumbBarUpdateButtons(hwnd, &botoes(&icones, tocando)) }; }
    });
}
