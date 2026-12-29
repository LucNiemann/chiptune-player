// Chiptune Player (programa) — o player nativo: renderiza o motor um pouco adiante, cuida das voltas do loop,
// do fade do fim, do silêncio que encerra a faixa, do equalizador, do volume e do limitador, e entrega o som
// para a placa de som (cpal: WASAPI no Windows, ALSA/PulseAudio no Linux, AAudio no Android).
// É a mesma lógica do pump() do rg-player.js, só que tocando fora do navegador — a música continua mesmo
// com a janela minimizada ou a tela do celular apagada.
use crate::motor::{Cls, Motor};
use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

pub const FADE_MS: f64 = 5000.0;
const SILENCIO_FIM_MS: f64 = 4000.0;     // silêncio contínuo (depois de já ter tocado) que encerra a faixa
const SEM_SOM_FIM_MS: f64 = 15000.0;     // faixa que nunca soou
const BLOCO: usize = 1024;               // quadros por bloco renderizado
const ADIANTE_S: f64 = 0.30;             // quanto fica pronto adiante (mudo/solo e busca respondem rápido)
const TAP_N: usize = 32768;              // últimas amostras (antes do volume) para o espectro e o osciloscópio

/// filtro peaking (o mesmo BiquadFilter 'peaking' do WebAudio)
#[derive(Clone)]
struct Biquad { b0: f32, b1: f32, b2: f32, a1: f32, a2: f32, z: [[f32; 2]; 2], hz: f64, q: f64, db: f64 }
impl Biquad {
    fn novo(sr: f64, hz: f64, db: f64, q: f64) -> Biquad {
        let a = 10f64.powf(db / 40.0);
        let w = 2.0 * std::f64::consts::PI * hz / sr;
        let al = w.sin() / (2.0 * q.max(1e-4));
        let c = w.cos();
        let a0 = 1.0 + al / a;
        Biquad { b0: ((1.0 + al * a) / a0) as f32, b1: (-2.0 * c / a0) as f32, b2: ((1.0 - al * a) / a0) as f32,
                 a1: (-2.0 * c / a0) as f32, a2: ((1.0 - al / a) / a0) as f32, z: [[0.0; 2]; 2], hz, q, db }
    }
    #[inline] fn passa(&mut self, ch: usize, x: f32) -> f32 {
        let z = &mut self.z[ch];
        let y = self.b0 * x + z[0];
        z[0] = self.b1 * x - self.a1 * y + z[1];
        z[1] = self.b2 * x - self.a2 * y;
        y
    }
}

#[inline] fn limitador(x: f32) -> f32 {   // linear até 0,8; depois curva suave (o WaveShaper do player web)
    let a = x.abs();
    let y = if a <= 0.8 { a } else { 0.8 + 0.2 * ((a - 0.8) / 0.2).tanh() };
    if x < 0.0 { -y } else { y }
}

pub enum Evento {
    Posicao { pos_ms: f64, dur_ms: f64, tocado: u64, pronto: u64 },
    Fim,
}

pub struct Faixa {
    pub motor: Motor,
    pub voltas: u32,
    pub dur_ms: f64,
    pub proprio: bool,
    pub report_ms: f64,
    pub fade_ms: f64,
    relogio_ms: f64,
    pos_render: f64,
    fading: bool,
    fade_ini: f64,
    ouviu: bool,
    silencio_ms: f64,
    renderizado_ms: f64,
    dados: Option<Arc<Vec<u8>>>,  // o arquivo, para o osciloscópio por canal (canais.rs)
    nome: Arc<String>,            // o nome dele (alguns formatos de tracker só se reconhecem pelo nome)
    serie: u32,                   // número da música (muda a cada abertura)
    epoca: u32,                   // muda a cada salto (abrir, buscar, trocar de subfaixa)
    origem_ms: f64,               // o ponto da música depois do salto
    fonte_q: u64,                 // quadros da música feitos desde o salto
    fim_quadro: Option<u64>,
    fim_enviado: bool,
}

pub struct Estado {
    pub faixa: Option<Faixa>,
    pub volume: f32,
    vol_atual: f32,
    eq: Vec<Biquad>,
    pre: f32,
    eq_on: bool,
    pub pausado: bool,
    pub sr: u32,
    tap: VecDeque<[f32; 2]>,   // esquerdo e direito
    tap_fim: u64,             // quadro (do contador de renderizados) da última amostra do tap
    pub tempo: crate::tempo::Tempo,   // velocidade e tom
}

pub struct Player {
    pub estado: Arc<Mutex<Estado>>,
    fila: Arc<Mutex<VecDeque<f32>>>,
    tocados: Arc<AtomicU64>,     // quadros que já foram para a placa de som
    prontos: Arc<AtomicU64>,     // quadros renderizados
    limpar: Arc<AtomicBool>,
    pausa: Arc<AtomicBool>,
    pub pasta: PathBuf,
}

