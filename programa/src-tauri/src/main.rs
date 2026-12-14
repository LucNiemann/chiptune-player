// Chiptune Player (programa) — sem janela de console no Windows
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
fn main() { chiptune_player_lib::run() }
