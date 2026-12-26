// Chiptune Player (programa) — Online Archive: o que busca, guarda e abre as músicas dos acervos públicos da internet
// Copyright (C) 2026 Luc Niemann — https://github.com/LucNiemann/chiptune-player
// SPDX-License-Identifier: GPL-3.0-or-later
// Licença GPL 3 com termos adicionais de crédito (seção 7): veja ADDITIONAL-TERMS.md no repositório.
//
// Quem sabe ler a página de cada acervo é player/rg-online.js; aqui fica o que o navegador não faz: baixar de outro site
// (sempre do site original, dizendo quem somos), guardar no aparelho o que já foi baixado, abrir pacotes (7z, zip, lha)
// e procurar nas listas completas do Modland e do HVSC. Endereço de uma música do acervo:
//   https://online.rg/u/<endereço>/<nome>       arquivo solto            https://online.rg/g/...  o mesmo, tirando o gzip
//   https://online.rg/a/<pacote>/<caminho>      arquivo dentro do pacote (as bibliotecas .psflib etc. saem do mesmo pacote)
//   https://online.rg/p/<página>/<nome>         a página que tem o link do arquivo de som (KHInsider, OCRemix)
use std::collections::{BTreeMap, HashMap};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, SystemTime};
use tauri::{Emitter, Manager};

const QUEM: &str = concat!("ChiptunePlayer/", env!("CARGO_PKG_VERSION"), " (+https://github.com/LucNiemann/chiptune-player)");
const GUARDA_MAX: u64 = 2 << 30;     // o que fica guardado no aparelho (o mais antigo sai primeiro)
const BAIXA_MAX: u64 = 1536 << 20;   // maior arquivo que se baixa
/// só os sites dos acervos (e o que está embaixo deles)
const SITES: &[&str] = &["modland.com", "vgmrips.net", "hvsc.de", "hvsc.brona.dk", "asma.atari.org", "joshw.info", "amp.dascene.net",
    "modarchive.org", "aminet.net", "scene.org", "zxart.ee", "zxtunes.com", "abrimaal.pro-e.pl", "khinsider.com", "vgmsite.com",
    "vgmtreasurechest.com", "ocremix.org", "ocrmirror.org", "chiptune.app", "gifx.co"];

static PASTA: OnceLock<PathBuf> = OnceLock::new();
static VEZ: Mutex<Option<HashMap<String, Arc<Mutex<()>>>>> = Mutex::new(None);
static INDICES: Mutex<Option<HashMap<&'static str, (Arc<Vec<u8>>, SystemTime)>>> = Mutex::new(None);
static APP: OnceLock<tauri::AppHandle> = OnceLock::new();

pub fn iniciar(app: &tauri::AppHandle) {
    let _ = APP.set(app.clone());
    let p = app.path().app_cache_dir().unwrap_or_else(|_| std::env::temp_dir()).join("online");
    let _ = std::fs::create_dir_all(&p);
    let _ = PASTA.set(p);
}
fn pasta() -> PathBuf { PASTA.get().cloned().unwrap_or_else(|| std::env::temp_dir().join("rg-online")) }

fn chave(s: &str) -> String {   // FNV-1a duas vezes (128 bits): nome do arquivo guardado
    let f = |mut h: u64| { for b in s.bytes() { h = (h ^ b as u64).wrapping_mul(0x100000001b3); } h };
    format!("{:016x}{:016x}", f(0xcbf29ce484222325), f(0x9ae16a3b2f90404f))
}
fn desfaz(s: &str) -> String { crate::desfazer_url(s) }

