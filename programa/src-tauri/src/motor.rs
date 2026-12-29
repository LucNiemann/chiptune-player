// Chiptune Player (programa) — o motor de som nativo: as mesmas ligações do rg-motor do player web
// (VGM/VGZ/GYM/S98/DRO, SPC/NSF/NSFE/GBS/AY/HES, MOD/S3M/XM/IT, SID/MUS, MDX, V2M e MIDI), agora em C/C++
// compilado para o computador e o celular. É a versão em Rust do makeChipEngine do rg-player.js.
// As bibliotecas de C guardam o estado em variáveis globais: só existe um Motor por vez (o Player cuida disso).
#![allow(non_camel_case_types)]
use std::ffi::{c_char, c_double, c_int, c_long, c_uint, c_void, CStr, CString};
use std::path::PathBuf;

extern "C" {
    fn rgm_vgm_open(d: *const u8, len: c_uint, rate: c_uint) -> c_int;
    fn rgm_vgm_render(l: *mut f32, r: *mut f32, n: c_uint) -> c_uint;
    fn rgm_vgm_ended() -> c_int;
    fn rgm_vgm_pos_ms() -> c_double;
    fn rgm_vgm_seek_ms(ms: c_double);
    fn rgm_vgm_set_speed(s: c_double);
    fn rgm_vgm_voice_count() -> c_int;
    fn rgm_vgm_voice_name(i: c_int) -> *const c_char;
    fn rgm_vgm_voice_chip(i: c_int) -> *const c_char;
    fn rgm_vgm_mute(i: c_int, on: c_int);
    fn rgm_vgm_gain(i: c_int, g: f32);
    fn rgm_vgm_tag(k: *const c_char) -> *const c_char;
    fn rgm_vgm_close();

    fn rgm_gme_open(d: *const c_void, len: c_long, rate: c_int) -> c_int;
    fn rgm_gme_close();
    fn rgm_gme_track_count() -> c_int;
    fn rgm_gme_start(t: c_int) -> c_int;
    fn rgm_gme_len(i: c_int) -> c_int;
    fn rgm_gme_text(t: c_int, i: c_int) -> *const c_char;
    fn rgm_gme_render(l: *mut f32, r: *mut f32, n: c_int) -> c_int;
    fn rgm_gme_set_fade(start: c_int, len: c_int);
    fn rgm_gme_ended() -> c_int;
    fn rgm_gme_pos_ms() -> c_int;
    fn rgm_gme_seek_ms(ms: c_int) -> c_int;
    fn rgm_gme_set_tempo(t: c_double);
    fn rgm_gme_voice_count() -> c_int;
    fn rgm_gme_voice_name(i: c_int) -> *const c_char;
    fn rgm_gme_set_mute_mask(m: c_int);
    fn rgm_gme_gain(i: c_int, g: f32);
    fn rgm_gme_type() -> *const c_char;

    fn rgm_xmp_open(d: *mut c_void, len: c_long, rate: c_int) -> c_int;
    fn rgm_xmp_close();
    fn rgm_xmp_set_loops(n: c_int);
    fn rgm_xmp_render(l: *mut f32, r: *mut f32, n: c_int) -> c_int;
    fn rgm_xmp_ended() -> c_int;
    fn rgm_xmp_pos_ms() -> c_int;
    fn rgm_xmp_length_ms() -> c_int;
    fn rgm_xmp_seek_ms(ms: c_int);
    fn rgm_xmp_set_tempo(t: c_double);
    fn rgm_xmp_channels() -> c_int;
    fn rgm_xmp_mute(ch: c_int, on: c_int);
    fn rgm_xmp_gain(ch: c_int, g: f32);
    fn rgm_xmp_title() -> *const c_char;

    fn rgm_sid_open(d: *const u8, len: c_uint, rate: c_uint, song: c_uint) -> c_int;
    fn rgm_sid_close();
    fn rgm_sid_error() -> *const c_char;
    fn rgm_sid_render(l: *mut f32, r: *mut f32, n: c_uint) -> c_int;
    fn rgm_sid_pos_ms() -> c_double;
    fn rgm_sid_songs() -> c_int;
    fn rgm_sid_current() -> c_int;
    fn rgm_sid_select(song: c_uint) -> c_int;
    fn rgm_sid_chips() -> c_int;
    fn rgm_sid_set_mute_mask(m: c_uint);
    fn rgm_sid_gain(i: c_int, g: f32);
    fn rgm_sid_set_speed(s: c_double);
    fn rgm_sid_info(i: c_uint) -> *const c_char;
    fn rgm_sid_skip_to_ms(ms: c_double);
    fn rgm_sid_fim_ms(max_ms: c_double) -> c_double;

    fn rgm_mdx_open(path: *mut c_char, pcmdir: *mut c_char, rate: c_int) -> c_int;
    fn rgm_mdx_close();
    fn rgm_mdx_render(l: *mut f32, r: *mut f32, n: c_int) -> c_int;
    fn rgm_mdx_ended() -> c_int;
    fn rgm_mdx_pos_ms() -> c_double;
    fn rgm_mdx_length_ms() -> c_double;
    fn rgm_mdx_tracks() -> c_int;
    fn rgm_mdx_set_mute_mask(m: c_int);
    fn rgm_mdx_gain(i: c_int, g: f32);
    fn rgm_mdx_title() -> *const c_char;
    fn rgm_mdx_skip_to_ms(ms: c_double, path: *mut c_char, pcmdir: *mut c_char);

    fn rgm_v2m_open(d: *const u8, len: c_int, rate: c_int) -> c_int;
    fn rgm_v2m_close();
    fn rgm_v2m_render(l: *mut f32, r: *mut f32, n: u32) -> c_int;
    fn rgm_v2m_set_mute_mask(m: c_uint);
    fn rgm_v2m_gain(i: c_int, g: f32);
    fn rgm_v2m_used() -> c_uint;
    fn rgm_v2m_pos_ms() -> c_double;
    fn rgm_v2m_length_ms() -> c_double;
    fn rgm_v2m_seek_ms(ms: c_double);

    fn rgm_midi_init(rate: c_int) -> c_int;
    fn rgm_midi_soundfont(path: *const c_char) -> c_int;
    fn rgm_midi_has_soundfont() -> c_int;
    fn rgm_midi_open(d: *const u8, len: c_int) -> c_int;
    fn rgm_midi_render(l: *mut f32, r: *mut f32, n: c_int) -> c_int;
    fn rgm_midi_ended() -> c_int;
    fn rgm_midi_pos_ms() -> c_double;
    fn rgm_midi_length_ms() -> c_double;
    fn rgm_midi_set_speed(s: c_double);
    fn rgm_midi_used_channels() -> c_uint;
    fn rgm_midi_set_mute_mask(m: c_uint);
    fn rgm_midi_gain(c: c_int, g: f32);
    fn rgm_midi_seek_ms(ms: c_double);

    fn ssf_begin();
    fn ssf_add_psf(f: *const u8, len: c_int) -> c_int;
    fn ssf_start(rate: c_int) -> c_int;
    fn ssf_render(buf: *mut i16, frames: c_int) -> c_int;
    fn ssf_mute(mask: u32);
    fn ssf_ganho(i: c_int, g: f32);
    fn dsf_begin();
    fn dsf_add_psf(f: *const u8, len: c_int) -> c_int;
    fn dsf_start(rate: c_int) -> c_int;
    fn dsf_render(buf: *mut i16, frames: c_int) -> c_int;
    fn dsf_mute(lo: u32, hi: u32);
    fn dsf_ganho(i: c_int, g: f32);
    fn snsf_begin();
    fn snsf_add_psf(f: *const u8, len: c_int) -> c_int;
    fn snsf_start(rate: c_int) -> c_int;
    fn snsf_render(buf: *mut i16, frames: c_int) -> c_int;
    fn snsf_mute(mask: u32);
    fn snsf_ganho(i: c_int, g: f32);
    fn psx_rg_ganho(i: c_int, g: f32);
    fn psx_rg_begin() -> c_int;
    fn psx_rg_add_psf(f: *const u8, len: c_int) -> c_int;
    fn psx_rg_start(rate: c_int) -> c_int;
    fn psx_rg_render(buf: *mut i16, frames: c_int) -> c_int;
    fn psx_rg_mute(caladas: c_uint);
    fn psx_rg_mute2(c0: c_uint, c1: c_uint);
    fn psx_rg_versao() -> c_int;
    fn gsf_begin();
    fn gsf_add_psf(f: *const u8, len: c_int) -> c_int;
    fn gsf_start(rate: c_int) -> c_int;
    fn gsf_render(buf: *mut i16, frames: c_int) -> c_int;
    fn gsf_mute(m: c_int);
    fn gsf_ganho(i: c_int, g: f32);
    fn usf_rg_mute(m: u32);
    fn usf_rg_ganho(i: c_int, g: f32);
    fn usf_rg_usadas() -> u32;
    fn usf_rg_begin();
    fn usf_rg_add_psf(f: *const u8, len: c_int) -> c_int;
    fn usf_rg_start(rate: c_int) -> c_int;
    fn usf_rg_render(buf: *mut i16, frames: c_int) -> c_int;
    fn ds_begin();
    fn ds_add_psf(f: *const u8, len: c_int) -> c_int;
    fn ds_start(rate: c_int) -> c_int;
    fn ds_render(buf: *mut i16, frames: c_int) -> c_int;
    fn ds_mute(m: u32);
    fn ds_ganho(i: c_int, g: f32);
    fn qsf_mute(m: u32);
    fn qsf_ganho(i: c_int, g: f32);
    fn qsf_begin();
    fn qsf_add_psf(f: *const u8, len: c_int) -> c_int;
    fn qsf_start(rate: c_int) -> c_int;
    fn qsf_render(buf: *mut i16, frames: c_int) -> c_int;
    fn ncsf_begin();
    fn ncsf_add_psf(f: *const u8, len: c_int) -> c_int;
    fn ncsf_start(rate: c_int) -> c_int;
    fn ncsf_render(buf: *mut i16, frames: c_int) -> c_int;
    fn ncsf_mute(m: u32);
    fn ncsf_ganho(i: c_int, g: f32);
    fn rgx_gain(i: c_int, g: f32);
    fn rgx_kind(ext: *const c_char) -> c_int;
    fn rgx_open(nome: *const c_char, d: *const u8, n: c_int, rate: c_int) -> c_int;
    fn rgx_close();
    fn rgx_tracks() -> c_int;
    fn rgx_set_track(t: c_int) -> c_int;
    fn rgx_render(st: *mut i16, n: c_int);
    fn rgx_ended() -> c_int;
    fn rgx_info(t: c_int) -> *const c_double;
    fn rgx_voices() -> c_int;
    fn rgx_voice_name(i: c_int) -> *const c_char;
    fn rgx_mute(m: u32);
    fn rgx_str(w: c_int) -> *const c_char;
    fn rgx_seek(ms: c_double);

    fn ASAP_New() -> *mut c_void;
    fn ASAP_Delete(a: *mut c_void);
    fn ASAP_SetSampleRate(a: *mut c_void, sr: c_int);
    fn ASAP_Load(a: *mut c_void, nome: *const c_char, d: *const u8, len: c_int) -> bool;
    fn ASAP_GetInfo(a: *const c_void) -> *const c_void;
    fn ASAP_MutePokeyChannels(a: *mut c_void, mask: c_int);
    fn ASAP_RgGanho(i: c_int, g: f32);
    fn ASAP_PlaySong(a: *mut c_void, song: c_int, dur: c_int) -> bool;
    fn ASAP_GetPosition(a: *const c_void) -> c_int;
    fn ASAP_Seek(a: *mut c_void, pos: c_int) -> bool;
    fn ASAP_Generate(a: *mut c_void, buf: *mut u8, len: c_int, fmt: c_int) -> c_int;
    fn ASAPInfo_GetTitle(i: *const c_void) -> *const c_char;
    fn ASAPInfo_GetChannels(i: *const c_void) -> c_int;
    fn ASAPInfo_GetSongs(i: *const c_void) -> c_int;
    fn ASAPInfo_GetDefaultSong(i: *const c_void) -> c_int;
    fn ASAPInfo_GetDuration(i: *const c_void, song: c_int) -> c_int;
    fn ASAPInfo_GetLoop(i: *const c_void, song: c_int) -> bool;
}
const ASAP_S16LE: c_int = 1;

