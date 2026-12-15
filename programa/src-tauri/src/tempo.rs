// Chiptune Player (programa) — velocidade e tom do motor nativo: o mesmo RGTempo do rg-worklet.js do site.
//   1) WSOLA: estica ou encolhe o tempo sem mudar o tom (pedaços de 2048 amostras sobrepostos pela metade, cada
//      um escolhido numa janela de ±512 amostras onde ele "encaixa" melhor no anterior);
//   2) reamostragem (Hermite de 4 pontos): muda o tom e o tempo juntos, como rotação de disco.
// Com tom p e velocidade s: o WSOLA estica por s/p e a reamostragem anda p por amostra → tempo s, tom p.

const N: usize = 2048;
const H: usize = 1024;
const T: i64 = 512;
const CAP: usize = 1 << 15;

pub struct Tempo {
    pub speed: f64,
    pub semis: f64,
    p: f64,
    a: f64,
    pub ativo: bool,
    w: Vec<f32>,
    il: Vec<f32>, ir: Vec<f32>, i_n: usize,
    ana: f64, prev: i64, tem: bool,
    ol: Vec<f32>, or: Vec<f32>,
    al: Vec<f32>, ar: Vec<f32>, a_len: usize, fr: f64,
}

#[inline]
fn herm(xm1: f32, x0: f32, x1: f32, x2: f32, t: f32) -> f32 {
    let c = (x1 - xm1) * 0.5; let v = x0 - x1; let w = c + v; let a = w + v + (x2 - x0) * 0.5; let b = w + a;
    ((a * t - b) * t + c) * t + x0
}

