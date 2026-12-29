// Chiptune Player (programa de PC) — osciloscópio de cada canal, nativo.
// Um processo à parte (o próprio programa com --rg-canais, sem janela) abre a mesma música uma vez por canal, com só
// aquele canal soando, e anda um pouco à frente do som. O player guarda os blocos numerados pelo quadro da música e, a
// cada quadro da tela, entrega a janela que está saindo na caixa de som naquele instante. Se o processo ficar para
// trás, ele pula para o ponto certo: a tela nunca mostra som velho.
// (processo à parte porque os motores em C têm estado global; assim ele também nunca segura o som nem a janela)
use std::ffi::{c_int, c_long, c_uint, c_void};
use std::io::{Read, Write};

pub const DEC: usize = 2;      // metade da taxa: sobra detalhe para a tela
pub const W: usize = 512;      // janela de cada canal (amostras já reduzidas)
const B: usize = 1024;         // quadros por bloco

extern "C" {
    fn rgm_vgm_open(d: *const u8, len: c_uint, rate: c_uint) -> c_int;
    fn rgm_vgm_close();
    fn rgm_vgm_scope_open(d: *const u8, len: c_uint, rate: c_uint) -> c_int;
    fn rgm_vgm_scope_render(n: c_uint) -> c_int;
    fn rgm_vgm_scope_out() -> *mut f32;
    fn rgm_vgm_scope_seek_ms(ms: f64);
    fn rgm_vgm_scope_close();
    fn rgm_gme_scope_open(d: *const c_void, len: c_long, rate: c_int, t: c_int) -> c_int;
    fn rgm_gme_scope_render(n: c_int) -> c_int;
    fn rgm_gme_scope_out() -> *mut f32;
    fn rgm_gme_scope_seek_ms(ms: c_int);
    fn rgm_gme_scope_close();
    fn rgm_xmp_scope_open(d: *mut c_void, len: c_long, rate: c_int, loops: c_int) -> c_int;
    fn rgm_xmp_scope_render(n: c_int) -> c_int;
    fn rgm_xmp_scope_out() -> *mut f32;
    fn rgm_xmp_scope_seek_ms(ms: c_int);
    fn rgm_xmp_scope_close();
    fn rgm_sid_open(d: *const u8, len: c_uint, rate: c_uint, song: c_uint) -> c_int;
    fn rgm_sid_close();
    fn rgm_sid_scope_open(d: *const u8, len: c_uint, rate: c_uint, song: c_uint) -> c_int;
    fn rgm_sid_scope_render(n: c_uint) -> c_int;
    fn rgm_sid_scope_out() -> *mut f32;
    fn rgm_sid_scope_skip(n: c_uint);
    fn rgm_sid_scope_close();
}

/// motores que separam os canais
pub fn separa(cls: &str) -> bool { matches!(cls, "vgm" | "gme" | "xmp" | "sid" | "fur") }