fn texto(p: *const c_char) -> String {
    if p.is_null() { return String::new(); }
    unsafe { CStr::from_ptr(p) }.to_string_lossy().trim().to_string()
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Cls { Vgm, Gme, Xmp, Sid, Mdx, V2m, Midi, Ssf, Dsf, Snsf, Psf, Sap, Gsf, Fur, Ds, Qsf, Ncsf, Rgx, Usf }

impl Cls {
    pub fn nome(&self) -> &'static str {
        match self { Cls::Vgm => "vgm", Cls::Gme => "gme", Cls::Xmp => "xmp", Cls::Sid => "sid", Cls::Mdx => "mdx", Cls::V2m => "v2m", Cls::Midi => "midi",
                     Cls::Ssf => "ssf", Cls::Dsf => "dsf", Cls::Snsf => "snsf", Cls::Psf => "psf", Cls::Sap => "sap", Cls::Gsf => "gsf", Cls::Fur => "fur", Cls::Ds => "2sf", Cls::Qsf => "qsf", Cls::Ncsf => "ncsf", Cls::Rgx => "rgx", Cls::Usf => "usf" }
    }
    /// a mesma escolha do chipClassFor do rg-player.js (None = formato que o motor nativo não toca)
    pub fn da_extensao(ext: &str) -> Option<Cls> {
        let e = ext.to_ascii_lowercase();
        Some(match e.as_str() {
            "mdx" => Cls::Mdx,
            "v2m" => Cls::V2m,
            "sid" | "mus" => Cls::Sid,
            "vgm" | "vgz" | "gym" | "s98" | "dro" => Cls::Vgm,
            "spc" | "nsf" | "nsfe" | "gbs" | "ay" | "hes" => Cls::Gme,
            "mod" | "s3m" | "xm" | "it" | "mptm" => Cls::Xmp,
            "mid" | "midi" | "rmi" | "smf" => Cls::Midi,
            "ssf" | "minissf" => Cls::Ssf,
            "dsf" | "minidsf" => Cls::Dsf,   // Dreamcast (o .dsf de áudio DSD não chega aqui: o player só manda quando o arquivo começa com PSF)
            "snsf" | "minisnsf" => Cls::Snsf,
            "psf" | "minipsf" | "psf1" | "minipsf1" | "psf2" | "minipsf2" => Cls::Psf,   // PSF2 (PS2): o mesmo Highly Experimental
            "sap" => Cls::Sap,
            "gsf" | "minigsf" => Cls::Gsf,
            "usf" | "miniusf" => Cls::Usf,   // Nintendo 64 (lazyusf2)
            "2sf" | "mini2sf" => Cls::Ds,
            "qsf" | "miniqsf" => Cls::Qsf,
            "ncsf" | "minincsf" => Cls::Ncsf,
            // módulos de tracker que o Furnace abre (o mesmo EXT_FUR do rg-player.js)
            "fur" | "dmf" | "ftm" | "0cc" | "dnm" | "eft" | "tfm" | "tfe" | "vge" | "btm" | "fc" | "fc13" | "fc14" | "smod" => Cls::Fur,
            // módulos que o libxmp também abre (o site toca pelo libopenmpt)
            "med" | "mmd0" | "mmd1" | "mmd2" | "mmd3" | "mtm" | "669" | "okt" | "okta" | "stm" | "ult" | "far" | "dbm" | "digi" | "psm" | "amf" | "dsm" | "gdm"
              | "mdl" | "ptm" | "umx" | "mt2" | "ice" | "st26" | "wow" | "j2b" | "stx" | "emod" | "rtm" | "abk" | "fnk" | "liq" | "mgt" | "coco" => Cls::Xmp,
            // o que só o libopenmpt abre: na mesma ligação, o libopenmpt entra quando o libxmp recusa
            "mo3" | "ams" | "c67" | "m15" | "mms" | "nst" | "plm" | "sfx" | "stp" => Cls::Xmp,
            // raros: libopenmpt 0.8.11 e os MOD compactados que o libxmp desmonta (tools/formatos/listas.py)
            "xmf" | "667" | "dsym" | "fmt" | "gtk" | "gt2" | "symmod" | "fst" | "itp" | "pt36" | "sfx2" | "stk" | "oxm" | "mdz" | "mdr" | "s3z" | "xmz" | "itz" | "mptmz" | "uax" | "cba" | "etx" | "gmc" | "puma" | "tcb" | "unic" | "p40" | "p41" | "p50" | "p61" | "pm10" | "pm18" | "arch" | "musx" | "ac1d" | "di" | "eu" | "fcm" | "fuzz" | "fuz" | "gv" | "hrt" | "kris" | "krs" | "ksm" | "np1" | "np2" | "np3" | "nru" | "ntp" | "p10" | "p18a" | "p20" | "p40a" | "p40b" | "p41a" | "p4x" | "p50a" | "p5x" | "p60" | "p60a" | "p61a" | "p6x" | "pha" | "pm10c" | "pm18a" | "pm20" | "pm40" | "pmz" | "polk" | "pp10" | "pp20" | "pp21" | "pp30" | "ppk" | "pr1" | "pr2" | "pru1" | "pru2" | "prun" | "prun1" | "prun2" | "pwr" | "pyg" | "pygmy" | "skyt" | "snt" | "star" | "stpk" | "stim" | "tdd" | "titanics" | "tp1" | "tp2" | "tp3" | "unic2" | "wn" | "xann" | "zen" | "crb" => Cls::Xmp,
            // os formatos do rgx (AdLib, AY/YM, SNDH, PMD, HVL/AHX, PxTone, Organya, klystrack)
            _ => { let c = CString::new(e.as_str()).unwrap_or_default(); if unsafe { rgx_kind(c.as_ptr()) } > 0 { Cls::Rgx } else { return None } }
        })
    }
    /// nível de saída de cada formato (igual ao player web, para os ganhos medidos continuarem valendo)
    /// formatos da família PSF: vêm em vários arquivos (_lib primeiro, a faixa, _lib2...), a duração vem das etiquetas
    pub fn psf(&self) -> bool { matches!(self, Cls::Ssf | Cls::Dsf | Cls::Snsf | Cls::Psf | Cls::Gsf | Cls::Ds | Cls::Qsf | Cls::Ncsf | Cls::Usf) }
    pub fn ganho(&self) -> f32 {
        match self { Cls::Gme | Cls::Xmp | Cls::Mdx => 0.5, Cls::Gsf => 0.76, _ => 1.0 }
    }
}

