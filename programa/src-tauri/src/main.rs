// Chiptune Player (programa) — sem janela de console no Windows
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
fn main() {
    // processo à parte que calcula a forma de onda (ver pc.rs): não abre janela nenhuma
    let a: Vec<String> = std::env::args().collect();
    if a.get(1).map(|s| s == "--rg-ganhos").unwrap_or(false) { chiptune_player_lib::ganhos_cli(&a[2..]); return; }
    if a.get(1).map(|s| s == "--rg-onda").unwrap_or(false) { chiptune_player_lib::onda_cli(&a[2..]); return; }
    if a.get(1).map(|s| s == "--rg-volume").unwrap_or(false) { chiptune_player_lib::volume_cli(&a[2..]); return; }
    if a.get(1).map(|s| s == "--rg-canais").unwrap_or(false) { chiptune_player_lib::canais::cli(); return; }
    chiptune_player_lib::run()
}