// ───────────── o processo à parte ─────────────
struct Copias { cls: u8, dados: Vec<u8>, nome: String, sub: i32, sr: u32, n: usize, zero: bool, vazio: Vec<f32> }
impl Copias {
    fn abrir(cls: u8, dados: Vec<u8>, nome: String, sub: i32, sr: u32) -> Copias {
        let mut c = Copias { cls, dados, nome, sub, sr, n: 0, zero: true, vazio: vec![] };
        c.n = c.abre();
        c
    }
    fn abre(&mut self) -> usize {
        let (p, l, sr) = (self.dados.as_mut_ptr(), self.dados.len(), self.sr);
        let n = unsafe { match self.cls {
            // a lista de canais vem do player normal, que fica aberto
            b'v' => if rgm_vgm_open(p, l as c_uint, sr) != 0 { 0 } else { rgm_vgm_scope_open(p, l as c_uint, sr) },
            b'g' => rgm_gme_scope_open(p as _, l as c_long, sr as c_int, self.sub),
            b'x' => rgm_xmp_scope_open(p as _, l as c_long, sr as c_int, 30000),   // (as voltas do loop não acabam)
            b's' => if rgm_sid_open(p, l as c_uint, sr, self.sub as c_uint + 1) != 0 { 0 } else {
                let n = rgm_sid_scope_open(p, l as c_uint, sr, self.sub as c_uint + 1); rgm_sid_close(); n },
            // projeto de tracker: o Furnace entrega a onda de todos os canais numa passada só (não precisa de cópias)
            b'f' => match crate::furnace::furnace(sr) {
                Ok(f) if f.scope.is_some() => {
                    let nm = crate::furnace::cstr(&self.nome);
                    if (f.load)(p, l as c_int, nm.as_ptr()) == 0 { 0 } else { if self.sub > 0 && self.sub < (f.subsongs)() { (f.subsong)(self.sub); } (f.channels)() }
                }
                _ => 0,
            },
            _ => 0,
        } };
        self.zero = true;
        n.max(0) as usize
    }
    fn vai(&mut self, ms: f64) {
        if ms <= 0.0 && self.zero { return; }
        unsafe { match self.cls {
            b'v' => rgm_vgm_scope_seek_ms(ms), b'g' => rgm_gme_scope_seek_ms(ms as c_int), b'x' => rgm_xmp_scope_seek_ms(ms as c_int),
            b'f' => if let Some((_, _, vai)) = crate::furnace::furnace(self.sr).ok().and_then(|f| f.scope) { vai(ms.max(0.0)) },
            _ => { if !self.zero { rgm_sid_scope_close(); self.n = self.abre(); }   // o SID não volta: começa de novo e avança
                   if ms > 0.0 { rgm_sid_scope_skip((ms / 1000.0 * self.sr as f64) as c_uint); } }
        } }
        self.zero = false;
    }
    fn bloco(&mut self) -> &[f32] {
        self.zero = false;
        unsafe {
            let p = match self.cls {
                b'v' => { rgm_vgm_scope_render(B as c_uint); rgm_vgm_scope_out() } b'g' => { rgm_gme_scope_render(B as c_int); rgm_gme_scope_out() }
                b'x' => { rgm_xmp_scope_render(B as c_int); rgm_xmp_scope_out() }
                b'f' => match crate::furnace::furnace(self.sr).ok().and_then(|f| f.scope) { Some((r, o, _)) if r(B as c_int) as usize == self.n => o(), _ => { self.vazio.resize(self.n * B, 0.0); self.vazio.as_mut_ptr() } },
                _ => { rgm_sid_scope_render(B as c_uint); rgm_sid_scope_out() }
            };
            std::slice::from_raw_parts(p, self.n * B)
        }
    }
}
impl Drop for Copias {
    fn drop(&mut self) { unsafe { match self.cls { b'v' => { rgm_vgm_scope_close(); rgm_vgm_close(); } b'g' => rgm_gme_scope_close(), b'x' => rgm_xmp_scope_close(), b'f' => {}, _ => rgm_sid_scope_close() } } }
}

enum Ped { Abre { id: u32, cls: u8, sub: i32, sr: u32, nome: String, dados: Vec<u8> }, Vai { ger: u32, ms: f64 }, Ate { ger: u32, q: u64 } }
fn le<const N: usize>(e: &mut impl Read) -> Option<[u8; N]> { let mut b = [0u8; N]; e.read_exact(&mut b).ok()?; Some(b) }
fn le_pedido(e: &mut impl Read) -> Option<Ped> {
    let u = |b: [u8; 4]| u32::from_le_bytes(b);
    Some(match le::<1>(e)?[0] {
        b'O' => {
            let id = u(le(e)?); let cls = le::<1>(e)?[0]; let sub = u(le(e)?) as i32; let sr = u(le(e)?);
            let mut nome = vec![0u8; u(le(e)?) as usize]; e.read_exact(&mut nome).ok()?; let nome = String::from_utf8_lossy(&nome).to_string();
            let mut dados = vec![0u8; u(le(e)?) as usize]; e.read_exact(&mut dados).ok()?;
            Ped::Abre { id, cls, sub, sr, nome, dados }
        }
        b'S' => Ped::Vai { ger: u(le(e)?), ms: f64::from_le_bytes(le(e)?) },
        b'A' => Ped::Ate { ger: u(le(e)?), q: u64::from_le_bytes(le(e)?) },
        _ => return None,
    })
}

