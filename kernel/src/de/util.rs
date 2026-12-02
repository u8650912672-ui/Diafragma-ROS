//no lua string patterns needed ill make plain char loops
pub fn trim(s: &str) -> &str {
    let b = s.as_bytes();
    let mut a = 0;
    let mut z = b.len();
    while a < z && (b[a] == b' ' || b[a] == b'\t') { a += 1; }
    while z > a && (b[z - 1] == b' ' || b[z - 1] == b'\t') { z -= 1; }
    &s[a..z]
}

pub fn split_first(s: &str) -> (&str, &str) {
    let b = s.as_bytes();
    let mut i = 0;
    while i < b.len() && b[i] != b' ' { i += 1; }
    if i >= b.len() { return (s, ""); }
    (&s[..i], trim(&s[i + 1..]))
}

pub fn join2(out: &mut [u8], a: &str, b: &str) -> usize {
    let mut n = 0;
    for x in a.bytes() { if n < out.len() { out[n] = x; n += 1; } }
    for x in b.bytes() { if n < out.len() { out[n] = x; n += 1; } }
    n
}