impl Tempo {
    pub fn novo() -> Tempo {
        let w = (0..N).map(|n| (0.5 - 0.5 * (2.0 * std::f64::consts::PI * n as f64 / N as f64).cos()) as f32).collect();
        let mut t = Tempo { speed: 1.0, semis: 0.0, p: 1.0, a: 1.0, ativo: false, w,
            il: vec![0.0; CAP], ir: vec![0.0; CAP], i_n: 0, ana: 0.0, prev: 0, tem: false,
            ol: vec![0.0; N], or: vec![0.0; N], al: vec![0.0; CAP], ar: vec![0.0; CAP], a_len: 1, fr: 1.0 };
        t.limpa();
        t
    }
    /// velocidade (0,25 a 4) e tom em semitons (-24 a +24)
    pub fn set(&mut self, speed: f64, semis: f64) {
        self.speed = if speed.is_finite() && speed > 0.0 { speed.clamp(0.25, 4.0) } else { 1.0 };
        self.semis = if semis.is_finite() { semis.clamp(-24.0, 24.0) } else { 0.0 };
        self.p = 2f64.powf(self.semis / 12.0);
        self.a = self.speed / self.p;
        self.ativo = (self.speed - 1.0).abs() > 1e-4 || self.semis.abs() > 1e-4;
        self.limpa();
    }
    pub fn limpa(&mut self) {
        self.i_n = 0; self.ana = 0.0; self.prev = 0; self.tem = false;
        self.ol.iter_mut().for_each(|x| *x = 0.0); self.or.iter_mut().for_each(|x| *x = 0.0);
        self.a_len = 1; self.fr = 1.0; self.al[0] = 0.0; self.ar[0] = 0.0;
    }
    fn sem_wsola(&self) -> bool { (self.a - 1.0).abs() < 1e-9 }
    /// quanta entrada ainda cabe
    pub fn espaco(&self) -> usize { CAP - self.i_n }
    /// põe entrada; devolve quantas amostras couberam
    pub fn entra(&mut self, l: &[f32], r: &[f32]) -> usize {
        let k = l.len().min(CAP - self.i_n);
        self.il[self.i_n..self.i_n + k].copy_from_slice(&l[..k]);
        self.ir[self.i_n..self.i_n + k].copy_from_slice(&r[..k]);
        self.i_n += k;
        k
    }
    fn pedaco(&mut self) -> bool {
        let ideal = self.ana.round() as i64;
        if ideal + T + N as i64 > self.i_n as i64 { return false; }
        if self.a_len + H > CAP { return false; }
        let mut pos = ideal;
        if self.tem {
            let nat = (self.prev + H as i64) as usize;
            let (mut best, mut bd) = (f64::MIN, 0i64);
            let mut d = (-T).max(-ideal);
            while d <= T {
                let c0 = (ideal + d) as usize;
                let (mut xy, mut yy) = (0f64, 1e-9f64);
                let mut k = 0;
                while k < H {
                    let x = (self.il[nat + k] + self.ir[nat + k]) as f64;
                    let y = (self.il[c0 + k] + self.ir[c0 + k]) as f64;
                    xy += x * y; yy += y * y; k += 4;
                }
                let s = xy / yy.sqrt();
                if s > best { best = s; bd = d; }
                d += 2;
            }
            pos = ideal + bd;
        }
        let pu = pos as usize;
        for n in 0..N { self.ol[n] += self.w[n] * self.il[pu + n]; self.or[n] += self.w[n] * self.ir[pu + n]; }
        let al0 = self.a_len;
        self.al[al0..al0 + H].copy_from_slice(&self.ol[..H]);
        self.ar[al0..al0 + H].copy_from_slice(&self.or[..H]);
        self.a_len += H;
        self.ol.copy_within(H.., 0); self.or.copy_within(H.., 0);
        for x in &mut self.ol[N - H..] { *x = 0.0; } for x in &mut self.or[N - H..] { *x = 0.0; }
        self.prev = pos; self.tem = true; self.ana += H as f64 * self.a;
        // descarta a entrada que não será mais usada
        let corte = ((self.ana.floor() as i64 - T).min(self.prev + H as i64) - 8).max(0) as usize;
        if corte > 4096 {
            self.il.copy_within(corte..self.i_n, 0); self.ir.copy_within(corte..self.i_n, 0);
            self.i_n -= corte; self.ana -= corte as f64; self.prev -= corte as i64;
        }
        true
    }
    /// tira até l.len() amostras de saída; devolve quantas saíram (menos = falta entrada)
    pub fn sai(&mut self, l: &mut [f32], r: &mut [f32]) -> usize {
        let n = l.len();
        let mut i = 0;
        while i < n {
            let base = self.fr.floor() as usize;
            if base + 2 >= self.a_len {
                if self.sem_wsola() {
                    if self.i_n == 0 { break; }
                    let k = self.i_n.min(CAP - self.a_len);
                    if k == 0 { break; }
                    let a0 = self.a_len;
                    self.al[a0..a0 + k].copy_from_slice(&self.il[..k]);
                    self.ar[a0..a0 + k].copy_from_slice(&self.ir[..k]);
                    self.a_len += k;
                    self.il.copy_within(k..self.i_n, 0); self.ir.copy_within(k..self.i_n, 0); self.i_n -= k;
                    continue;
                }
                if !self.pedaco() { break; }
                continue;
            }
            let t = (self.fr - base as f64) as f32;
            let xm = if base == 0 { 0 } else { base - 1 };
            l[i] = herm(self.al[xm], self.al[base], self.al[base + 1], self.al[base + 2], t);
            r[i] = herm(self.ar[xm], self.ar[base], self.ar[base + 1], self.ar[base + 2], t);
            i += 1;
            self.fr += self.p;
            let usado = self.fr.floor() as usize;
            if usado > 4097 {
                let u = usado - 1;
                self.al.copy_within(u..self.a_len, 0); self.ar.copy_within(u..self.a_len, 0);
                self.a_len -= u; self.fr -= u as f64;
            }
        }
        i
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    fn roda(speed: f64, semis: f64) -> (f64, f64) {
        let sr = 48000.0; let n = 48000 * 4;
        let x: Vec<f32> = (0..n).map(|i| (0.5 * (2.0 * std::f64::consts::PI * 440.0 * i as f64 / sr).sin()) as f32).collect();
        let mut t = Tempo::novo(); t.set(speed, semis);
        let (mut ip, mut out) = (0usize, vec![]);
        let (mut l, mut r) = (vec![0f32; 512], vec![0f32; 512]);
        loop {
            let k = t.sai(&mut l, &mut r);
            out.extend_from_slice(&l[..k]);
            if k < 512 {
                if ip >= n { break; }
                let q = (n - ip).min(4096).min(t.espaco());
                t.entra(&x[ip..ip + q], &x[ip..ip + q]); ip += q;
            }
        }
        let (a, b) = (out.len() / 5, out.len() * 4 / 5);
        let z = (a + 1..b).filter(|&k| out[k - 1] < 0.0 && out[k] >= 0.0).count();
        (out.len() as f64 / sr, z as f64 / ((b - a) as f64 / sr))
    }
    #[test]
    fn velocidade_e_tom() {
        for &(s, p) in &[(1.5, 0.0), (0.75, 0.0), (1.0, 12.0), (1.25, 3.0)] {
            let (d, hz) = roda(s, p);
            let (de, he) = (4.0 / s, 440.0 * 2f64.powf(p / 12.0));
            assert!((d - de).abs() < 0.1, "duração {} esperado {}", d, de);
            assert!((hz - he).abs() / he < 0.01, "freq {} esperado {}", hz, he);
        }
    }
}