// ── o relógio do som: que quadro está saindo na caixa de som neste instante ──
// A placa pede o som em blocos (10 ms ou mais) e ainda leva um tempo para tocar cada um: sem esta conta o desenho andaria
// aos trancos e adiantado. Guardados no começo de cada pedido: o quadro, a hora e a demora que a placa informa.
static REL_Q: AtomicU64 = AtomicU64::new(0);
static REL_T: AtomicU64 = AtomicU64::new(0);
static REL_LAT: AtomicU64 = AtomicU64::new(0);
static EPOCA: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(1);
fn agora_us() -> u64 {
    static T0: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    T0.get_or_init(std::time::Instant::now).elapsed().as_micros() as u64 + 1
}
fn rel_marca(q: u64, lat: Option<Duration>) {
    REL_Q.store(q, Ordering::Relaxed);
    REL_LAT.store(lat.map(|d| d.as_micros() as u64).unwrap_or(0).min(400_000), Ordering::Relaxed);
    REL_T.store(agora_us(), Ordering::Release);
}

// o cpal::Stream não é Send em todas as plataformas, mas o Player fica parado num lugar só (estado do Tauri)
unsafe impl Send for Player {}
unsafe impl Sync for Player {}

impl Player {
    pub fn novo(pasta: PathBuf, eventos: Box<dyn Fn(Evento) + Send + 'static>, com_som: bool) -> Result<Player, String> {
        let fila = Arc::new(Mutex::new(VecDeque::<f32>::with_capacity(48000 * 2)));
        let tocados = Arc::new(AtomicU64::new(0));
        let prontos = Arc::new(AtomicU64::new(0));
        let limpar = Arc::new(AtomicBool::new(false));
        let pausa = Arc::new(AtomicBool::new(false));
        // a saída de som fica numa thread própria, que também a reabre se o sistema derrubar
        // (fone desconectado, outro programa pegou o som, Android que fechou o fluxo em segundo plano)
        let sr = if com_som { iniciar_saida(fila.clone(), tocados.clone(), limpar.clone(), pausa.clone()) } else { 44100 };
        let estado = Arc::new(Mutex::new(Estado {
            faixa: None, volume: 1.0, vol_atual: 1.0, eq: vec![], pre: 1.0, eq_on: false, pausado: false, sr,
            tap: VecDeque::with_capacity(TAP_N), tap_fim: 0, tempo: crate::tempo::Tempo::novo(),
        }));
        let p = Player { estado, fila, tocados, prontos, limpar, pausa, pasta };
        if com_som { p.iniciar_threads(eventos); }
        Ok(p)
    }

    fn iniciar_threads(&self, eventos: Box<dyn Fn(Evento) + Send + 'static>) {
        let (est, fila, tocados, prontos, limpar) = (self.estado.clone(), self.fila.clone(), self.tocados.clone(), self.prontos.clone(), self.limpar.clone());
        std::thread::Builder::new().name("rg-render".into()).spawn(move || {
            let mut ultimo_aviso = std::time::Instant::now();
            loop {
                let (sr, pausado) = { let e = est.lock().unwrap(); (e.sr, e.pausado) };
                let adiante = (sr as f64 * ADIANTE_S) as u64;
                let falta = prontos.load(Ordering::Relaxed).saturating_sub(tocados.load(Ordering::Relaxed));
                let mut fez = false;
                if !pausado && falta < adiante && !limpar.load(Ordering::Relaxed) {
                    let mut e = est.lock().unwrap();
                    let mut l = vec![0f32; BLOCO];
                    let mut r = vec![0f32; BLOCO];
                    if e.renderizar_bloco(&mut l, &mut r, prontos.load(Ordering::Relaxed)) {
                        let mut q = fila.lock().unwrap();
                        for i in 0..BLOCO { q.push_back(l[i]); q.push_back(r[i]); }
                        drop(q);
                        prontos.fetch_add(BLOCO as u64, Ordering::Relaxed);
                        fez = true;
                    }
                }
                // posição e fim, ~4 vezes por segundo
                if ultimo_aviso.elapsed() >= Duration::from_millis(240) {
                    ultimo_aviso = std::time::Instant::now();
                    let mut e = est.lock().unwrap();
                    let (t, p) = (tocados.load(Ordering::Relaxed), prontos.load(Ordering::Relaxed));
                    let sr = e.sr as f64;
                    let vel = if e.tempo.ativo { e.tempo.speed } else { 1.0 };
                    if let Some(f) = e.faixa.as_mut() {
                        // o que está na fila ainda vai tocar: em tempo da música, multiplicado pela velocidade
                        let lag = p.saturating_sub(t) as f64 / sr * 1000.0 * vel;
                        let mut pos = (f.pos_render - lag).max(0.0);
                        let terminou = f.fim_quadro.map(|q| t >= q).unwrap_or(false);
                        if terminou { pos = pos.max(f.dur_ms); }
                        eventos(Evento::Posicao { pos_ms: pos, dur_ms: f.report_ms, tocado: t, pronto: p });
                        if terminou && !f.fim_enviado { f.fim_enviado = true; eventos(Evento::Fim); }
                    }
                }
                if !fez { std::thread::sleep(Duration::from_millis(4)); }
            }
        }).expect("thread de som");
    }