#[derive(Clone, Copy, Default, Debug)]
pub struct VgmCab { pub tem_loop: bool, pub total_ms: f64, pub intro_ms: f64, pub loop_ms: f64 }

fn le_vgm_cab(raw: &[u8]) -> Option<VgmCab> {
    if raw.len() < 0x24 || &raw[0..4] != b"Vgm " { return None; }
    let u = |o: usize| u32::from_le_bytes([raw[o], raw[o + 1], raw[o + 2], raw[o + 3]]) as f64;
    let (tot, lo, ls) = (u(0x18), u(0x1C), u(0x20));
    let tem = lo > 0.0 && ls > 0.0;
    Some(VgmCab { tem_loop: tem, total_ms: tot / 44.1, intro_ms: ((tot - ls) / 44.1).max(0.0), loop_ms: ls / 44.1 })
}

/// .vgz: o cabeçalho (para a duração e o loop) fica dentro do gzip
fn gunzip_cab(d: &[u8]) -> Vec<u8> {
    if d.len() > 2 && d[0] == 0x1f && d[1] == 0x8b {
        // só os primeiros 256 bytes interessam: o próprio libvgm abre o arquivo inteiro
        if let Some(v) = crate::gz::inflar_inicio(d, 256) { return v; }
    }
    d.to_vec()
}

#[derive(serde::Serialize, Clone, Debug)]
pub struct Voz { pub idx: usize, pub name: String }
#[derive(serde::Serialize, Clone, Debug)]
pub struct Grupo { pub name: String, pub voices: Vec<Voz> }

pub struct Motor {
    pub cls: Cls,
    pub sr: u32,
    dados: Vec<u8>,
    gme_mem: Vec<u8>,          // o Game Music Emu lê da memória: tem que ficar viva até fechar
    pub vgm: Option<VgmCab>,
    n_vozes: usize,
    mudo: Vec<bool>,
    ganho: Vec<f32>,           // volume de cada voz (1 = normal)
    pub faixa: i32,
    sid_song: i32,
    sid_fim: f64,              // MUS: onde a música acaba (0 = não se sabe: 2:30)
    mdx_caminhos: Option<(CString, CString)>,
    pub proprio: bool,         // a duração é do player (loops medidos): o motor toca sem parar sozinho
    pub fim: bool,
    dc: [f32; 4],
    dc_k: f32,
    bl: Vec<f32>,
    br: Vec<f32>,
    blocos: Vec<Vec<u8>>,      // PSF: os arquivos na ordem de carga
    quadros: u64,              // PSF: quadros já tocados (a posição)
    i16buf: Vec<i16>,
    asap: *mut c_void,         // SAP: o tocador ASAP
    asap_canais: i32,
    fur: Option<&'static crate::furnace::Fur>,
    fur_nomes: Vec<String>,
}
unsafe impl Send for Motor {}

pub static mut MIDI_SF: Option<PathBuf> = None;
static mut MIDI_PRONTO: bool = false;

