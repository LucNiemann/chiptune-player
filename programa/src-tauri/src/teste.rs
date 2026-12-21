// Teste do player nativo sem placa de som: rg-teste arquivo saida.wav [faixa] [voltas] [max_s]
// Usa a mesma lógica do programa (loops, fade, silêncio, equalizador, limitador) e grava um WAV.
use chiptune_player_lib::{motor::Cls, player::{self, Player}};
fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a.len() < 3 { eprintln!("uso: rg-teste arquivo saida.wav [faixa] [voltas] [max_s]"); std::process::exit(1); }
    let dados = std::fs::read(&a[1]).expect("arquivo");
    let sub: i32 = a.get(3).and_then(|x| x.parse().ok()).unwrap_or(0);
    let voltas: u32 = a.get(4).and_then(|x| x.parse().ok()).unwrap_or(2);
    let max_s: f64 = a.get(5).and_then(|x| x.parse().ok()).unwrap_or(600.0);
    let ext = a[1].rsplit('.').next().unwrap_or("");
    let cls = Cls::da_extensao(ext).expect("formato");
    let p = Player::novo(std::env::temp_dir(), Box::new(|_| {}), false).unwrap();
    if let Some(sr) = std::env::var("RG_SR").ok().and_then(|s| s.parse().ok()) { p.estado.lock().unwrap().sr = sr; }   // taxa da placa de som (padrão 44100)
    p.abrir(cls, dados, &a[1], sub, voltas, None).expect("abrir");
    let mut e = p.estado.lock().unwrap();
    let f = e.faixa.as_mut().unwrap();
    let info = f.motor.dur_info(voltas, player::FADE_MS);
    eprintln!("{} vozes={} sub={}/{} titulo={:?} dur={}", cls.nome(), f.motor.vozes()["names"].as_array().unwrap().len(), f.motor.subfaixa(), f.motor.num_subfaixas(), f.motor.titulo(), info);
    // os chips que o motor informa (a linha "plataforma e chips" do player sai daqui)
    let vz = f.motor.vozes();
    eprintln!("chips={}", vz["groups"].as_array().unwrap().iter().map(|g| g["name"].as_str().unwrap_or("").to_string()).collect::<Vec<_>>().join(" | "));
    eprintln!("chips do Furnace={}", vz["chips"]); eprintln!("canais={}", vz["names"].as_array().unwrap().iter().map(|g| g.as_str().unwrap_or("").to_string()).collect::<Vec<_>>().join(","));
    if std::env::var("RG_SO_INFO").is_ok() { return; }
    // RG_SEEK=ms: mede quanto o avanço leva (a barra de tempo)
    if let Some(ms) = std::env::var("RG_SEEK").ok().and_then(|s| s.parse::<f64>().ok()) {
        let t = std::time::Instant::now(); f.motor.seek(ms);
        eprintln!("avanço até {:.0} s: {:.2} s", ms / 1000.0, t.elapsed().as_secs_f64());
    }
    let own = info["own"].as_bool().unwrap_or(false);
    f.set_duracao(info["durMs"].as_f64().unwrap_or(0.0), own, info["report"].as_f64().unwrap_or(0.0), player::FADE_MS);
    let sr = e.sr;
    let (l, r) = player::renderizar_offline(&mut e, max_s);
    eprintln!("renderizou {:.1} s", l.len() as f64 / sr as f64);
    let mut w = Vec::with_capacity(44 + l.len() * 4);
    let ds = (l.len() * 4) as u32;
    w.extend_from_slice(b"RIFF"); w.extend_from_slice(&(36 + ds).to_le_bytes()); w.extend_from_slice(b"WAVEfmt ");
    w.extend_from_slice(&16u32.to_le_bytes()); w.extend_from_slice(&1u16.to_le_bytes()); w.extend_from_slice(&2u16.to_le_bytes());
    w.extend_from_slice(&sr.to_le_bytes()); w.extend_from_slice(&(sr * 4).to_le_bytes()); w.extend_from_slice(&4u16.to_le_bytes()); w.extend_from_slice(&16u16.to_le_bytes());
    w.extend_from_slice(b"data"); w.extend_from_slice(&ds.to_le_bytes());
    for i in 0..l.len() { for x in [l[i], r[i]] { w.extend_from_slice(&((x.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes()); } }
    std::fs::write(&a[2], w).unwrap();
}