    /// para tudo e esvazia o que estava pronto (troca de faixa, busca)
    pub fn esvaziar(&self) {
        self.limpar.store(true, Ordering::SeqCst);
        // a placa de som esvazia a fila no próximo pedido; aqui só espera um pouco para não misturar
        for _ in 0..50 { if !self.limpar.load(Ordering::SeqCst) { break; } std::thread::sleep(Duration::from_millis(2)); }
        self.fila.lock().unwrap().clear();
        self.limpar.store(false, Ordering::SeqCst);
        let t = self.tocados.load(Ordering::SeqCst);
        self.prontos.store(t, Ordering::SeqCst);
        let mut e = self.estado.lock().unwrap();
        e.tap.clear(); e.tap_fim = t;
        e.tempo.limpa();
    }

    pub fn tocados(&self) -> u64 { self.tocados.load(Ordering::Relaxed) }
    pub fn prontos(&self) -> u64 { self.prontos.load(Ordering::Relaxed) }

    /// o quadro que está saindo na caixa de som agora (com a demora da placa descontada)
    pub fn tocando(&self, sr: u32) -> u64 {
        let t = self.tocados.load(Ordering::Relaxed);
        let h = REL_T.load(Ordering::Acquire);
        if h == 0 || self.pausa.load(Ordering::Relaxed) { return t; }
        let d = agora_us().saturating_sub(h) as f64 - REL_LAT.load(Ordering::Relaxed) as f64;
        let q = REL_Q.load(Ordering::Relaxed) as f64 + d / 1e6 * sr as f64;
        // nunca passa do que já foi para a placa, nem fica mais de meio segundo atrás
        (q.max(0.0) as u64).clamp(t.saturating_sub(sr as u64 / 2), t)
    }

    /// tudo o que a tela precisa, do mesmo instante: `n` amostras (mono), os níveis do VU e o ponto da música para os canais
    pub fn quadro(&self, n: usize) -> (Vec<f32>, [f32; 4], Option<crate::canais::Agora>) {
        let e = self.estado.lock().unwrap();
        let t = self.tocando(e.sr);
        let (fim, len) = (e.tap_fim as i64, e.tap.len() as i64);
        let ini = fim - len;
        let mut v = vec![0f32; n];
        for i in 0..n { let k = t as i64 - n as i64 + i as i64 - ini; if k >= 0 && k < len { let a = e.tap[k as usize]; v[i] = (a[0] + a[1]) * 0.5; } }
        let mut o = [0f32; 4];
        for q in t as i64 - 2048..t as i64 {
            let k = q - ini; if k < 0 || k >= len { continue; }
            let a = e.tap[k as usize];
            for c in 0..2 { o[c] += a[c] * a[c]; o[c + 2] = o[c + 2].max(a[c].abs()); }
        }
        for c in 0..2 { o[c] = (o[c] / 2048.0).sqrt(); }
        let vel = if e.tempo.ativo { e.tempo.speed } else { 1.0 };
        let ag = e.faixa.as_ref().and_then(|f| f.dados.as_ref().map(|d| {
            let lag = (self.prontos.load(Ordering::Relaxed).saturating_sub(t)) as f64 * vel;
            crate::canais::Agora { serie: f.serie, sub: f.motor.subfaixa(), epoca: f.epoca, origem_ms: f.origem_ms, q: (f.fonte_q as f64 - lag).max(0.0) as u64, cls: f.motor.cls.nome(), sr: e.sr, nome: f.nome.clone(), dados: d.clone() }
        }));
        (v, o, ag)
    }

    /// as últimas `n` amostras (mono, antes do volume) que estão saindo na caixa de som agora
    pub fn amostras(&self, n: usize) -> Vec<f32> {
        let t = self.tocados.load(Ordering::Relaxed);
        let e = self.estado.lock().unwrap();
        let mut v = vec![0f32; n];
        let fim = e.tap_fim;                      // quadro da última amostra guardada
        let len = e.tap.len() as u64;
        // a amostra que está tocando agora é a de número t; as guardadas vão de fim-len até fim
        for i in 0..n {
            let q = t as i64 - n as i64 + i as i64;   // quadro que queremos
            let k = q - (fim as i64 - len as i64);
            if k >= 0 && (k as u64) < len { let a = e.tap[k as usize]; v[i] = (a[0] + a[1]) * 0.5; }
        }
        v
    }