impl Motor {
    /// abre os dados (bytes do arquivo); pdx = samples do MDX (nome, bytes), pasta = onde gravar o MDX
    pub fn abrir(cls: Cls, dados: Vec<u8>, nome: &str, sub: i32, voltas: u32, sr: u32, pdx: Option<(String, Vec<u8>)>, pasta: PathBuf) -> Result<Motor, String> {
        // .mus: o do Sidplayer do C64 (as 3 vozes terminam no HLT, 01 4F) vai ao SID; o do AdLib, ao AdPlug (rgx)
        let cls = if cls == Cls::Sid && nome.to_ascii_lowercase().ends_with(".mus") && !mus_c64(&dados) { Cls::Rgx } else { cls };
        let mut m = Motor {
            cls, sr, dados, gme_mem: vec![], vgm: None, n_vozes: 0, mudo: vec![], ganho: vec![], faixa: sub.max(0), sid_song: 0, sid_fim: 0.0,
            mdx_caminhos: None, proprio: false, fim: false, dc: [0.0; 4],
            dc_k: 1.0 - 2.0 * std::f32::consts::PI * 10.0 / sr as f32, bl: vec![], br: vec![],
            blocos: vec![], quadros: 0, i16buf: vec![], asap: std::ptr::null_mut(), asap_canais: 1,
            fur: None, fur_nomes: vec![],
        };
        if cls == Cls::Fur {
            let f = crate::furnace::furnace(sr)?;
            let nm = crate::furnace::cstr(nome.rsplit('/').next().unwrap_or("musica.fur"));
            unsafe {
                if (f.load)(m.dados.as_ptr(), m.dados.len() as c_int, nm.as_ptr()) == 0 { return Err(format!("Furnace: {}", crate::furnace::texto((f.error)()))); }
                if m.faixa > 0 && m.faixa < (f.subsongs)() { (f.subsong)(m.faixa); } else { m.faixa = 0; }
            }
            m.fur = Some(f);
            m.fur_preparar();
            return Ok(m);
        }
        if cls == Cls::Sap {
            unsafe {
                m.asap = ASAP_New();
                ASAP_SetSampleRate(m.asap, sr as c_int);
                let n = CString::new(if nome.is_empty() { "musica.sap".to_string() } else { nome.rsplit('/').next().unwrap_or("musica.sap").to_string() }).unwrap_or_default();
                if !ASAP_Load(m.asap, n.as_ptr(), m.dados.as_ptr(), m.dados.len() as c_int) { return Err("SAP não abriu".into()); }
                let inf = ASAP_GetInfo(m.asap);
                m.asap_canais = ASAPInfo_GetChannels(inf).max(1);
                if sub <= 0 { m.faixa = ASAPInfo_GetDefaultSong(inf); }
                ASAP_PlaySong(m.asap, m.faixa, -1);
            }
            m.contar_vozes();
            return Ok(m);
        }
        if cls == Cls::Rgx {
            let n = CString::new(nome.rsplit(['/', '\\']).next().unwrap_or("musica")).unwrap_or_default();
            unsafe {
                if rgx_open(n.as_ptr(), m.dados.as_ptr(), m.dados.len() as c_int, sr as c_int) != 0 { return Err(texto(rgx_str(4))); }
                if m.faixa > 0 && m.faixa < rgx_tracks() { rgx_set_track(m.faixa); } else { m.faixa = 0; }
            }
            m.contar_vozes();
            return Ok(m);
        }
        if cls.psf() {
            // os dados vêm como [u32 tamanho][arquivo] repetido, na ordem do psflib
            let d = std::mem::take(&mut m.dados);
            let mut i = 0usize;
            while i + 4 <= d.len() {
                let n = u32::from_le_bytes([d[i], d[i + 1], d[i + 2], d[i + 3]]) as usize; i += 4;
                if i + n > d.len() { break; }
                m.blocos.push(d[i..i + n].to_vec()); i += n;
            }
            if m.blocos.is_empty() { return Err("PSF sem dados".into()); }
            m.psf_iniciar()?;
            m.contar_vozes();
            return Ok(m);
        }
        unsafe {
            match cls {
                Cls::Vgm => {
                    let e = rgm_vgm_open(m.dados.as_ptr(), m.dados.len() as c_uint, sr);
                    if e != 0 { return Err(format!("VGM não abriu ({})", e)); }
                    m.vgm = le_vgm_cab(&gunzip_cab(&m.dados));
                }
                Cls::Gme => {
                    m.gme_mem = m.dados.clone();
                    let e = rgm_gme_open(m.gme_mem.as_ptr() as *const c_void, m.gme_mem.len() as c_long, sr as c_int);
                    if e != 0 { return Err(format!("Arquivo não abriu ({})", e)); }
                    rgm_gme_start(m.faixa);
                }
                Cls::Xmp => {
                    let e = rgm_xmp_open(m.dados.as_mut_ptr() as *mut c_void, m.dados.len() as c_long, sr as c_int);
                    if e != 0 { return Err(format!("Módulo não abriu ({})", e)); }
                    rgm_xmp_set_loops(voltas.max(1) as c_int);
                }
                Cls::Sid => {
                    m.sid_song = m.faixa;
                    let e = rgm_sid_open(m.dados.as_ptr(), m.dados.len() as c_uint, sr, (m.sid_song + 1) as c_uint);
                    if e != 0 { let t = texto(rgm_sid_error()); return Err(format!("SID: {}", if t.is_empty() { format!("não abriu ({})", e) } else { t })); }
                    // MUS (Sidplayer): a música acaba (o player para no HLT das 3 vozes); acha onde, varrendo só com o 6510
                    if nome.to_ascii_lowercase().ends_with(".mus") { m.sid_fim = rgm_sid_fim_ms(360000.0); }
                }
                Cls::V2m => {
                    let e = rgm_v2m_open(m.dados.as_ptr(), m.dados.len() as c_int, sr as c_int);
                    if e != 0 { return Err(format!("V2M não abriu ({})", e)); }
                }
                Cls::Mdx => {
                    let dir = pasta.join("mdx");
                    let _ = std::fs::remove_dir_all(&dir);
                    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
                    let n: String = nome.chars().map(|c| if c.is_ascii_alphanumeric() || c == '.' || c == '-' || c == '_' { c } else { '_' }).collect();
                    let n = if n.is_empty() { "musica.mdx".to_string() } else { n };
                    std::fs::write(dir.join(&n), &m.dados).map_err(|e| e.to_string())?;
                    if let Some((pn, pb)) = pdx { let pn = pn.rsplit('/').next().unwrap_or("").to_string(); if !pn.is_empty() { let _ = std::fs::write(dir.join(pn), pb); } }
                    let a = CString::new(dir.join(&n).to_string_lossy().to_string()).unwrap();
                    let b = CString::new(dir.to_string_lossy().to_string()).unwrap();
                    let e = rgm_mdx_open(a.as_ptr() as *mut c_char, b.as_ptr() as *mut c_char, sr as c_int);
                    if e != 0 { return Err(format!("MDX não abriu ({})", e)); }
                    m.mdx_caminhos = Some((a, b));
                }
                Cls::Midi => {
                    if !MIDI_PRONTO {
                        if rgm_midi_init(sr as c_int) != 0 { return Err("Sintetizador de MIDI não iniciou".into()); }
                        let sf = (*std::ptr::addr_of!(MIDI_SF)).clone().or_else(|| std::env::var("RG_RECURSOS").ok().map(|r| PathBuf::from(r).join("soundfonts/gmgsx-plus.sf2"))).ok_or("Banco de sons do MIDI não encontrado")?;
                        let c = CString::new(sf.to_string_lossy().to_string()).unwrap();
                        if rgm_midi_soundfont(c.as_ptr()) != 0 || rgm_midi_has_soundfont() == 0 { return Err("Banco de sons do MIDI não abriu".into()); }
                        MIDI_PRONTO = true;
                    }
                    if rgm_midi_open(m.dados.as_ptr(), m.dados.len() as c_int) != 0 { return Err("MIDI não abriu".into()); }
                }
                _ => {}   // PSF: aberto acima
            }
        }
        m.contar_vozes();
        m.set_indefinido(false);
        Ok(m)
    }

    fn fur_preparar(&mut self) {
        let f = self.fur.unwrap();
        self.quadros = 0;
        let n = unsafe { (f.channels)() }.max(0) as usize;
        self.fur_nomes = (0..n).map(|i| crate::furnace::texto(unsafe { (f.channel_name)(i as c_int) })).collect();
        self.n_vozes = n;
        if self.mudo.len() != n { self.mudo = vec![false; n]; self.ganho = vec![1.0; n]; }   // (outra subfaixa: continua como estava)
        self.aplicar_ganhos();
        if self.algum_mudo() { self.aplicar_mudos(); }
    }

    fn psf_iniciar(&mut self) -> Result<(), String> {
        unsafe {
            match self.cls {
                Cls::Ssf => ssf_begin(), Cls::Dsf => dsf_begin(), Cls::Snsf => snsf_begin(), Cls::Gsf => gsf_begin(), Cls::Usf => usf_rg_begin(), Cls::Ds => ds_begin(), Cls::Qsf => qsf_begin(), Cls::Ncsf => ncsf_begin(),
                Cls::Psf => { if psx_rg_begin() != 0 { return Err("PSF: a BIOS do PlayStation não abriu".into()); } }
                _ => {}
            }
            for (k, b) in self.blocos.iter().enumerate() {
                let r = match self.cls { Cls::Ssf => ssf_add_psf(b.as_ptr(), b.len() as c_int), Cls::Dsf => dsf_add_psf(b.as_ptr(), b.len() as c_int), Cls::Snsf => snsf_add_psf(b.as_ptr(), b.len() as c_int),
                    Cls::Gsf => gsf_add_psf(b.as_ptr(), b.len() as c_int),
                    Cls::Usf => usf_rg_add_psf(b.as_ptr(), b.len() as c_int),
                    Cls::Ds => ds_add_psf(b.as_ptr(), b.len() as c_int), Cls::Qsf => qsf_add_psf(b.as_ptr(), b.len() as c_int),
                    Cls::Ncsf => ncsf_add_psf(b.as_ptr(), b.len() as c_int), _ => psx_rg_add_psf(b.as_ptr(), b.len() as c_int) };
                if r != 0 { return Err(format!("{} inválido (arquivo {}, {})", self.cls.nome().to_uppercase(), k + 1, r)); }
            }
            let r = match self.cls { Cls::Ssf => ssf_start(self.sr as c_int), Cls::Dsf => dsf_start(self.sr as c_int), Cls::Snsf => snsf_start(self.sr as c_int), Cls::Gsf => gsf_start(self.sr as c_int), Cls::Usf => usf_rg_start(self.sr as c_int), Cls::Ds => ds_start(self.sr as c_int), Cls::Qsf => qsf_start(self.sr as c_int), Cls::Ncsf => ncsf_start(self.sr as c_int), _ => psx_rg_start(self.sr as c_int) };
            if r != 0 { return Err(format!("{}: não carregou", self.cls.nome().to_uppercase())); }
        }
        self.quadros = 0;
        if matches!(self.cls, Cls::Ssf | Cls::Dsf | Cls::Snsf | Cls::Psf | Cls::Gsf | Cls::Usf | Cls::Ds | Cls::Qsf | Cls::Ncsf) { self.aplicar_mudos(); }
        Ok(())
    }