/// http(s), sem usuário nem porta, e de um dos sites (qualquer = link que a própria página do acervo deu)
fn confere(u: &str, qualquer: bool) -> Result<String, String> {
    let resto = u.strip_prefix("https://").or_else(|| u.strip_prefix("http://")).ok_or("endereço inválido")?;
    let host = resto.split(['/', '?', '#']).next().unwrap_or("").to_ascii_lowercase();
    if host.is_empty() || !host.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'.' || c == b'-') { return Err("endereço inválido".into()); }
    if SITES.iter().any(|s| host == *s || host.ends_with(&format!(".{}", s))) { return Ok(host); }
    // fora da lista: só nome de site de verdade (nada de número de IP nem de máquina da rede de casa)
    let fim = host.rsplit('.').next().unwrap_or("");
    if qualquer && u.starts_with("https://") && host.contains('.') && fim.len() >= 2 && fim.bytes().all(|c| c.is_ascii_alphabetic()) && !["local", "localhost", "internal", "lan", "home", "arpa"].contains(&fim) { return Ok(host); }
    Err(format!("site fora da lista: {}", host))
}

fn agente() -> &'static ureq::Agent {
    static A: OnceLock<ureq::Agent> = OnceLock::new();
    A.get_or_init(|| ureq::Agent::config_builder().user_agent(QUEM).max_redirects(0).http_status_as_error(false)
        .timeout_connect(Some(Duration::from_secs(15))).timeout_recv_response(Some(Duration::from_secs(40))).build().new_agent())
}

fn junta(base: &str, l: &str) -> String {
    if l.starts_with("http://") || l.starts_with("https://") { return l.into(); }
    let i = base.find("://").map(|i| i + 3).unwrap_or(0); let esq = &base[..i];
    if let Some(x) = l.strip_prefix("//") { return format!("{}{}", esq, x); }
    let f = base[i..].find('/').map(|k| k + i).unwrap_or(base.len());
    if l.starts_with('/') { return format!("{}{}", &base[..f], l); }
    let limpo = base.split(['?', '#']).next().unwrap_or(base); let d = limpo.rfind('/').filter(|k| *k >= f).map(|k| &limpo[..k + 1]).unwrap_or(limpo);
    format!("{}{}{}", d, if d.ends_with('/') { "" } else { "/" }, l)
}

/// baixa para um arquivo (com o andamento na tela quando é grande)
fn baixa(url: &str, dest: &Path, qualquer: bool) -> Result<(), String> {
    let mut u = url.split('#').next().unwrap_or(url).replace(' ', "%20");
    for _ in 0..6 {
        let host = confere(&u, qualquer)?;
        let mut r = agente().get(&u).call().map_err(|e| format!("{}: {}", host, e))?;
        let st = r.status().as_u16();
        if (300..400).contains(&st) {
            let l = r.headers().get("location").and_then(|v| v.to_str().ok()).ok_or("desvio sem endereço")?.to_string();
            u = junta(&u, &l).replace(' ', "%20"); continue;
        }
        if st != 200 { return Err(format!("{}: HTTP {}", host, st)); }
        let total = r.headers().get("content-length").and_then(|v| v.to_str().ok()).and_then(|v| v.parse::<u64>().ok()).unwrap_or(0);
        if total > BAIXA_MAX { return Err(format!("arquivo grande demais ({} MB)", total >> 20)); }
        let mut le = r.body_mut().with_config().limit(BAIXA_MAX).reader();
        let tmp = dest.with_extension("parte");
        let mut f = std::fs::File::create(&tmp).map_err(|e| e.to_string())?;
        let (mut b, mut feito, mut dito) = (vec![0u8; 1 << 16], 0u64, 0u64);
        loop {
            let n = le.read(&mut b).map_err(|e| { let _ = std::fs::remove_file(&tmp); format!("{}: {}", host, e) })?;
            if n == 0 { break; }
            std::io::Write::write_all(&mut f, &b[..n]).map_err(|e| { let _ = std::fs::remove_file(&tmp); e.to_string() })?;
            feito += n as u64;
            if total > (3 << 20) && feito - dito >= total / 50 { dito = feito; if let Some(a) = APP.get() { let _ = a.emit("rg-online", serde_json::json!({"feito": feito, "total": total})); } }
        }
        drop(f);
        if total > (3 << 20) { if let Some(a) = APP.get() { let _ = a.emit("rg-online", serde_json::json!({"feito": total, "total": total, "fim": true})); } }
        if total > 0 && feito != total && r.headers().get("content-encoding").is_none() { let _ = std::fs::remove_file(&tmp); return Err(format!("{}: veio pela metade", host)); }
        std::fs::rename(&tmp, dest).map_err(|e| e.to_string())?;
        return Ok(());
    }
    Err("desvios demais".into())
}