    /// VU meter: [RMS esq., RMS dir., pico esq., pico dir.] do que está saindo agora (antes do volume, últimos ~45 ms)
    pub fn niveis(&self) -> [f32; 4] {
        let t = self.tocados.load(Ordering::Relaxed);
        let e = self.estado.lock().unwrap();
        let (n, len) = (2048i64, e.tap.len() as i64);
        let ini = e.tap_fim as i64 - len;
        let mut o = [0f32; 4];
        for q in (t as i64 - n)..(t as i64) {
            let k = q - ini;
            if k < 0 || k >= len { continue; }
            let a = e.tap[k as usize];
            for c in 0..2 { o[c] += a[c] * a[c]; o[c + 2] = o[c + 2].max(a[c].abs()); }
        }
        for c in 0..2 { o[c] = (o[c] / n as f32).sqrt(); }
        o
    }

    pub fn abrir(&self, cls: Cls, dados: Vec<u8>, nome: &str, sub: i32, voltas: u32, pdx: Option<(String, Vec<u8>)>) -> Result<(), String> {
        let sr = { let mut e = self.estado.lock().unwrap(); e.faixa = None; e.sr };   // fecha a anterior antes de abrir (estado global do C)
        self.esvaziar();
        let copia = if cfg!(desktop) && crate::canais::separa(cls.nome()) { Some(Arc::new(dados.clone())) } else { None };
        let motor = Motor::abrir(cls, dados, nome, sub, voltas, sr, pdx, self.pasta.clone())?;
        let copia = if crate::canais::separa(motor.cls.nome()) { copia } else { None };
        let ep = EPOCA.fetch_add(1, Ordering::Relaxed);
        let mut e = self.estado.lock().unwrap();
        e.faixa = Some(Faixa {
            dados: copia, nome: Arc::new(nome.rsplit('/').next().unwrap_or("").to_string()), serie: ep, epoca: ep, origem_ms: 0.0, fonte_q: 0,
            motor, voltas: voltas.max(1), dur_ms: 0.0, proprio: false, report_ms: 0.0, fade_ms: FADE_MS,
            relogio_ms: 0.0, pos_render: 0.0, fading: false, fade_ini: 0.0, ouviu: false, silencio_ms: 0.0,
            renderizado_ms: 0.0, fim_quadro: None, fim_enviado: false,
        });
        e.pausado = false;
        drop(e);
        self.pausa.store(false, Ordering::SeqCst);
        Ok(())
    }

    pub fn buscar(&self, ms: f64) {
        self.esvaziar();
        let mut e = self.estado.lock().unwrap();
        if let Some(f) = e.faixa.as_mut() {
            f.motor.seek(ms);
            f.fading = false; f.fim_quadro = None; f.fim_enviado = false; f.silencio_ms = 0.0; f.relogio_ms = ms; f.pos_render = ms;
            f.epoca = EPOCA.fetch_add(1, Ordering::Relaxed); f.fonte_q = 0;
            // o Furnace cai no começo do tique seguinte: os canais têm que sair do mesmo ponto
            f.origem_ms = if f.motor.cls == Cls::Fur { f.motor.pos_ms() } else { ms.max(0.0) };
        }
    }

    pub fn subfaixa(&self, i: i32) {
        self.esvaziar();
        let mut e = self.estado.lock().unwrap();
        if let Some(f) = e.faixa.as_mut() {
            f.motor.tocar_subfaixa(i);
            f.fading = false; f.fim_quadro = None; f.fim_enviado = false; f.ouviu = false; f.silencio_ms = 0.0;
            f.renderizado_ms = 0.0; f.relogio_ms = 0.0; f.pos_render = 0.0;
            f.epoca = EPOCA.fetch_add(1, Ordering::Relaxed); f.origem_ms = 0.0; f.fonte_q = 0;
        }
    }

    /// pausa na hora (a placa de som para de puxar; o que já estava pronto espera)
    pub fn pausar(&self, p: bool) {
        self.pausa.store(p, Ordering::SeqCst);
        self.estado.lock().unwrap().pausado = p;
    }

    pub fn parar(&self) {
        { self.estado.lock().unwrap().faixa = None; }
        self.esvaziar();
    }

    pub fn eq(&self, on: bool, pre_db: f64, faixas: &[(f64, f64, f64)]) {
        let mut e = self.estado.lock().unwrap();
        let sr = e.sr as f64;
        let fs: Vec<(f64, f64, f64)> = faixas.iter().cloned().filter(|b| b.0 > 0.0 && b.0 < sr / 2.0).collect();
        let igual = e.eq.len() == fs.len() && e.eq.iter().zip(fs.iter()).all(|(a, b)| (a.hz - b.0).abs() < 0.01 && (a.q - b.2).abs() < 0.001);
        let novos: Vec<Biquad> = fs.iter().map(|b| Biquad::novo(sr, b.0, b.1, b.2)).collect();
        if igual {   // mesmas faixas: troca só os coeficientes e mantém a memória do filtro (sem estalo)
            for (a, n) in e.eq.iter_mut().zip(novos.into_iter()) { let z = a.z; *a = n; a.z = z; }
        } else { e.eq = novos; }
        e.eq_on = on; e.pre = 10f64.powf(if on { pre_db } else { 0.0 } / 20.0) as f32;
    }
}

