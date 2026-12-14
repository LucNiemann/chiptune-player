// gzip (.vgz): tira o cabeçalho do gzip e descomprime o começo (só para ler o cabeçalho do VGM)
pub fn inflar_inicio(d: &[u8], max: usize) -> Option<Vec<u8>> {
    if d.len() < 18 || d[0] != 0x1f || d[1] != 0x8b || d[2] != 8 { return None; }
    let fl = d[3];
    let mut i = 10usize;
    if fl & 4 != 0 { if i + 2 > d.len() { return None; } let x = u16::from_le_bytes([d[i], d[i + 1]]) as usize; i += 2 + x; }
    if fl & 8 != 0 { while i < d.len() && d[i] != 0 { i += 1; } i += 1; }
    if fl & 16 != 0 { while i < d.len() && d[i] != 0 { i += 1; } i += 1; }
    if fl & 2 != 0 { i += 2; }
    if i >= d.len() { return None; }
    // com limite: o resto do arquivo não interessa (o erro de "passou do limite" traz o que já saiu)
    let mut v = match miniz_oxide::inflate::decompress_to_vec_with_limit(&d[i..], max) { Ok(v) => v, Err(e) => e.output };
    v.truncate(max);
    if v.is_empty() { None } else { Some(v) }
}