    fn psf_render(&mut self, n: usize) -> usize {
        if self.i16buf.len() < n * 2 { self.i16buf.resize(n * 2, 0); }
        let p = self.i16buf.as_mut_ptr();
        let got = unsafe { match self.cls { Cls::Ssf => ssf_render(p, n as c_int), Cls::Dsf => dsf_render(p, n as c_int), Cls::Snsf => snsf_render(p, n as c_int), Cls::Gsf => gsf_render(p, n as c_int), Cls::Usf => usf_rg_render(p, n as c_int), Cls::Ds => ds_render(p, n as c_int), Cls::Qsf => qsf_render(p, n as c_int), Cls::Ncsf => ncsf_render(p, n as c_int), _ => psx_rg_render(p, n as c_int) } };
        self.quadros += n as u64;
        got.max(0) as usize
    }

    fn contar_vozes(&mut self) {
        self.n_vozes = unsafe {
            match self.cls {
                Cls::Vgm => rgm_vgm_voice_count() as usize,
                Cls::Gme => rgm_gme_voice_count() as usize,
                Cls::Xmp => rgm_xmp_channels() as usize,
                Cls::Sid => (rgm_sid_chips().max(1) * 3) as usize,
                Cls::Mdx => rgm_mdx_tracks() as usize,
                Cls::Midi => 16,
                Cls::Ssf => 32,
                Cls::Dsf => 64,   // os 64 canais do AICA
                Cls::Snsf => 8,   // as 8 vozes do S-DSP
                Cls::Psf => if psx_rg_versao() == 2 { 48 } else { 24 },
                Cls::Gsf => 6,
                Cls::Ds | Cls::Ncsf => 16,
                Cls::Usf => 32,   // as vozes que o programa de som do RSP mistura, na ordem em que aparecem
                Cls::Qsf => 19,   // 16 PCM e 3 ADPCM do QSound
                Cls::V2m => 16,
                Cls::Sap => (self.asap_canais * 4) as usize,
                Cls::Rgx => rgx_voices().max(0) as usize,
                _ => 0,
            }
        };
        self.mudo = vec![false; self.n_vozes]; self.ganho = vec![1.0; self.n_vozes];
        self.aplicar_mudos(); self.aplicar_ganhos();   // (as bibliotecas guardam os mudos e os volumes da música anterior)
    }

    /// Normalização de volume (análise prévia): toca sem som, o mais rápido possível, até `ms` (ou o fim) e mede o volume
    /// das partes altas com a mesma conta do player do site (loudness K-weighted, ITU-R BS.1770, janelas de 3 s,
    /// percentil 90) e o pico. Devolve (p90 em LUFS, pico em dBFS, segundos medidos).
    /// teto: tempo máximo de espera; passou dele (com pelo menos 2 s de música medidos), devolve o que já deu e true no fim
    pub fn medir_volume(&mut self, ms: f64, sr: f64, teto: Option<std::time::Duration>) -> (Option<f64>, f64, f64, bool) {
        let t0 = std::time::Instant::now(); let mut cortada = false;
        struct Bq { b: [f64; 3], a: [f64; 2], x: [f64; 2], y: [f64; 2] }
        impl Bq { fn f(&mut self, x: f64) -> f64 { let y = self.b[0] * x + self.b[1] * self.x[0] + self.b[2] * self.x[1] - self.a[0] * self.y[0] - self.a[1] * self.y[1]; self.x = [x, self.x[0]]; self.y = [y, self.y[0]]; y } }
        let kf = |sr: f64| -> (Bq, Bq) {
            let (g, q, fc) = (3.99984385397f64, 0.7071752369554193f64, 1681.9744509555319f64);
            let k = (std::f64::consts::PI * fc / sr).tan(); let vh = 10f64.powf(g / 20.0); let vb = vh.powf(0.499666774155); let a0 = 1.0 + k / q + k * k;
            let sh = Bq { b: [(vh + vb * k / q + k * k) / a0, 2.0 * (k * k - vh) / a0, (vh - vb * k / q + k * k) / a0], a: [2.0 * (k * k - 1.0) / a0, (1.0 - k / q + k * k) / a0], x: [0.0; 2], y: [0.0; 2] };
            let (q2, fc2) = (0.5003270373253953f64, 38.13547087613982f64); let k2 = (std::f64::consts::PI * fc2 / sr).tan(); let d = 1.0 + k2 / q2 + k2 * k2;
            let hp = Bq { b: [1.0, -2.0, 1.0], a: [2.0 * (k2 * k2 - 1.0) / d, (1.0 - k2 / q2 + k2 * k2) / d], x: [0.0; 2], y: [0.0; 2] };
            (sh, hp)
        };
        let ((mut al, mut bl), (mut ar, mut br)) = (kf(sr), kf(sr));
        const N: usize = 1024;
        let (mut l, mut r) = (vec![0f32; N], vec![0f32; N]);
        let (mut seg, mut acc, mut acc_n, mut pico, mut feito) = (Vec::<f64>::new(), 0f64, 0usize, 0f64, 0usize);
        let (mut silencio, mut ouviu) = (0f64, false);
        let total = (ms / 1000.0 * sr) as usize;
        let por_seg = sr as usize;
        while feito < total {
            let fim = self.render(&mut l, &mut r);
            let mut s = 0f64;
            for i in 0..N {
                let (a, b) = (l[i] as f64, r[i] as f64);
                pico = pico.max(a.abs()).max(b.abs());
                let (x, y) = (bl.f(al.f(a)), br.f(ar.f(b)));
                acc += x * x + y * y; acc_n += 1;
                if acc_n >= por_seg { seg.push(acc / acc_n as f64); acc = 0.0; acc_n = 0; }
                s += a * a + b * b;
            }
            feito += N;
            if (s / (2.0 * N as f64)).sqrt() < 0.0008 { silencio += N as f64 / sr; } else { ouviu = true; silencio = 0.0; }
            if let Some(t) = teto { if feito as f64 > sr * 2.0 && t0.elapsed() > t { cortada = true; break; } }
            if fim || (ouviu && silencio > 4.0) || (!ouviu && feito as f64 > sr * 20.0) { break; }
        }
        if acc_n > por_seg / 4 { seg.push(acc / acc_n as f64); }
        let mut st: Vec<f64> = vec![];
        let mut j = 0;
        while j + 3 <= seg.len() || (j == 0 && !seg.is_empty()) {
            let w = &seg[j..(j + 3).min(seg.len())]; let m = w.iter().sum::<f64>() / w.len() as f64;
            let lu = -0.691 + 10.0 * (m + 1e-20).log10();
            if lu > -70.0 { st.push(lu); }
            if j + 3 > seg.len() { break; }
            j += 1;
        }
        st.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let p90 = if st.is_empty() { None } else { Some(st[((st.len() as f64 * 0.9) as usize).min(st.len() - 1)]) };
        (p90, 20.0 * (pico + 1e-9).log10(), feito as f64 / sr, cortada)
    }