/// `--rg-canais`: pedidos pela entrada, blocos pela saída; termina sozinho quando o programa fecha
pub fn cli() {
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || { let mut e = std::io::BufReader::new(std::io::stdin()); while let Some(p) = le_pedido(&mut e) { if tx.send(p).is_err() { break; } } });
    let mut s = std::io::stdout().lock();
    let (mut c, mut ger, mut feito, mut ate): (Option<Copias>, u32, u64, u64) = (None, 0, 0, 0);
    loop {
        let pode = ger > 0 && feito < ate && c.as_ref().map(|c| c.n > 0).unwrap_or(false);
        let p = if pode { match rx.try_recv() { Ok(p) => Some(p), Err(std::sync::mpsc::TryRecvError::Empty) => None, Err(_) => return } }
                else { match rx.recv() { Ok(p) => Some(p), Err(_) => return } };
        match p {
            Some(Ped::Abre { id, cls, sub, sr, nome, dados }) => {
                drop(c.take()); ger = 0;
                let x = Copias::abrir(cls, dados, nome, sub, sr);
                let mut b = vec![b'N']; b.extend(id.to_le_bytes()); b.extend((x.n as u32).to_le_bytes());
                if s.write_all(&b).and_then(|_| s.flush()).is_err() { return; }
                c = Some(x);
            }
            Some(Ped::Vai { ger: g, ms }) => { if let Some(c) = c.as_mut() { c.vai(ms); } ger = g; feito = 0; ate = 0; }
            Some(Ped::Ate { ger: g, q }) => if g == ger { ate = ate.max(q); },
            None => {
                let c = c.as_mut().unwrap(); let n = c.n; let src = c.bloco();
                let mut b = Vec::with_capacity(17 + n * B / DEC * 4);
                b.push(b'B'); b.extend(ger.to_le_bytes()); b.extend(feito.to_le_bytes()); b.extend((n as u32).to_le_bytes());
                for v in 0..n { for i in 0..B / DEC { let k = v * B + i * DEC; b.extend(((src[k] + src[k + 1]) * 0.5).to_le_bytes()); } }
                feito += B as u64;
                if s.write_all(&b).and_then(|_| s.flush()).is_err() { return; }
            }
        }
    }
}

// ───────────── do lado do programa ─────────────
/// o que está tocando agora (player.rs)
#[derive(Clone)]
pub struct Agora { pub serie: u32, pub sub: i32, pub epoca: u32, pub origem_ms: f64, pub q: u64, pub cls: &'static str, pub sr: u32, pub nome: std::sync::Arc<String>, pub dados: std::sync::Arc<Vec<u8>> }

/// (canais, fração do gatilho de cada um, amostras W por canal). Canais: -1 = abrindo, 0 = este arquivo não separa
pub struct Janela { pub n: i32, pub frac: Vec<f32>, pub dados: Vec<f32> }

#[cfg(desktop)]
mod pc {
    use super::*;
    use std::process::{Child, ChildStdin};
    use std::sync::Mutex;
    use std::time::Instant;
    #[derive(Default)]
    struct Est {
        filho: Option<(Child, ChildStdin)>, vida: u32, quedas: u32,
        id: u32, chave: (u32, i32), n: Option<usize>,
        epoca: u32, ger: u32, base: u64, ate: u64, pronto: u64, quando: Option<Instant>, saltos: u32, espera: Option<Instant>,
        cap: usize, buf: Vec<Vec<f32>>,
    }
    static EST: Mutex<Option<Est>> = Mutex::new(None);