impl Estado {
    /// um bloco: motor → fim pela duração (fade) → silêncio → equalizador → volume → limitador
    fn renderizar_bloco(&mut self, l: &mut [f32], r: &mut [f32], quadro: u64) -> bool {
        let sr = self.sr as f64;
        let n = l.len();
        let Some(f) = self.faixa.as_mut() else { return false; };
        if !self.tempo.ativo { fonte(f, sr, l, r, quadro); }
        else {
            // velocidade e tom: a música entra no Tempo em blocos e sai já esticada/reamostrada
            let mut i = 0;
            let mut guarda = 0;
            while i < n && guarda < 256 {
                guarda += 1;
                i += self.tempo.sai(&mut l[i..], &mut r[i..]);
                if i >= n { break; }
                let k = BLOCO.min(self.tempo.espaco());
                if k == 0 { break; }
                let (mut sl, mut sr_) = (vec![0f32; k], vec![0f32; k]);
                fonte(f, sr, &mut sl, &mut sr_, quadro + i as u64);
                self.tempo.entra(&sl, &sr_);
            }
            for k in i..n { l[k] = 0.0; r[k] = 0.0; }
        }
        self.pos_processa(l, r, quadro);
        true
    }

    /// depois da música: guarda o som para a interface, equalizador, volume e limitador
    fn pos_processa(&mut self, l: &mut [f32], r: &mut [f32], quadro: u64) {
        let n = l.len();
        // guarda o som (antes do volume) para o espectro e o osciloscópio da interface
        for i in 0..n {
            if self.tap.len() >= TAP_N { self.tap.pop_front(); }
            self.tap.push_back([l[i], r[i]]);
        }
        self.tap_fim = quadro + n as u64;
        // equalizador + volume (com rampa curta, sem estalo) + limitador
        let alvo = self.volume;
        let pre = if self.eq_on { self.pre } else { 1.0 };
        for i in 0..n {
            self.vol_atual += (alvo - self.vol_atual) * 0.002;
            let (mut a, mut b) = (l[i] * pre, r[i] * pre);
            if self.eq_on { for q in self.eq.iter_mut() { a = q.passa(0, a); b = q.passa(1, b); } }
            l[i] = limitador(a * self.vol_atual); r[i] = limitador(b * self.vol_atual);
        }
    }
}

/// a música em si: motor → fim pela duração (fade) → silêncio que encerra a faixa
fn fonte(f: &mut Faixa, sr: f64, l: &mut [f32], r: &mut [f32], quadro: u64) {
    let n = l.len();
    let ms = n as f64 / sr * 1000.0;
    if f.fim_quadro.is_some() { l.fill(0.0); r.fill(0.0); }
    else {
        let mut fim = f.motor.render(l, r);
        f.relogio_ms += ms; f.fonte_q += n as u64;
        // VGM com loop e durações medidas: posição pelo próprio relógio (o motor volta a contar do início do loop)
        let pos = if f.proprio { f.relogio_ms } else { f.motor.pos_ms() };
        f.pos_render = pos;
        if f.proprio && f.dur_ms > 0.0 && !f.fading && pos >= f.dur_ms { f.fading = true; f.fade_ini = pos; }
        if f.fading {
            let fm = if f.fade_ms > 0.0 { f.fade_ms } else { FADE_MS };
            let g0 = 1.0 - (pos - f.fade_ini) / fm;
            let g1 = 1.0 - (pos + ms - f.fade_ini) / fm;
            for i in 0..n { let g = (g0 + (g1 - g0) * i as f64 / n as f64).max(0.0) as f32; l[i] *= g; r[i] *= g; }
            if g1 <= 0.0 { fim = true; }
        }
        // silêncio: faixas que terminam antes da duração informada
        let mut s = 0f32; let mut k = 0; while k < n { s += l[k] * l[k] + r[k] * r[k]; k += 4; }
        let silencio = (s / (n as f32 / 2.0)).sqrt() < 0.0008;
        f.renderizado_ms += ms;
        if !silencio { f.ouviu = true; f.silencio_ms = 0.0; } else { f.silencio_ms += ms; }
        if !f.motor.algum_mudo() && !f.fading {
            if f.ouviu && f.silencio_ms >= SILENCIO_FIM_MS { fim = true; }
            if !f.ouviu && f.renderizado_ms >= SEM_SOM_FIM_MS { fim = true; }
        }
        if fim { f.fim_quadro = Some(quadro + n as u64); }
    }
}

impl Faixa {
    /// a duração escolhida pela interface (loops medidos, subfaixas, ou a do próprio arquivo)
    pub fn set_duracao(&mut self, dur_ms: f64, proprio: bool, report_ms: f64, fade_ms: f64) {
        self.dur_ms = dur_ms.max(0.0); self.proprio = proprio; self.report_ms = report_ms.max(0.0);
        self.fade_ms = if fade_ms > 0.0 { fade_ms } else { FADE_MS };
        if self.fading && self.pos_render < self.dur_ms { self.fading = false; }
        self.motor.set_indefinido(proprio);
    }
}