    pub fn render(&mut self, l: &mut [f32], r: &mut [f32]) -> bool {
        let n = l.len();
        if self.fim { l.fill(0.0); r.fill(0.0); return true; }
        if self.bl.len() < n { self.bl.resize(n, 0.0); self.br.resize(n, 0.0); }
        let (bl, br) = (self.bl.as_mut_ptr(), self.br.as_mut_ptr());
        let mut fim = false;
        if self.cls == Cls::Fur {
            let f = self.fur.unwrap();
            let r = unsafe { (f.render)(bl, br, n as c_int) };
            self.quadros += n as u64;
            if r == 0 { fim = true; }   // a música parou (FFxx)
        } else if self.cls == Cls::Sap {
            let ch = self.asap_canais as usize;
            if self.i16buf.len() < n * ch { self.i16buf.resize(n * ch, 0); }
            let got = unsafe { ASAP_Generate(self.asap, self.i16buf.as_mut_ptr() as *mut u8, (n * ch * 2) as c_int, ASAP_S16LE) };
            let q = (got.max(0) as usize) / (2 * ch);
            for i in 0..n {
                if i < q { let a = self.i16buf[i * ch] as f32 / 32768.0; self.bl[i] = a; self.br[i] = if ch > 1 { self.i16buf[i * ch + 1] as f32 / 32768.0 } else { a }; }
                else { self.bl[i] = 0.0; self.br[i] = 0.0; }
            }
            if q < n { fim = true; }
        } else if self.cls == Cls::Rgx {
            if self.i16buf.len() < n * 2 { self.i16buf.resize(n * 2, 0); }
            unsafe { rgx_render(self.i16buf.as_mut_ptr(), n as c_int); }
            self.quadros += n as u64;
            for i in 0..n { self.bl[i] = self.i16buf[i * 2] as f32 / 32768.0; self.br[i] = self.i16buf[i * 2 + 1] as f32 / 32768.0; }
            if unsafe { rgx_ended() } != 0 { fim = true; }
        } else if self.cls.psf() {
            let got = self.psf_render(n);
            for i in 0..n { self.bl[i] = self.i16buf[i * 2] as f32 / 32768.0; self.br[i] = self.i16buf[i * 2 + 1] as f32 / 32768.0; }
            if got < n { fim = true; }   // o emulador parou de vez
        } else { unsafe {
            match self.cls {
                Cls::Vgm => { rgm_vgm_render(bl, br, n as c_uint); fim = rgm_vgm_ended() != 0; }
                Cls::Gme => { rgm_gme_render(bl, br, n as c_int); fim = rgm_gme_ended() != 0; }
                Cls::Xmp => { rgm_xmp_render(bl, br, n as c_int); fim = rgm_xmp_ended() != 0; }
                Cls::Sid => { let g = rgm_sid_render(bl, br, n as c_uint); let lim = if self.sid_fim > 0.0 { self.sid_fim } else { 150000.0 }; fim = g == 0 || (!self.proprio && rgm_sid_pos_ms() > lim); }
                Cls::Mdx => { rgm_mdx_render(bl, br, n as c_int); fim = rgm_mdx_ended() != 0; }
                Cls::V2m => { let g = rgm_v2m_render(bl, br, n as u32); fim = g == 0; }
                Cls::Midi => { rgm_midi_render(bl, br, n as c_int); fim = rgm_midi_ended() != 0; }
                _ => {}
            }
        } }
        // tira o DC (passa-altas de 1 polo em ~10 Hz) e aplica o nível do formato
        let g = self.cls.ganho();
        let k = self.dc_k;
        let [mut xl, mut yl, mut xr, mut yr] = self.dc;
        for i in 0..n {
            let (a, b) = (self.bl[i], self.br[i]);
            yl = a - xl + k * yl; xl = a; yr = b - xr + k * yr; xr = b;
            l[i] = yl * g; r[i] = yr * g;
        }
        self.dc = [xl, yl, xr, yr];
        if fim { self.fim = true; }
        self.fim
    }

    pub fn pos_ms(&self) -> f64 {
        unsafe {
            match self.cls {
                Cls::Vgm => rgm_vgm_pos_ms(),
                Cls::Gme => rgm_gme_pos_ms() as f64,
                Cls::Xmp => rgm_xmp_pos_ms() as f64,
                Cls::Sid => rgm_sid_pos_ms(),
                Cls::Mdx => rgm_mdx_pos_ms(),
                Cls::V2m => rgm_v2m_pos_ms(),
                Cls::Midi => rgm_midi_pos_ms(),
                Cls::Sap => ASAP_GetPosition(self.asap) as f64,
                _ => self.quadros as f64 * 1000.0 / self.sr as f64,
            }
        }
    }

    /// {durMs, own, report, hasLoop, introMs, loopMs, totalMs} — o durInfo do rg-player.js
    pub fn dur_info(&self, voltas: u32, fade_ms: f64) -> serde_json::Value {
        let v = voltas.max(1) as f64;
        if self.cls == Cls::Vgm {
            if let Some(c) = self.vgm {
                let d = if c.tem_loop { c.intro_ms + c.loop_ms * v } else { c.total_ms };
                return serde_json::json!({"durMs": d, "own": c.tem_loop, "report": d + if c.tem_loop { fade_ms } else { 0.0 },
                    "hasLoop": c.tem_loop, "introMs": c.intro_ms, "loopMs": c.loop_ms, "totalMs": c.total_ms});
            }
        }
        if self.cls == Cls::Fur {
            let mut t = [0f64; 3];
            unsafe { (self.fur.unwrap().times)(t.as_mut_ptr()); }
            return serde_json::json!({"totalMs": t[0], "loopStartMs": t[1], "hasLoop": t[2] > 0.0 && t[1] < t[0], "own": true});
        }
        if self.cls == Cls::Rgx {
            // [duração, introdução, laço, repete] do rgx; o rg-nativo.js faz a conta das voltas
            let i = unsafe { std::slice::from_raw_parts(rgx_info(self.faixa), 4) };
            return serde_json::json!({"durMs": i[0], "introMs": i[1], "loopMs": i[2], "hasLoop": i[3] > 0.0, "own": true});
        }
        if self.cls == Cls::Sap {
            let (d, lp) = unsafe { let i = ASAP_GetInfo(self.asap); (ASAPInfo_GetDuration(i, self.faixa), ASAPInfo_GetLoop(i, self.faixa)) };
            return serde_json::json!({"durMs": d, "hasLoop": lp, "own": true});
        }
        let dd = unsafe {
            match self.cls {
                Cls::Gme => rgm_gme_len(3) as f64,
                Cls::Xmp => rgm_xmp_length_ms() as f64 * v,
                Cls::Sid => if self.sid_fim > 0.0 { self.sid_fim } else { 150000.0 },
                Cls::Mdx => rgm_mdx_length_ms(),
                Cls::V2m => rgm_v2m_length_ms(),
                Cls::Midi => rgm_midi_length_ms(),
                _ => 0.0,   // VGM sem cabeçalho; PSF: a duração vem das etiquetas (a interface lê)
            }
        };
        let dd = if dd > 0.0 { dd } else { 0.0 };
        let fade = if self.cls == Cls::Gme { fade_ms } else { 0.0 };
        serde_json::json!({"durMs": dd, "own": false, "report": if dd > 0.0 { dd + fade } else { 0.0 }})
    }

    /// quando a duração é do player (loops medidos, subfaixas), o motor toca sem parar sozinho
    pub fn set_indefinido(&mut self, proprio: bool) {
        self.proprio = proprio;
        if self.cls == Cls::Gme { unsafe { rgm_gme_set_fade(if proprio { -1 } else { rgm_gme_len(3) }, 5000); } }
    }

    /// pular para um ponto; SPC/NSF, SID e MDX não pulam direto: avançam (aqui pode, é nativo e rápido)
    pub fn seek(&mut self, ms: f64) {
        self.fim = false;
        let ms = ms.max(0.0);
        unsafe {
            match self.cls {
                Cls::Vgm => rgm_vgm_seek_ms(ms),
                Cls::Xmp => rgm_xmp_seek_ms(ms as c_int),
                Cls::V2m => rgm_v2m_seek_ms(ms),
                Cls::Midi => rgm_midi_seek_ms(ms),
                Cls::Gme => { if ms < self.pos_ms() { rgm_gme_seek_ms(0); } rgm_gme_seek_ms(ms as c_int); }
                Cls::Sid => rgm_sid_skip_to_ms(ms),
                Cls::Mdx => if let Some((a, b)) = &self.mdx_caminhos { rgm_mdx_skip_to_ms(ms, a.as_ptr() as *mut c_char, b.as_ptr() as *mut c_char); },
                Cls::Sap => { ASAP_Seek(self.asap, ms as c_int); }
                Cls::Fur => { let got = (self.fur.unwrap().seek)(ms); self.quadros = (got * self.sr as f64 / 1000.0) as u64; }
                Cls::Rgx => { rgx_seek(ms); self.quadros = (ms * self.sr as f64 / 1000.0) as u64; }
                _ => {
                    // PSF: recomeça e emula sem tocar até o ponto (bem mais rápido que o tempo real)
                    let alvo = (ms * self.sr as f64 / 1000.0) as u64;
                    if alvo < self.quadros { let _ = self.psf_iniciar(); }
                    while self.quadros < alvo { let k = ((alvo - self.quadros) as usize).min(4096); self.psf_render(k); }
                }
            }
        }
        self.aplicar_mudos();
    }