    fn manda(e: &mut Est, b: &[u8]) {
        let caiu = match e.filho.as_mut() { Some((_, i)) => i.write_all(b).and_then(|_| i.flush()).is_err(), None => true };
        if caiu { derruba(e); }
    }
    fn derruba(e: &mut Est) {
        if let Some((mut f, _)) = e.filho.take() { let _ = f.kill(); let _ = f.wait(); }
        e.quedas += 1; e.chave = (0, 0); e.n = None; e.epoca = 0; e.espera = None;
        crate::registra("canais: o processo do osciloscópio caiu");
    }
    fn nasce(e: &mut Est) -> bool {
        if e.filho.is_some() { return true; }
        if e.quedas >= 4 { return false; }   // está caindo sempre: desiste (o som não depende dele)
        let mut cmd = std::process::Command::new(match std::env::current_exe() { Ok(x) => x, Err(_) => return false });
        cmd.arg("--rg-canais").stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::null());
        crate::pc::discreto(&mut cmd, false);
        let mut f = match cmd.spawn() { Ok(f) => f, Err(x) => { crate::registra(&format!("canais: {}", x)); e.quedas += 1; return false; } };
        let (i, mut s) = (f.stdin.take().unwrap(), std::io::BufReader::with_capacity(1 << 17, f.stdout.take().unwrap()));
        e.vida += 1; let vida = e.vida;
        e.filho = Some((f, i));
        std::thread::spawn(move || {
            let u = |b: [u8; 4]| u32::from_le_bytes(b);
            loop {
                let Some(t) = le::<1>(&mut s) else { break };
                if t[0] == b'N' {
                    let (Some(id), Some(n)) = (le(&mut s), le(&mut s)) else { break };
                    let mut g = EST.lock().unwrap(); let Some(e) = g.as_mut() else { break };
                    if e.vida == vida && e.id == u(id) { let n = u(n) as usize; e.espera = None; e.n = Some(n); e.buf = vec![vec![0.0; e.cap]; n]; }
                } else {
                    let (Some(ger), Some(q), Some(n)) = (le(&mut s), le(&mut s), le(&mut s)) else { break };
                    let n = u(n) as usize; let mut b = vec![0u8; n * B / DEC * 4];
                    if s.read_exact(&mut b).is_err() { break; }
                    let mut g = EST.lock().unwrap(); let Some(e) = g.as_mut() else { break };
                    if e.vida != vida || e.ger != u(ger) || e.buf.len() != n { continue; }
                    let q = e.base + u64::from_le_bytes(q); let p0 = (q / DEC as u64) as usize;
                    for v in 0..n { for i in 0..B / DEC { let o = (v * B / DEC + i) * 4; e.buf[v][(p0 + i) % e.cap] = f32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]]); } }
                    e.pronto = q + B as u64; e.espera = None;
                }
            }
            if let Some(e) = EST.lock().unwrap().as_mut() { if e.vida == vida && e.filho.is_some() { derruba(e); } }
        });
        true
    }

    pub fn quadro(a: &Agora) -> Janela {
        let nada = |n| Janela { n, frac: vec![], dados: vec![] };
        if !separa(a.cls) { return nada(0); }
        let mut g = EST.lock().unwrap();
        let e = g.get_or_insert_with(Est::default);
        if !nasce(e) { return nada(0); }
        if e.chave != (a.serie, a.sub) {
            // ainda ocupado com a música anterior (o SID avançando, por exemplo): começa um processo novo em vez de esperar
            if e.espera.map(|t| t.elapsed().as_millis() > 120).unwrap_or(false) {
                if let Some((mut f, _)) = e.filho.take() { let _ = f.kill(); let _ = f.wait(); }
                if !nasce(e) { return nada(0); }
            }
            e.espera = Some(Instant::now());
            e.chave = (a.serie, a.sub); e.id += 1; e.n = None; e.epoca = 0; e.ger += 1; e.saltos = 0;
            e.cap = a.sr as usize / DEC * 3;
            let mut b = vec![b'O']; b.extend(e.id.to_le_bytes()); b.push(a.cls.as_bytes()[0]); b.extend(a.sub.to_le_bytes()); b.extend(a.sr.to_le_bytes());
            b.extend((a.nome.len() as u32).to_le_bytes()); b.extend_from_slice(a.nome.as_bytes());
            b.extend((a.dados.len() as u32).to_le_bytes()); b.extend_from_slice(&a.dados);
            manda(e, &b);
        }
        let n = match e.n { None => return nada(-1), Some(0) => return nada(0), Some(n) => n };
        let sr = a.sr as u64;
        // ficou para trás (computador ocupado, janela fechada há um tempo): pula para perto do que está tocando
        let atrasou = e.epoca == a.epoca && e.espera.is_none() && e.pronto + sr / 2 < a.q && e.quando.map(|t| t.elapsed().as_millis() as u64 > 1200 * (1 + e.saltos.min(6) as u64)).unwrap_or(true);
        if e.epoca != a.epoca || atrasou {
            if atrasou { e.saltos += 1; }
            e.epoca = a.epoca; e.ger += 1;
            // perto do começo: acompanha desde o começo; senão, começa um tico à frente do som
            // (o SID não pula: avança até lá. O osciloscópio já começa um pouco à frente, para não ter que correr atrás)
            e.base = if a.q < sr * 2 && a.cls == "sid" && a.origem_ms > 500.0 { (a.q + (sr as f64 * (0.2 + a.origem_ms * 0.000012)) as u64) / 2 * 2 }
                else if a.q < sr * 2 { 0 } else { (a.q + sr / 5 * (1 + e.saltos.min(9) as u64)) / 2 * 2 };
            e.ate = 0; e.pronto = e.base; e.quando = Some(Instant::now()); e.espera = e.quando;
            for b in e.buf.iter_mut() { b.fill(0.0); }
            let ms = a.origem_ms + e.base as f64 / a.sr as f64 * 1000.0;
            let mut b = vec![b'S']; b.extend(e.ger.to_le_bytes()); b.extend(ms.to_le_bytes()); manda(e, &b);
        }
        let alvo = (a.q + sr * 6 / 10).saturating_sub(e.base);
        if alvo >= e.ate + B as u64 {
            e.ate = alvo; let mut b = vec![b'A']; b.extend(e.ger.to_le_bytes()); b.extend(alvo.to_le_bytes()); manda(e, &b);
        }
        if e.buf.len() != n { return nada(-1); }
        // a janela que está saindo na caixa de som. Ainda não chegou aqui: linha parada (nunca som atrasado)
        let pos = (a.q / DEC as u64) as usize; let cap = e.cap;
        let mut j = Janela { n: n as i32, frac: vec![0.0; n], dados: vec![0.0; n * W] };
        if e.pronto < a.q || a.q < e.base || pos < 3 * W + 1 { return j; }
        for v in 0..n {
            let b = &e.buf[v]; let at = |k: usize| b[k % cap];
            let ini = pos - W;
            let (mut mn, mut mx) = (f32::MAX, f32::MIN);
            for k in pos - 2 * W..pos { let x = at(k); mn = mn.min(x); mx = mx.max(x); }
            // gatilho: a subida mais recente que passa pelo meio da onda, com histerese e a fração da amostra
            let (mut st, mut fr) = (ini, 0.0);
            if mx - mn > 1e-4 {
                let (lvl, h, mut armado) = ((mx + mn) / 2.0, (mx - mn) * 0.08, false);
                for k in ini - W..=ini {
                    let (a0, a1) = (at(k - 1), at(k));
                    if a0 < lvl - h { armado = true; }
                    if armado && a0 < lvl && a1 >= lvl { st = k - 1; let d = a1 - a0; fr = (lvl - a0) / if d != 0.0 { d } else { 1.0 }; armado = false; }
                }
            }
            for i in 0..W { j.dados[v * W + i] = at(st + i); }
            j.frac[v] = fr;
        }
        j
    }
}
#[cfg(desktop)]
pub use pc::quadro;
#[cfg(not(desktop))]
pub fn quadro(_: &Agora) -> Janela { Janela { n: 0, frac: vec![], dados: vec![] } }