// ── saída de som escolhida (MAIS > Saída de áudio): None = a padrão do sistema ──
static SAIDA_NOME: Mutex<Option<String>> = Mutex::new(None);
static SAIDA_TROCA: AtomicBool = AtomicBool::new(false);

/// identifica a saída padrão do sistema agora: muda quando a pessoa troca de caixa de som para fone (ou para outra placa).
/// Windows: o identificador do aparelho; Mac: o nome. No Linux e no Android o próprio sistema leva o som para a saída nova.
#[cfg(windows)]
fn padrao_agora() -> Option<String> {
    use windows::Win32::{Media::Audio::{eConsole, eRender, IMMDeviceEnumerator, MMDeviceEnumerator}, System::Com::{CoCreateInstance, CoInitializeEx, CoTaskMemFree, CLSCTX_ALL, COINIT_APARTMENTTHREADED}};
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);   // (já iniciado: não faz nada)
        let en: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).ok()?;
        let id = en.GetDefaultAudioEndpoint(eRender, eConsole).ok()?.GetId().ok()?;
        let s = id.to_string().ok();
        CoTaskMemFree(Some(id.0 as *const _));
        s
    }
}
#[cfg(target_os = "macos")]
fn padrao_agora() -> Option<String> {
    use cpal::traits::{DeviceTrait, HostTrait};
    cpal::default_host().default_output_device().and_then(|d| d.name().ok())
}
#[cfg(not(any(windows, target_os = "macos")))]
fn padrao_agora() -> Option<String> { None }

/// a saída escolhida pela pessoa está ligada agora?
fn escolhida_presente(n: &str) -> bool {
    use cpal::traits::{DeviceTrait, HostTrait};
    cpal::default_host().output_devices().map(|mut ds| ds.any(|d| d.name().map(|x| x == n).unwrap_or(false))).unwrap_or(false)
}

/// as saídas de som do sistema (nomes) e a escolhida agora (None = a padrão)
pub fn saidas() -> (Vec<String>, Option<String>, Option<String>) {
    use cpal::traits::{DeviceTrait, HostTrait};
    let host = cpal::default_host();
    let mut v: Vec<String> = vec![];
    if let Ok(ds) = host.output_devices() { for d in ds { if let Ok(n) = d.name() { if !v.contains(&n) { v.push(n); } } } }
    let padrao = host.default_output_device().and_then(|d| d.name().ok());
    (v, padrao, SAIDA_NOME.lock().unwrap().clone())
}

/// troca a saída de som (None = volta para a padrão); a thread da saída reabre o fluxo
pub fn escolher_saida(nome: Option<String>) {
    let nome = nome.filter(|n| !n.is_empty());
    let mut g = SAIDA_NOME.lock().unwrap();
    if *g == nome { return; }
    *g = nome;
    SAIDA_TROCA.store(true, Ordering::SeqCst);
}

fn saida_muda(fila: Arc<Mutex<VecDeque<f32>>>, tocados: Arc<AtomicU64>, limpar: Arc<AtomicBool>, pausa: Arc<AtomicBool>, sr: u32, parar: Arc<AtomicBool>) {
    std::thread::spawn(move || {
        let t0 = std::time::Instant::now();
        let mut feito = 0u64;
        loop {
            std::thread::sleep(Duration::from_millis(10));
            if parar.load(Ordering::SeqCst) { return; }   // apareceu uma placa de som
            let alvo = (t0.elapsed().as_secs_f64() * sr as f64) as u64;
            let n = alvo.saturating_sub(feito); feito = alvo;
            if limpar.load(Ordering::Relaxed) { fila.lock().unwrap().clear(); limpar.store(false, Ordering::Relaxed); }
            if pausa.load(Ordering::Relaxed) { continue; }
            let mut q = fila.lock().unwrap();
            let k = (n as usize).min(q.len() / 2);
            q.drain(..k * 2);
            tocados.fetch_add(k as u64, Ordering::Relaxed);
        }
    });
}