    fn aplicar_mudos(&self) {
        unsafe {
            match self.cls {
                Cls::Vgm => for (i, m) in self.mudo.iter().enumerate() { rgm_vgm_mute(i as c_int, *m as c_int); },
                Cls::Xmp => for (i, m) in self.mudo.iter().enumerate() { rgm_xmp_mute(i as c_int, *m as c_int); },
                _ => {
                    let mut k: u32 = 0;
                    for (i, m) in self.mudo.iter().enumerate().take(32) { if *m { k |= 1 << i; } }
                    match self.cls {
                        Cls::Gme => rgm_gme_set_mute_mask(k as c_int),
                        Cls::Sid => rgm_sid_set_mute_mask(k),
                        Cls::Mdx => rgm_mdx_set_mute_mask(k as c_int),
                        Cls::Midi => rgm_midi_set_mute_mask(k),
                        Cls::Ssf => ssf_mute(k),
                        Cls::Dsf => {
                            let mut hi: u32 = 0;
                            for (i, m) in self.mudo.iter().enumerate().skip(32).take(32) { if *m { hi |= 1 << (i - 32); } }
                            dsf_mute(k, hi)
                        }
                        Cls::Snsf => snsf_mute(k & 0xFF),
                        Cls::Psf => if psx_rg_versao() == 2 {
                            // PS2: 24 vozes em cada núcleo do SPU2
                            let (mut c0, mut c1) = (0u32, 0u32);
                            for (i, m) in self.mudo.iter().enumerate().take(48) { if *m { if i < 24 { c0 |= 1 << i; } else { c1 |= 1 << (i - 24); } } }
                            psx_rg_mute2(c0, c1);
                        } else { psx_rg_mute(k) },
                        Cls::Gsf => gsf_mute(k as c_int),
                        Cls::Ds => ds_mute(k & 0xFFFF),
                        Cls::Ncsf => ncsf_mute(k & 0xFFFF),
                        Cls::Usf => usf_rg_mute(k),
                        Cls::Qsf => qsf_mute(k),
                        Cls::V2m => rgm_v2m_set_mute_mask(k),
                        Cls::Rgx => rgx_mute(k),
                        Cls::Fur => { let f = self.fur.unwrap(); for (i, m) in self.mudo.iter().enumerate() { (f.mute)(i as c_int, *m as c_int); } }
                        Cls::Sap => ASAP_MutePokeyChannels(self.asap, (k & 0xFF) as c_int),
                        _ => {}
                    }
                }
            }
        }
    }

    fn aplicar_ganhos(&self) {
        for (i, g) in self.ganho.iter().enumerate() {
            let (i, g) = (i as c_int, *g);
            unsafe {
                match self.cls {
                    Cls::Vgm => rgm_vgm_gain(i, g), Cls::Gme => rgm_gme_gain(i, g), Cls::Xmp => rgm_xmp_gain(i, g), Cls::Sid => rgm_sid_gain(i, g),
                    Cls::Mdx => rgm_mdx_gain(i, g), Cls::V2m => rgm_v2m_gain(i, g), Cls::Midi => rgm_midi_gain(i, g), Cls::Ssf => ssf_ganho(i, g),
                    Cls::Dsf => dsf_ganho(i, g), Cls::Snsf => snsf_ganho(i, g), Cls::Psf => psx_rg_ganho(i, g), Cls::Sap => ASAP_RgGanho(i, g),
                    Cls::Gsf => gsf_ganho(i, g), Cls::Ds => ds_ganho(i, g), Cls::Qsf => qsf_ganho(i, g), Cls::Ncsf => ncsf_ganho(i, g),
                    Cls::Usf => usf_rg_ganho(i, g), Cls::Rgx => rgx_gain(i, g),
                    Cls::Fur => { if let Some(f) = self.fur.unwrap().gain { f(i, g); } }
                }
            }
        }
    }
    /// volume de cada voz: 1 = normal, 0 = nada, até 4 (o player usa até 2)
    pub fn set_ganhos(&mut self, g: &[f32]) {
        for i in 0..self.n_vozes { let x = g.get(i).copied().unwrap_or(1.0); self.ganho[i] = if x.is_finite() { x.clamp(0.0, 4.0) } else { 1.0 }; }
        self.aplicar_ganhos();
    }
    pub fn algum_ganho(&self) -> bool { self.ganho.iter().any(|g| *g != 1.0) }
    /// vozes que só dá para saber depois de tocar (USF e V2M): bit = já tocou; None nos outros formatos
    pub fn vozes_usadas(&self) -> Option<u32> { unsafe { match self.cls { Cls::Usf => Some(usf_rg_usadas()), Cls::V2m => Some(rgm_v2m_used()), _ => None } } }

    /// máscara do gadget: true = toca
    pub fn set_mascara(&mut self, m: &[bool]) {
        for i in 0..self.n_vozes.min(m.len()) { self.mudo[i] = !m[i]; }
        self.aplicar_mudos();
    }
    pub fn algum_mudo(&self) -> bool { self.mudo.iter().any(|m| *m) }

    pub fn vozes(&self) -> serde_json::Value {
        let mut nomes: Vec<String> = vec![];
        let mut grupos: Vec<Grupo> = vec![];
        let n = self.n_vozes;
        unsafe {
            match self.cls {
                Cls::Vgm => for i in 0..n {
                    let chip = texto(rgm_vgm_voice_chip(i as c_int)); let nm = texto(rgm_vgm_voice_name(i as c_int));
                    if grupos.last().map(|g| g.name != chip).unwrap_or(true) { grupos.push(Grupo { name: chip, voices: vec![] }); }
                    nomes.push(nm.clone()); grupos.last_mut().unwrap().voices.push(Voz { idx: i, name: nm });
                },
                Cls::Gme => {
                    let sys = texto(rgm_gme_type());
                    let mut g = Grupo { name: if sys.is_empty() { "Chip".into() } else { sys }, voices: vec![] };
                    for i in 0..n { let mut vn = texto(rgm_gme_voice_name(i as c_int)); if vn.is_empty() { vn = format!("Ch {}", i + 1); } nomes.push(vn.clone()); g.voices.push(Voz { idx: i, name: vn }); }
                    if n > 0 { grupos.push(g); }
                }
                Cls::Sid => for i in 0..n {
                    if i % 3 == 0 { grupos.push(Grupo { name: if n > 3 { format!("SID {}", i / 3 + 1) } else { "SID".into() }, voices: vec![] }); }
                    let nm = format!("Voz {}", i % 3 + 1); nomes.push(nm.clone()); grupos.last_mut().unwrap().voices.push(Voz { idx: i, name: nm });
                },
                Cls::Mdx => for i in 0..n {
                    if i == 0 { grupos.push(Grupo { name: "YM2151 (OPM)".into(), voices: vec![] }); }
                    if i == 8 { grupos.push(Grupo { name: if n == 9 { "OKI MSM6258".into() } else { "PCM8".into() }, voices: vec![] }); }
                    let nm = if i < 8 { format!("FM {}", i + 1) } else { format!("PCM {}", i - 7) }; nomes.push(nm.clone()); grupos.last_mut().unwrap().voices.push(Voz { idx: i, name: nm });
                },
                Cls::Ssf => for i in 0..n { nomes.push(format!("SCSP {}", i + 1)); },
                Cls::Dsf => {
                    let mut g = Grupo { name: "Dreamcast AICA".into(), voices: vec![] };
                    for i in 0..n { let nm = format!("Canal {}", i + 1); nomes.push(nm.clone()); g.voices.push(Voz { idx: i, name: nm }); }
                    grupos.push(g);
                }
                Cls::Rgx => {
                    let gn = texto(rgx_str(3));
                    let mut g = Grupo { name: if gn.is_empty() { texto(rgx_str(2)) } else { gn }, voices: vec![] };
                    for i in 0..n { let nm = texto(rgx_voice_name(i as c_int)); nomes.push(nm.clone()); g.voices.push(Voz { idx: i, name: nm }); }
                    if n > 0 { grupos.push(g); }
                }
                Cls::Snsf => {
                    let mut g = Grupo { name: "Super Nintendo S-DSP".into(), voices: vec![] };
                    for i in 0..n { let nm = format!("Voz {}", i + 1); nomes.push(nm.clone()); g.voices.push(Voz { idx: i, name: nm }); }
                    grupos.push(g);
                }
                Cls::Ds | Cls::Ncsf => {
                    let mut g = Grupo { name: "Nintendo DS SPU".into(), voices: vec![] };
                    for i in 0..n { let nm = format!("Canal {}", i + 1); nomes.push(nm.clone()); g.voices.push(Voz { idx: i, name: nm }); }
                    grupos.push(g);
                }
                Cls::Fur => {
                    let sys = crate::furnace::texto((self.fur.unwrap().info)(3));
                    let mut g = Grupo { name: if sys.is_empty() { "Furnace".into() } else { sys }, voices: vec![] };
                    for (i, nm) in self.fur_nomes.iter().enumerate() { nomes.push(nm.clone()); g.voices.push(Voz { idx: i, name: nm.clone() }); }
                    grupos.push(g);
                }
                Cls::Usf | Cls::V2m => {
                    let us = self.cls == Cls::Usf;
                    let mut g = Grupo { name: if us { "Nintendo 64 RSP".into() } else { "Farbrausch V2".into() }, voices: vec![] };
                    for i in 0..n { let nm = if us { format!("Voz {}", i + 1) } else { format!("Canal {}", i + 1) }; nomes.push(nm.clone()); g.voices.push(Voz { idx: i, name: nm }); }
                    grupos.push(g);
                }
                Cls::Qsf => {
                    let mut g = Grupo { name: "Capcom QSound".into(), voices: vec![] };
                    for i in 0..n { let nm = if i < 16 { format!("PCM {}", i + 1) } else { format!("ADPCM {}", i - 15) }; nomes.push(nm.clone()); g.voices.push(Voz { idx: i, name: nm }); }
                    grupos.push(g);
                }
                Cls::Gsf => {
                    let mut a = Grupo { name: "Direct Sound".into(), voices: vec![] };
                    let mut b = Grupo { name: "GB APU".into(), voices: vec![] };
                    let nm = ["Pulso 1", "Pulso 2", "Onda", "Ruído", "PCM A", "PCM B"];
                    for i in 0..6 { nomes.push(nm[i].into()); if i >= 4 { a.voices.push(Voz { idx: i, name: nm[i].into() }); } else { b.voices.push(Voz { idx: i, name: nm[i].into() }); } }
                    grupos.push(a); grupos.push(b);
                }
                Cls::Sap => {
                    let mut g = Grupo { name: "POKEY".into(), voices: vec![] };
                    for i in 0..n { let nm = format!("Ch {}", i + 1); nomes.push(nm.clone()); g.voices.push(Voz { idx: i, name: nm }); }
                    grupos.push(g);
                }
                Cls::Psf if n == 48 => {
                    // PS2: dois núcleos do SPU2 com 24 vozes cada
                    for c in 0..2 {
                        let mut g = Grupo { name: format!("PlayStation 2 SPU2 · núcleo {}", c), voices: vec![] };
                        for i in 0..24 { let nm = format!("Voz {}", i + 1); nomes.push(nm.clone()); g.voices.push(Voz { idx: c * 24 + i, name: nm }); }
                        grupos.push(g);
                    }
                }
                Cls::Psf => {
                    let mut g = Grupo { name: "PlayStation SPU".into(), voices: vec![] };
                    for i in 0..n { let nm = format!("Voz {}", i + 1); nomes.push(nm.clone()); g.voices.push(Voz { idx: i, name: nm }); }
                    grupos.push(g);
                }
                Cls::Midi => { let u = rgm_midi_used_channels(); for i in 0..16 { nomes.push(format!("{}{}", if i == 9 { "Bateria".to_string() } else { format!("Canal {}", i + 1) }, if (u >> i) & 1 == 1 { "" } else { " (vazio)" })); } }
                _ => for i in 0..n { nomes.push(format!("Ch {}", i + 1)); },
            }
        }
        // Furnace: os chips um por um (o nome do sistema pode ser só "multi-system"); vazio com a biblioteca antiga
        let chips: Vec<String> = if self.cls == Cls::Fur { crate::furnace::texto(unsafe { (self.fur.unwrap().info)(6) }).split('|').filter(|x| !x.is_empty()).map(|x| x.to_string()).collect() } else { vec![] };
        serde_json::json!({"chips": chips, "names": nomes, "mask": self.mudo.iter().map(|m| !m).collect::<Vec<_>>(), "gain": self.ganho, "usadas": self.vozes_usadas(), "groups": grupos})
    }