fn vez(k: &str) -> Arc<Mutex<()>> {
    let mut v = VEZ.lock().unwrap_or_else(|e| e.into_inner());
    let m = v.get_or_insert_with(HashMap::new);
    if m.len() > 500 { m.retain(|_, a| Arc::strong_count(a) > 1); }
    m.entry(k.into()).or_default().clone()
}
fn idade(p: &Path) -> Option<Duration> { std::fs::metadata(p).ok()?.modified().ok().map(|t| t.elapsed().unwrap_or_default()) }

/// o arquivo, do que está guardado ou da internet. dias = por quanto tempo o guardado vale (sem internet, o velho serve)
fn guardado(url: &str, dias: f64, qualquer: bool) -> Result<PathBuf, String> {
    let k = chave(url); let p = pasta().join(&k[..2]); let arq = p.join(&k);
    let t = vez(&k); let _t = t.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(i) = idade(&arq) { if i.as_secs_f64() < dias * 86400.0 { return Ok(arq); } }
    std::fs::create_dir_all(&p).map_err(|e| e.to_string())?;
    match baixa(url, &arq, qualquer) {
        Ok(()) => { arruma(); Ok(arq) }
        Err(e) => if arq.exists() { Ok(arq) } else { crate::registra(&format!("online: {} ({})", e, url)); Err(e) }
    }
}

/// tamanho do que está guardado; com limite, apaga o mais antigo até caber (as listas e os pacotes abertos contam)
fn soma(max: Option<u64>) -> u64 {
    fn anda(d: &Path, o: &mut Vec<(SystemTime, u64, PathBuf)>) { if let Ok(l) = std::fs::read_dir(d) { for e in l.flatten() { let p = e.path(); if let Ok(m) = e.metadata() {
        if m.is_dir() { if d.ends_with("x") { let mut s = vec![]; anda(&p, &mut s); o.push((m.modified().unwrap_or(SystemTime::UNIX_EPOCH), s.iter().map(|x| x.1).sum(), p)); } else { anda(&p, o); } }
        else { o.push((m.modified().unwrap_or(SystemTime::UNIX_EPOCH), m.len(), p)); } } } } }
    let mut v = vec![]; anda(&pasta(), &mut v);
    let mut t: u64 = v.iter().map(|x| x.1).sum();
    if let Some(m) = max { if t > m {
        v.sort_by_key(|x| x.0);
        for (quando, n, p) in v { if t <= m * 9 / 10 { break; } if quando.elapsed().unwrap_or_default().as_secs() < 600 { continue; }
            if (if p.is_dir() { std::fs::remove_dir_all(&p) } else { std::fs::remove_file(&p) }).is_ok() { t -= n; } }
    } }
    t
}
fn arruma() {
    static N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    if N.fetch_add(1, std::sync::atomic::Ordering::Relaxed) % 20 == 0 { std::thread::spawn(|| { soma(Some(GUARDA_MAX)); }); }
}

/// caminho de dentro do pacote, sem nada que saia da pasta
fn limpo(n: &str) -> Option<String> {
    let v: Vec<String> = n.replace('\\', "/").split('/').filter(|x| !x.is_empty() && *x != ".").map(|x| x.chars().map(|c| if c.is_control() || "<>:\"|?*".contains(c) { '_' } else { c }).collect::<String>().trim_end_matches([' ', '.']).to_string()).collect();
    if v.is_empty() || v.iter().any(|x| x.is_empty()) || n.split(['/', '\\']).any(|x| x == "..") { None } else { Some(v.join("/")) }
}