/// abre a saída de som e fica vigiando: se o fluxo cair (erro), parar de puxar som ou a saída padrão do sistema mudar
/// (caixa de som ↔ fone), abre de novo na saída certa.
/// Devolve a taxa de amostragem da placa de som (a primeira abertura).
fn iniciar_saida(fila: Arc<Mutex<VecDeque<f32>>>, tocados: Arc<AtomicU64>, limpar: Arc<AtomicBool>, pausa: Arc<AtomicBool>) -> u32 {
    let (tx, rx) = std::sync::mpsc::channel::<u32>();
    std::thread::Builder::new().name("rg-saida".into()).spawn(move || {
        let falhou = Arc::new(AtomicBool::new(false));
        let mut sr0 = 0u32;
        let mut muda: Option<Arc<AtomicBool>> = None;   // a saída muda ligada (e como parar ela)
        loop {
            falhou.store(false, Ordering::SeqCst);
            let padrao = padrao_agora();   // antes de abrir: se mudar no meio, a vigia percebe
            let r = abrir_saida(fila.clone(), tocados.clone(), limpar.clone(), pausa.clone(), falhou.clone(), if sr0 > 0 { Some(sr0) } else { None });
            let stream = match r {
                Ok((st, sr)) => { crate::registra(&format!("saída de som aberta: {} Hz", sr)); if sr0 == 0 { sr0 = sr; let _ = tx.send(sr); } Some(st) }
                Err(e) => {
                    crate::registra(&format!("sem saída de som ({})", e));
                    if sr0 == 0 { sr0 = 44100; let _ = tx.send(sr0); }
                    // sem placa de som: consome o som no tempo certo, em silêncio, e tenta de novo depois
                    if muda.is_none() {
                        let p = Arc::new(AtomicBool::new(false)); muda = Some(p.clone());
                        saida_muda(fila.clone(), tocados.clone(), limpar.clone(), pausa.clone(), sr0, p);
                    }
                    None
                }
            };
            // sem placa: tenta de novo a cada segundo (fone que ainda está conectando); quando abrir, a muda sai
            if stream.is_none() { std::thread::sleep(Duration::from_millis(1000)); continue; }
            if let Some(p) = muda.take() { p.store(true, Ordering::SeqCst); }
            // a pessoa escolheu uma saída que não está ligada: toca na padrão e volta para a escolhida quando ela aparecer
            let escolhida = SAIDA_NOME.lock().unwrap().clone();
            let na_padrao = escolhida.as_deref().map(|n| !escolhida_presente(n)).unwrap_or(true);
            let mut volta = 0u32;
            // vigia: erro do sistema, ou fluxo parado com som esperando
            let mut ultimo = tocados.load(Ordering::Relaxed);
            let mut parado = std::time::Instant::now();
            loop {
                std::thread::sleep(Duration::from_millis(300));
                if falhou.load(Ordering::SeqCst) { crate::registra("som: o fluxo caiu, abrindo de novo"); break; }
                if SAIDA_TROCA.swap(false, Ordering::SeqCst) { crate::registra("som: trocando a saída"); break; }
                if na_padrao {
                    let agora = padrao_agora();
                    if agora.is_some() && agora != padrao { crate::registra("som: a saída padrão do sistema mudou, indo para ela"); break; }
                    volta += 1;
                    if volta % 10 == 0 && escolhida.as_deref().map(escolhida_presente).unwrap_or(false) { crate::registra("som: a saída escolhida voltou"); break; }
                }
                let t = tocados.load(Ordering::Relaxed);
                let espera = fila.lock().map(|q| q.len() > 4096).unwrap_or(false);
                if t != ultimo || pausa.load(Ordering::Relaxed) || !espera { ultimo = t; parado = std::time::Instant::now(); }
                else if parado.elapsed() > Duration::from_millis(1500) { crate::registra("som: o fluxo parou, abrindo de novo"); break; }
            }
            drop(stream);
            std::thread::sleep(Duration::from_millis(50));
        }
    }).expect("thread da saída de som");
    rx.recv().unwrap_or(44100)
}