    pub fn num_subfaixas(&self) -> i32 {
        unsafe { match self.cls { Cls::Gme => rgm_gme_track_count().max(1), Cls::Sid => rgm_sid_songs().max(1), Cls::Sap => ASAPInfo_GetSongs(ASAP_GetInfo(self.asap)).max(1),
            Cls::Fur => (self.fur.unwrap().subsongs)().max(1), Cls::Rgx => rgx_tracks().max(1), _ => 1 } }
    }
    pub fn subfaixa(&self) -> i32 {
        unsafe { match self.cls { Cls::Gme | Cls::Sap | Cls::Fur | Cls::Rgx => self.faixa, Cls::Sid => (rgm_sid_current() - 1).max(0), _ => 0 } }
    }
    pub fn tocar_subfaixa(&mut self, i: i32) {
        self.fim = false;
        unsafe {
            match self.cls {
                Cls::Gme => { self.faixa = i; rgm_gme_start(i); let p = self.proprio; self.set_indefinido(p); self.aplicar_mudos(); }
                Cls::Sid => { if i != self.sid_song { self.sid_song = i; rgm_sid_select((i + 1) as c_uint); self.aplicar_mudos(); } }
                Cls::Sap => { self.faixa = i; ASAP_PlaySong(self.asap, i, -1); self.aplicar_mudos(); }
                Cls::Fur => { let f = self.fur.unwrap(); if i >= 0 && i < (f.subsongs)() { (f.subsong)(i); self.faixa = i; self.fur_preparar(); } }
                Cls::Rgx => { if i >= 0 && i < rgx_tracks() { self.faixa = i; rgx_set_track(i); self.quadros = 0; self.aplicar_mudos(); } }
                _ => {}
            }
        }
    }
    pub fn titulo(&self) -> String {
        unsafe {
            match self.cls {
                Cls::Vgm => { let k = CString::new("TITLE").unwrap(); texto(rgm_vgm_tag(k.as_ptr())) }
                Cls::Gme => texto(rgm_gme_text(self.faixa, 2)),
                Cls::Xmp => texto(rgm_xmp_title()),
                Cls::Sid => texto(rgm_sid_info(0)),
                Cls::Sap => texto(ASAPInfo_GetTitle(ASAP_GetInfo(self.asap))),
                Cls::Fur => { let f = self.fur.unwrap(); let (t, a) = (crate::furnace::texto((f.info)(0)), crate::furnace::texto((f.info)(1))); if t.is_empty() { t } else if a.is_empty() { t } else { format!("{} - {}", a, t) } }
                Cls::Rgx => { let (t, a) = (texto(rgx_str(0)), texto(rgx_str(1))); if a.is_empty() || t.is_empty() { t } else { format!("{} - {}", a, t) } }
                _ => String::new(),   // MDX: o título é Shift-JIS, a interface lê do arquivo
            }
        }
    }
    /// MOD/XM/IT: quantas vezes o módulo repete (o libxmp toca as voltas sozinho)
    pub fn set_voltas(&self, v: u32) { if self.cls == Cls::Xmp { unsafe { rgm_xmp_set_loops(v.max(1) as c_int); } } }
    pub fn set_velocidade(&self, v: f64) {
        let v = if v > 0.0 { v } else { 1.0 };
        unsafe {
            match self.cls {
                Cls::Vgm => rgm_vgm_set_speed(v), Cls::Gme => rgm_gme_set_tempo(v), Cls::Xmp => rgm_xmp_set_tempo(v),
                Cls::Sid => rgm_sid_set_speed(v), Cls::Midi => rgm_midi_set_speed(v), _ => {}
            }
        }
    }
}

impl Drop for Motor {
    fn drop(&mut self) {
        unsafe {
            match self.cls {
                Cls::Vgm => rgm_vgm_close(), Cls::Gme => rgm_gme_close(), Cls::Xmp => rgm_xmp_close(),
                Cls::Sid => rgm_sid_close(), Cls::Mdx => rgm_mdx_close(), Cls::V2m => rgm_v2m_close(),
                Cls::Sap => if !self.asap.is_null() { ASAP_Delete(self.asap); },
                Cls::Rgx => rgx_close(),
                _ => {}
            }
        }
    }
}

/// .mus do Sidplayer do C64: cabeçalho de 8 bytes (endereço e os tamanhos das 3 vozes); cada voz termina no HLT (01 4F)
fn mus_c64(b: &[u8]) -> bool {
    if b.len() < 8 { return false; }
    let v1 = 8 + (b[2] as usize | (b[3] as usize) << 8);
    let v2 = v1 + (b[4] as usize | (b[5] as usize) << 8);
    let v3 = v2 + (b[6] as usize | (b[7] as usize) << 8);
    if v3 > b.len() { return false; }
    let hlt = |o: usize| o >= 2 && b[o - 2] == 0x01 && b[o - 1] == 0x4F;
    hlt(v1) && hlt(v2) && hlt(v3)
}