fn abre_pacote(url: &str) -> Result<PathBuf, String> {
    let k = chave(url); let d = pasta().join("x").join(&k);
    let t = vez(&format!("x{}", k)); let _t = t.lock().unwrap_or_else(|e| e.into_inner());
    if d.join(".ok").exists() { let _ = std::fs::write(d.join(".ok"), b""); return Ok(d); }
    let arq = guardado(url, 3650.0, false)?;
    let _ = std::fs::remove_dir_all(&d); std::fs::create_dir_all(&d).map_err(|e| e.to_string())?;
    let r = extrai(&arq, &d);
    let _ = std::fs::remove_file(&arq);   // fica só aberto (não ocupa duas vezes); se deu errado, baixa de novo na próxima
    if let Err(e) = r { let _ = std::fs::remove_dir_all(&d); return Err(format!("pacote: {}", e)); }
    std::fs::write(d.join(".ok"), b"").map_err(|e| e.to_string())?;
    Ok(d)
}
fn extrai(arq: &Path, d: &Path) -> Result<(), String> {
    let mut cab = [0u8; 8]; let mut f = std::fs::File::open(arq).map_err(|e| e.to_string())?; let _ = f.read(&mut cab); drop(f);
    const TUDO: u64 = 4 << 30; let mut saiu = 0u64;
    let mut grava = |n: &str, r: &mut dyn Read| -> Result<(), String> {
        let Some(n) = limpo(n) else { std::io::copy(r, &mut std::io::sink()).map_err(|e| e.to_string())?; return Ok(()) };
        let p = d.join(&n); if let Some(x) = p.parent() { std::fs::create_dir_all(x).map_err(|e| e.to_string())?; }
        let mut s = std::fs::File::create(&p).map_err(|e| e.to_string())?;
        saiu += std::io::copy(&mut r.take(TUDO), &mut s).map_err(|e| e.to_string())?;
        if saiu > TUDO { return Err("grande demais".into()); }
        Ok(())
    };
    if cab.starts_with(b"7z\xBC\xAF\x27\x1C") {
        let mut a = sevenz_rust2::ArchiveReader::open(arq, sevenz_rust2::Password::empty()).map_err(|e| e.to_string())?;
        let mut ruim = None;
        a.for_each_entries(|e, r| { if e.is_directory() { return Ok(true); } if let Err(x) = grava(e.name(), r) { ruim = Some(x); return Ok(false); } Ok(true) }).map_err(|e| e.to_string())?;
        return ruim.map_or(Ok(()), Err);
    }
    if cab.starts_with(b"PK") {
        let mut z = zip::ZipArchive::new(std::fs::File::open(arq).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
        for i in 0..z.len() { let mut e = z.by_index(i).map_err(|e| e.to_string())?; if e.is_dir() { continue; } let n = e.name().map(|x| x.to_string()).map_err(|e| e.to_string())?; grava(&n, &mut e)?; }
        return Ok(());
    }
    if cab[2..].starts_with(b"-lh") || cab[2..].starts_with(b"-lz") {
        let mut l = delharc::parse_file(arq).map_err(|e| e.to_string())?;
        loop {
            let (n, dir) = (l.header().parse_pathname_to_str(), l.header().is_directory());
            if !dir && l.is_decoder_supported() { grava(&n, &mut l)?; }
            if !l.next_file().map_err(|e| e.to_string())? { break; }
        }
        return Ok(());
    }
    Err("formato de pacote desconhecido".into())
}
fn arquivos(d: &Path) -> Vec<(String, u64)> {
    fn anda(d: &Path, pre: &str, o: &mut Vec<(String, u64)>) { if let Ok(l) = std::fs::read_dir(d) { for e in l.flatten() { let n = e.file_name().to_string_lossy().to_string(); if n == ".ok" { continue; }
        if let Ok(m) = e.metadata() { if m.is_dir() { anda(&e.path(), &format!("{}{}/", pre, n), o); } else { o.push((format!("{}{}", pre, n), m.len())); } } } } }
    let mut v = vec![]; anda(d, "", &mut v); v.sort(); v
}

fn sem_gzip(b: Vec<u8>) -> Vec<u8> {
    if !b.starts_with(&[0x1f, 0x8b]) { return b; }
    let mut o = vec![]; if flate2::read::GzDecoder::new(&b[..]).take(64 << 20).read_to_end(&mut o).is_ok() && !o.is_empty() { o } else { b }
}
fn texto_de(b: Vec<u8>) -> String { match String::from_utf8(b) { Ok(s) => s, Err(e) => e.into_bytes().iter().map(|c| *c as char).collect() } }

/// o link do arquivo de som dentro da página (KHInsider: o do MP3; OCRemix: o do espelho)
pub fn link_de_som(pag: &str, h: &str) -> Option<String> {
    let mut achou: Vec<String> = vec![];
    for p in h.split("href=\"").skip(1) { let l = p.split('"').next().unwrap_or("").replace("&amp;", "&"); let x = l.split(['?', '#']).next().unwrap_or("").to_ascii_lowercase();
        if [".mp3", ".flac", ".m4a", ".ogg", ".opus", ".wav"].iter().any(|e| x.ends_with(e)) { let l = junta(pag, &l); if !l.contains("/game-soundtracks/album/") { achou.push(l); } } }
    let ordem = |l: &String| (!l.to_ascii_lowercase().contains(".mp3"), !l.contains("ocrmirror.org"));
    achou.sort_by_key(ordem); achou.into_iter().next()
}

pub fn ler(u: &str) -> Result<Vec<u8>, String> {
    let r = u.strip_prefix("https://online.rg/").ok_or("endereço")?; let r = r.split(['?', '#']).next().unwrap_or(r);
    let mut p = r.splitn(3, '/'); let (tipo, end, resto) = (p.next().unwrap_or(""), desfaz(p.next().unwrap_or("")), desfaz(p.next().unwrap_or("")));
    let le = |p: PathBuf| std::fs::read(p).map_err(|e| e.to_string());
    match tipo {
        "u" => le(guardado(&end, 3650.0, false)?),
        "g" => Ok(sem_gzip(le(guardado(&end, 3650.0, false)?)?)),
        "a" => {
            let d = abre_pacote(&end)?; let n = limpo(&resto).ok_or("nome")?;
            if let Ok(b) = std::fs::read(d.join(&n)) { return Ok(b); }
            // o nome da biblioteca (.psflib etc.) às vezes vem com outra caixa
            let q = n.to_lowercase(); let v = arquivos(&d);
            let a = v.iter().find(|x| x.0.to_lowercase() == q).or_else(|| v.iter().find(|x| x.0.to_lowercase().rsplit('/').next() == q.rsplit('/').next())).ok_or("HTTP 404")?;
            le(d.join(&a.0))
        }
        "p" => {
            let h = texto_de(le(guardado(&end, 7.0, false)?)?);
            let l = link_de_som(&end, &h).ok_or("a página não tem o arquivo de som")?;
            le(guardado(&l, 3650.0, true)?)
        }
        _ => Err("endereço".into()),
    }
}

// ── listas completas (Modland: allmods.txt; HVSC: Songlengths.md5) ──
const LISTAS: &[(&str, &[&str])] = &[
    ("modland", &["https://modland.com/allmods.zip", "https://ftp.modland.com/allmods.zip"]),
    ("hvsc", &["https://hvsc.brona.dk/HVSC/C64Music/DOCUMENTS/Songlengths.md5"]),
];
/// uma linha por música: caminho TAB tamanho TAB duração (ms)
pub fn monta_lista(a: &str, bruto: Vec<u8>) -> Result<Vec<u8>, String> {
    let mut o = Vec::with_capacity(bruto.len());
    if a == "modland" {
        let mut t = vec![];
        if bruto.starts_with(b"PK") { let mut z = zip::ZipArchive::new(std::io::Cursor::new(bruto)).map_err(|e| e.to_string())?; z.by_index(0).map_err(|e| e.to_string())?.take(512 << 20).read_to_end(&mut t).map_err(|e| e.to_string())?; } else { t = bruto; }
        for l in t.split(|c| *c == b'\n') {
            let l = l.strip_suffix(b"\r").unwrap_or(l); let n = l.iter().take_while(|c| c.is_ascii_digit()).count();
            let c = &l[n..]; let i = c.iter().take_while(|c| **c == b' ' || **c == b'\t').count(); let c = &c[i..];
            if n == 0 || c.is_empty() { continue; }
            o.extend_from_slice(c); o.push(b'\t'); o.extend_from_slice(&l[..n]); o.extend_from_slice(b"\t0\n");
        }
    } else {
        let t = texto_de(bruto); let mut c = String::new();
        for l in t.lines() {
            if let Some(x) = l.strip_prefix("; /") { c = x.trim().into(); continue; }
            if c.is_empty() || !l.contains('=') { continue; }
            let d: Vec<&str> = l.split_once('=').map(|x| x.1).unwrap_or("").split_whitespace().collect();
            let ms = if d.len() == 1 { d[0].split(['(']).next().unwrap_or("").split(':').fold(0f64, |a, p| a * 60.0 + p.parse::<f64>().unwrap_or(0.0)) * 1000.0 } else { 0.0 };
            o.extend_from_slice(format!("{}\t0\t{}\n", c, ms as u64).as_bytes()); c.clear();
        }
    }
    if o.is_empty() { Err("lista vazia".into()) } else { Ok(o) }
}
fn lista(a: &str) -> Result<Arc<Vec<u8>>, String> {
    let (id, urls) = LISTAS.iter().find(|x| x.0 == a).ok_or("acervo")?;
    let t = vez(&format!("lista-{}", id)); let _t = t.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((v, q)) = INDICES.lock().unwrap().get_or_insert_with(HashMap::new).get(id) { if q.elapsed().unwrap_or_default().as_secs() < 86400 { return Ok(v.clone()); } }
    let mut erro = String::new();
    for u in urls.iter() {
        match guardado(u, 7.0, false).and_then(|p| std::fs::read(p).map_err(|e| e.to_string())).and_then(|b| monta_lista(id, b)) {
            Ok(v) => { let v = Arc::new(v); INDICES.lock().unwrap().get_or_insert_with(HashMap::new).insert(id, (v.clone(), SystemTime::now())); return Ok(v); }
            Err(e) => erro = e,
        }
    }
    Err(erro)
}
fn campos(l: &[u8]) -> (&[u8], u64, u64) {
    let n = |b: Option<&[u8]>| b.and_then(|x| std::str::from_utf8(x).ok()).and_then(|x| x.parse().ok()).unwrap_or(0);
    let mut p = l.rsplitn(3, |c| *c == b'\t'); let d = n(p.next()); let t = n(p.next()); (p.next().unwrap_or(b""), t, d)
}
/// uma pasta da lista: {"d": [[nome, quantas músicas, bytes]], "f": [[nome, bytes, ms]]}
pub fn pasta_da_lista(v: &[u8], pasta: &str) -> serde_json::Value {
    let pre = if pasta.is_empty() { String::new() } else { format!("{}/", pasta.trim_matches('/')) }; let pre = pre.as_bytes();
    let mut d: BTreeMap<Vec<u8>, (u64, u64)> = BTreeMap::new(); let mut f = vec![];
    for l in v.split(|c| *c == b'\n') {
        if !l.starts_with(pre) || l.is_empty() { continue; }
        let (c, t, ms) = campos(l); let c = &c[pre.len().min(c.len())..];
        match c.iter().position(|x| *x == b'/') { Some(i) => { let e = d.entry(c[..i].to_vec()).or_default(); e.0 += 1; e.1 += t; } None => f.push(serde_json::json!([texto_de(c.to_vec()), t, ms])) }
    }
    serde_json::json!({"d": d.into_iter().map(|(n, (q, t))| serde_json::json!([texto_de(n), q, t])).collect::<Vec<_>>(), "f": f})
}
fn sem_acento(s: &str) -> String {
    s.to_lowercase().chars().filter_map(|c| Some(match c { 'á' | 'à' | 'ã' | 'â' | 'ä' | 'å' => 'a', 'é' | 'è' | 'ê' | 'ë' => 'e', 'í' | 'ì' | 'î' | 'ï' => 'i', 'ó' | 'ò' | 'õ' | 'ô' | 'ö' | 'ø' => 'o', 'ú' | 'ù' | 'û' | 'ü' => 'u', 'ç' => 'c', 'ñ' => 'n', _ => c })).collect()
}
/// todas as palavras no caminho, em qualquer ordem, e pelo menos uma no nome do arquivo ou da última pasta
pub fn busca_na_lista(v: &[u8], q: &str, max: usize) -> (Vec<serde_json::Value>, usize) {
    let ps: Vec<Vec<u8>> = sem_acento(q).split_whitespace().map(|x| x.as_bytes().to_vec()).collect(); if ps.is_empty() { return (vec![], 0); }
    let (mut o, mut n) = (vec![], 0); let mut m = vec![];
    for l in v.split(|c| *c == b'\n') {
        if l.is_empty() { continue; }
        let (c, t, ms) = campos(l);
        m.clear(); if c.is_ascii() { m.extend(c.iter().map(|x| x.to_ascii_lowercase())); } else { m.extend_from_slice(sem_acento(&texto_de(c.to_vec())).as_bytes()); }
        if !ps.iter().all(|p| memchr::memmem::find(&m, p).is_some()) { continue; }
        n += 1;
        let i = m.iter().rposition(|x| *x == b'/').map(|i| i + 1).unwrap_or(0);
        let k = ps.iter().filter(|p| memchr::memmem::find(&m[i..], p).is_some()).count();
        o.push((ps.len() - k, o.len(), texto_de(c.to_vec()), t, ms));
        if o.len() > max * 40 { o.sort(); o.truncate(max); }
    }
    o.sort(); o.truncate(max);
    (o.into_iter().map(|x| serde_json::json!([x.2, x.3, x.4])).collect(), n)
}

// ── comandos da interface ──
#[tauri::command(async)]
pub fn online_texto(url: String, dias: Option<f64>) -> Result<String, String> { Ok(texto_de(std::fs::read(guardado(&url, dias.unwrap_or(1.0), false)?).map_err(|e| e.to_string())?)) }
#[tauri::command(async)]
pub fn online_ler(u: String) -> Result<tauri::ipc::Response, String> { ler(&u).map(tauri::ipc::Response::new) }
#[tauri::command(async)]
pub fn online_pacote(url: String) -> Result<Vec<(String, u64)>, String> { abre_pacote(&url).map(|d| arquivos(&d)) }
#[tauri::command(async)]
pub fn online_lista(acervo: String, pasta: String) -> Result<serde_json::Value, String> { Ok(pasta_da_lista(&*lista(&acervo)?, &pasta)) }
#[tauri::command(async)]
pub fn online_buscar(acervo: String, q: String, max: usize) -> Result<serde_json::Value, String> { let (r, n) = busca_na_lista(&*lista(&acervo)?, &q, max.min(500)); Ok(serde_json::json!({"r": r, "n": n})) }
/// o que está guardado no aparelho, em bytes (apagar = limpa tudo)
#[tauri::command(async)]
pub fn online_guardado(apagar: bool) -> u64 { if apagar { let p = pasta(); let _ = std::fs::remove_dir_all(&p); let _ = std::fs::create_dir_all(&p); } soma(None) }

#[cfg(test)]
mod testes {
    use super::*;
    #[test] fn enderecos() {
        assert!(confere("https://nsf.joshw.info/a/", false).is_ok()); assert!(confere("https://maljoshw.info/", false).is_err());
        for u in ["https://192.168.0.1/a.mp3", "https://localhost/a", "https://pc.lan/a", "http://x.com/a.mp3", "https://a@modland.com:80/", "file:///etc/passwd"] { assert!(confere(u, true).is_err(), "{}", u); }
        assert!(confere("https://eta.outrosite.com/a.mp3", true).is_ok());
        assert_eq!(junta("https://a.org/x/y?z=1", "b.mp3"), "https://a.org/x/b.mp3"); assert_eq!(junta("https://a.org/x/y", "/b"), "https://a.org/b"); assert_eq!(junta("https://a.org", "b"), "https://a.org/b");
        assert_eq!(limpo("../x"), None); assert_eq!(limpo("a\\b: c.psf").unwrap(), "a/b_ c.psf"); assert_eq!(limpo("/etc/x").unwrap(), "etc/x");
    }
    #[test] fn listas() {
        let m = monta_lista("modland", b"10\tProtracker/4-Mat/Sonic Boom.mod\r\n20\tProtracker/4-Mat/coop-X/a.mod\r\n30\tAHX/Pink/green.ahx\r\n".to_vec()).unwrap();
        assert_eq!(pasta_da_lista(&m, "").to_string(), r#"{"d":[["AHX",1,30],["Protracker",2,30]],"f":[]}"#);
        assert_eq!(pasta_da_lista(&m, "Protracker/4-Mat").to_string(), r#"{"d":[["coop-X",1,20]],"f":[["Sonic Boom.mod",10,0]]}"#);
        assert_eq!(busca_na_lista(&m, "4-MAT sonic", 9).0[0].to_string(), r#"["Protracker/4-Mat/Sonic Boom.mod",10,0]"#);
        let h = monta_lista("hvsc", b"[Database]\n; /MUSICIANS/H/Hubbard_Rob/Commando.sid\nabc=3:57 1:02\n; /DEMOS/a.sid\nabd=1:02.5\n".to_vec()).unwrap();
        assert_eq!(pasta_da_lista(&h, "DEMOS").to_string(), r#"{"d":[],"f":[["a.sid",0,62500]]}"#); assert_eq!(busca_na_lista(&h, "hubbard", 9).1, 1);
    }
    #[test] fn paginas() {
        let h = r#"<a href="/game-soundtracks/album/x/01.mp3">x</a><p><a href="https://eta.vgmtreasurechest.com/s/x/abc/01.%20A.flac"><span class="songDownloadLink">flac</span></a></p><p><a href="https://eta.vgmtreasurechest.com/s/x/abc/01.%20A.mp3"><span class="songDownloadLink">mp3</span></a></p>"#;
        assert_eq!(link_de_som("https://downloads.khinsider.com/game-soundtracks/album/x/01.mp3", h).unwrap(), "https://eta.vgmtreasurechest.com/s/x/abc/01.%20A.mp3");
    }
    #[test] fn pacotes() {
        let d = std::env::temp_dir().join("rg-t-pac"); let _ = std::fs::remove_dir_all(&d);
        for f in std::env::var("RG_PACOTES").unwrap_or_default().split(':').filter(|x| !x.is_empty()) { let s = d.join(chave(f)); std::fs::create_dir_all(&s).unwrap(); extrai(Path::new(f), &s).unwrap(); println!("{} {:?}", f, arquivos(&s)); assert!(!arquivos(&s).is_empty()); }
    }
}