fn abrir_saida(fila: Arc<Mutex<VecDeque<f32>>>, tocados: Arc<AtomicU64>, limpar: Arc<AtomicBool>, pausa: Arc<AtomicBool>, falhou: Arc<AtomicBool>, sr_pedida: Option<u32>) -> Result<(cpal::Stream, u32), String> {
    use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
    let host = cpal::default_host();
    // a saída escolhida (se ainda existir); senão, a padrão do sistema
    let escolhida = SAIDA_NOME.lock().unwrap().clone();
    let dev = escolhida.and_then(|n| host.output_devices().ok().and_then(|mut ds| ds.find(|d| d.name().map(|x| x == n).unwrap_or(false))))
        .or_else(|| host.default_output_device()).ok_or("sem saída de som")?;
    let cfg = dev.default_output_config().map_err(|e| e.to_string())?;
    let mut conf: cpal::StreamConfig = cfg.clone().into();
    // reabrindo: o motor continua na taxa da primeira vez; se a placa (outra saída) tiver outra taxa, o som é
    // reamostrado aqui (linear: a diferença é pequena, 44,1 ↔ 48 kHz)
    let sr_dev = conf.sample_rate.0;
    let sr = sr_pedida.unwrap_or(sr_dev);
    let passo = sr as f64 / sr_dev as f64;
    let canais = cfg.channels() as usize;
    conf.buffer_size = cpal::BufferSize::Default;
    let err = move |e| { crate::registra(&format!("som: {}", e)); falhou.store(true, Ordering::SeqCst); };
    macro_rules! saida {
        ($t:ty, $conv:expr) => {
            {
            let mut rs: (f64, (f32, f32), (f32, f32)) = (1.0, (0.0, 0.0), (0.0, 0.0));   // reamostragem: fração, quadro anterior, próximo
            dev.build_output_stream(&conf, move |out: &mut [$t], info: &cpal::OutputCallbackInfo| {
                let hora = info.timestamp();
                rel_marca(tocados.load(Ordering::Relaxed), hora.playback.duration_since(&hora.callback));
                if limpar.load(Ordering::Relaxed) {
                    if let Ok(mut q) = fila.try_lock() { q.clear(); }
                    limpar.store(false, Ordering::Relaxed);
                }
                let quadros = out.len() / canais;
                if pausa.load(Ordering::Relaxed) { for s in out.iter_mut() { *s = $conv(0.0); } return; }
                let mut q = match fila.try_lock() { Ok(q) => q, Err(_) => { for s in out.iter_mut() { *s = $conv(0.0); } return; } };
                let mut tirou = 0u64;
                if passo == 1.0 {
                    for k in 0..quadros {
                        let (a, b) = if q.len() >= 2 { tirou += 1; (q.pop_front().unwrap(), q.pop_front().unwrap()) } else { (0.0, 0.0) };
                        for c in 0..canais { out[k * canais + c] = $conv(if c % 2 == 0 { a } else { b }); }
                    }
                } else {
                    for k in 0..quadros {
                        while rs.0 >= 1.0 {
                            rs.1 = rs.2;
                            rs.2 = if q.len() >= 2 { tirou += 1; (q.pop_front().unwrap(), q.pop_front().unwrap()) } else { (0.0, 0.0) };
                            rs.0 -= 1.0;
                        }
                        let f = rs.0 as f32;
                        let (a, b) = (rs.1 .0 + (rs.2 .0 - rs.1 .0) * f, rs.1 .1 + (rs.2 .1 - rs.1 .1) * f);
                        for c in 0..canais { out[k * canais + c] = $conv(if c % 2 == 0 { a } else { b }); }
                        rs.0 += passo;
                    }
                }
                tocados.fetch_add(tirou, Ordering::Relaxed);
            }, err, None)
            }
        };
    }
    let st = match cfg.sample_format() {
        cpal::SampleFormat::F32 => saida!(f32, |x: f32| x),
        cpal::SampleFormat::I16 => saida!(i16, |x: f32| (x.clamp(-1.0, 1.0) * 32767.0) as i16),
        cpal::SampleFormat::U16 => saida!(u16, |x: f32| ((x.clamp(-1.0, 1.0) * 32767.0) + 32768.0) as u16),
        f => return Err(format!("formato de som {:?} não suportado", f)),
    }.map_err(|e| e.to_string())?;
    st.play().map_err(|e| e.to_string())?;
    if sr_dev != sr { crate::registra(&format!("som: saída a {} Hz, reamostrando de {} Hz", sr_dev, sr)); }
    Ok((st, sr))
}

/// render sem placa de som (teste e conversão): devolve o som final em blocos, até o fim da faixa
pub fn renderizar_offline(e: &mut Estado, max_s: f64) -> (Vec<f32>, Vec<f32>) {
    let (mut ls, mut rs) = (vec![], vec![]);
    let mut q = 0u64;
    let max_q = (max_s * e.sr as f64) as u64;
    loop {
        let mut l = vec![0f32; BLOCO]; let mut r = vec![0f32; BLOCO];
        if !e.renderizar_bloco(&mut l, &mut r, q) { break; }
        ls.extend_from_slice(&l); rs.extend_from_slice(&r);
        q += BLOCO as u64;
        let fim = e.faixa.as_ref().and_then(|f| f.fim_quadro).map(|x| q >= x).unwrap_or(false);
        if fim || q >= max_q { break; }
    }
    (ls, rs)
}

/// forma de onda da faixa: renderiza sem placa de som até `max_s` (ou o fim) e devolve o pico de cada uma das
/// `n` partes, de 0 a 1 (normalizado pelo maior pico). Usado pelo processo à parte do programa (--rg-onda).
pub fn picos(e: &mut Estado, max_s: f64, n: usize) -> Vec<f32> {
    let n = n.max(1);
    let total = (max_s * e.sr as f64).max(1.0) as u64;
    let mut pk = vec![0f32; n];
    let mut q = 0u64;
    let t0 = std::time::Instant::now();
    loop {
        let mut l = vec![0f32; BLOCO]; let mut r = vec![0f32; BLOCO];
        if !e.renderizar_bloco(&mut l, &mut r, q) { break; }
        for i in 0..BLOCO {
            let k = (((q + i as u64) as f64 / total as f64) * n as f64) as usize;
            if k >= n { break; }
            let v = l[i].abs().max(r[i].abs());
            if v > pk[k] { pk[k] = v; }
        }
        q += BLOCO as u64;
        let fim = e.faixa.as_ref().and_then(|f| f.fim_quadro).map(|x| q >= x).unwrap_or(false);
        if fim || q >= total || t0.elapsed().as_secs() > 35 { break; }
    }
    let mx = pk.iter().cloned().fold(0f32, f32::max);
    if mx > 1e-6 { for v in pk.iter_mut() { *v /= mx; } }
    pk
}
