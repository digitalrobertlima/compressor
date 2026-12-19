// Prova de conceito: "desinfla" todos os streams zlib de um PDF guardando as
// correções do preflate, para reconstruir o arquivo IDÊNTICO byte a byte.
// Uso: pftest pack entrada.pdf saida.cpx | pftest unpack entrada.cpx saida.pdf
use preflate_rs::{preflate_whole_deflate_stream, recreate_whole_deflate_stream, PreflateConfig};
use std::fs;

fn adler32(d: &[u8]) -> u32 {
    let (mut a, mut b) = (1u32, 0u32);
    for &x in d { a = (a + x as u32) % 65521; b = (b + a) % 65521; }
    (b << 16) | a
}
fn put(v: &mut Vec<u8>, n: usize) { v.extend_from_slice(&(n as u32).to_le_bytes()); }
fn get(d: &[u8], p: &mut usize) -> usize { let n = u32::from_le_bytes(d[*p..*p+4].try_into().unwrap()) as usize; *p += 4; n }

fn find(h: &[u8], n: &[u8], from: usize) -> Option<usize> {
    h[from..].windows(n.len()).position(|w| w == n).map(|i| i + from)
}

fn pack(raw: &[u8]) -> Vec<u8> {
    let cfg = PreflateConfig::default();
    let mut skel = Vec::new();
    let mut plains = Vec::new();
    let mut corrs = Vec::new();
    let mut index = Vec::new(); // por stream: pos_no_esqueleto, cabecalho(2), plain_len, corr_len, adler_ok
    let mut count = 0usize;
    let mut cur = 0usize;
    let mut search = 0usize;
    while let Some(k) = find(raw, b"stream", search) {
        let mut s = k + 6;
        if raw.get(s) == Some(&b'\r') { s += 1; }
        if raw.get(s) != Some(&b'\n') { search = k + 6; continue; }
        s += 1;
        let e = match find(raw, b"endstream", s) { Some(e) => e, None => break };
        let mut body_end = e;
        while body_end > s && (raw[body_end - 1] == b'\n' || raw[body_end - 1] == b'\r') { body_end -= 1; }
        let body = &raw[s..body_end];
        search = e + 9;
        if body.len() < 6 || body[0] != 0x78 { continue; }
        let deflate = &body[2..body.len() - 4];
        let res = preflate_whole_deflate_stream(deflate, &cfg);
        let (r, plain) = match res { Ok(x) => x, Err(_) => continue };
        if r.compressed_size != deflate.len() { continue; }
        let text = plain.text().to_vec();
        let adler_ok = adler32(&text).to_be_bytes() == body[body.len() - 4..];
        // copia o trecho do PDF ate o inicio do stream para o esqueleto
        skel.extend_from_slice(&raw[cur..s]);
        cur = body_end;
        put(&mut index, skel.len());
        index.extend_from_slice(&body[0..2]);
        put(&mut index, text.len());
        put(&mut index, r.corrections.len());
        index.push(adler_ok as u8);
        if !adler_ok { index.extend_from_slice(&body[body.len() - 4..]); }
        plains.extend_from_slice(&text);
        corrs.extend_from_slice(&r.corrections);
        count += 1;
    }
    skel.extend_from_slice(&raw[cur..]);
    eprintln!("streams desinflados: {count} | texto puro: {} B | correcoes: {} B | esqueleto: {} B",
              plains.len(), corrs.len(), skel.len());
    let mut out = b"CPX1".to_vec();
    put(&mut out, count);
    put(&mut out, index.len()); out.extend_from_slice(&index);
    put(&mut out, skel.len()); out.extend_from_slice(&skel);
    put(&mut out, corrs.len()); out.extend_from_slice(&corrs);
    out.extend_from_slice(&plains);
    out
}

fn unpack(d: &[u8]) -> Vec<u8> {
    assert_eq!(&d[0..4], b"CPX1");
    let mut p = 4;
    let count = get(d, &mut p);
    let il = get(d, &mut p); let index = &d[p..p + il]; p += il;
    let sl = get(d, &mut p); let skel = &d[p..p + sl]; p += sl;
    let cl = get(d, &mut p); let corrs = &d[p..p + cl]; p += cl;
    let plains = &d[p..];
    let (mut ip, mut pp, mut cp, mut sp) = (0usize, 0usize, 0usize, 0usize);
    let mut out = Vec::new();
    for _ in 0..count {
        let pos = get(index, &mut ip);
        let hdr = &index[ip..ip + 2]; ip += 2;
        let plen = get(index, &mut ip);
        let clen = get(index, &mut ip);
        let adler_ok = index[ip] == 1; ip += 1;
        let text = &plains[pp..pp + plen]; pp += plen;
        let corr = &corrs[cp..cp + clen]; cp += clen;
        out.extend_from_slice(&skel[sp..pos]); sp = pos;
        out.extend_from_slice(hdr);
        out.extend_from_slice(&recreate_whole_deflate_stream(text, corr).expect("falha ao recriar"));
        if adler_ok { out.extend_from_slice(&adler32(text).to_be_bytes()); }
        else { out.extend_from_slice(&index[ip..ip + 4]); ip += 4; }
    }
    out.extend_from_slice(&skel[sp..]);
    out
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let input = fs::read(&a[2]).expect("ler entrada");
    let out = match a[1].as_str() { "pack" => pack(&input), "unpack" => unpack(&input), _ => panic!("pack|unpack") };
    fs::write(&a[3], out).expect("gravar saida");
}
