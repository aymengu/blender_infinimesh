use crate::*;

// ---------------------------------------------------------------------------------------------
// MPZ1: compact procedural-patch format
//   header | cage (u16x3 pos + i16x2 octahedral normal per vertex) | quads (zigzag varint deltas)
//   | tile->patch table (varint deltas) | per tile: f32 scale + 8-bit planar-predicted residuals
//   (zero runs collapsed). The polygon count is unbounded: only the cage and sparse detail is stored.
// ---------------------------------------------------------------------------------------------

fn zz(v: i64) -> u64 {
    ((v << 1) ^ (v >> 63)) as u64
}

fn unzz(v: u64) -> i64 {
    ((v >> 1) as i64) ^ -((v & 1) as i64)
}

fn put_var(o: &mut Vec<u8>, mut v: u64) {
    while v >= 0x80 {
        o.push((v as u8) | 0x80);
        v >>= 7;
    }
    o.push(v as u8);
}

struct Rd<'a> {
    b: &'a [u8],
    p: usize,
}

impl<'a> Rd<'a> {
    fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        let e = self.p.checked_add(n)?;
        let s = self.b.get(self.p..e)?;
        self.p = e;
        Some(s)
    }
    fn left(&self) -> usize {
        self.b.len() - self.p
    }
    fn u16(&mut self) -> Option<u16> {
        let s = self.take(2)?;
        Some(u16::from_le_bytes([s[0], s[1]]))
    }
    fn u32(&mut self) -> Option<u32> {
        let s = self.take(4)?;
        Some(u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
    }
    fn f32(&mut self) -> Option<f32> {
        Some(f32::from_bits(self.u32()?))
    }
    fn var(&mut self) -> Option<u64> {
        let mut v = 0u64;
        let mut s = 0u32;
        loop {
            let b = *self.b.get(self.p)?;
            self.p += 1;
            v |= ((b & 0x7f) as u64) << s;
            if b & 0x80 == 0 {
                return Some(v);
            }
            s += 7;
            if s > 63 {
                return None;
            }
        }
    }
}

pub(crate) fn f32_to_f16(v: f32) -> u16 {
    let b = v.to_bits();
    let sign = ((b >> 16) & 0x8000) as u16;
    let exp = ((b >> 23) & 0xff) as i32;
    let mant = b & 0x7f_ffff;
    if exp == 255 {
        return sign | 0x7c00 | if mant != 0 { 0x200 } else { 0 };
    }
    let e = exp - 127 + 15;
    if e >= 31 {
        return sign | 0x7c00;
    }
    if e <= 0 {
        if e < -10 {
            return sign;
        }
        let m = mant | 0x80_0000;
        let shift = (14 - e) as u32;
        let mut h = (m >> shift) as u16;
        if (m >> (shift - 1)) & 1 == 1 {
            h += 1;
        }
        return sign | h;
    }
    let mut h = sign | ((e as u16) << 10) | ((mant >> 13) as u16);
    if mant & 0x1000 != 0 {
        h = h.wrapping_add(1);
    }
    h
}

pub(crate) fn oct_enc(n: Vec3) -> [i16; 2] {
    let l = n.x.abs() + n.y.abs() + n.z.abs();
    if l < 1e-20 {
        return [0, 0];
    }
    let a = n / l;
    let (mut x, mut y) = (a.x, a.y);
    if a.z < 0.0 {
        let ox = (1.0 - y.abs()) * if x >= 0.0 { 1.0 } else { -1.0 };
        let oy = (1.0 - x.abs()) * if y >= 0.0 { 1.0 } else { -1.0 };
        x = ox;
        y = oy;
    }
    [
        (x * 32767.0).round().clamp(-32767.0, 32767.0) as i16,
        (y * 32767.0).round().clamp(-32767.0, 32767.0) as i16,
    ]
}

pub(crate) fn oct_dec(ex: f32, ey: f32) -> Vec3 {
    let mut x = ex;
    let mut y = ey;
    let z = 1.0 - x.abs() - y.abs();
    if z < 0.0 {
        let ox = (1.0 - y.abs()) * if x >= 0.0 { 1.0 } else { -1.0 };
        let oy = (1.0 - x.abs()) * if y >= 0.0 { 1.0 } else { -1.0 };
        x = ox;
        y = oy;
    }
    let n = Vec3::new(x, y, z).normalize_or_zero();
    if n == Vec3::ZERO {
        Vec3::Y
    } else {
        n
    }
}

pub(crate) fn mpz_pred(q: &[i32], x: usize, y: usize, s: usize) -> i32 {
    let i = y * s + x;
    if x > 0 && y > 0 {
        (q[i - 1] + q[i - s] - q[i - s - 1]).clamp(-127, 127)
    } else if x > 0 {
        q[i - 1]
    } else if y > 0 {
        q[i - s]
    } else {
        0
    }
}

pub(crate) fn mpz_encode(
    pos: &[Vec3],
    nrm: &[Vec3],
    quads: &[[u32; 4]],
    page: &[u32],
    n: u32,
    d: u32,
    disp: &[u8],
    noise: bool,
) -> Vec<u8> {
    let mut o: Vec<u8> = Vec::new();
    o.extend_from_slice(b"MPZ1");
    for v in [quads.len() as u32, pos.len() as u32, n, d, noise as u32] {
        o.extend_from_slice(&v.to_le_bytes());
    }
    let mut mn = Vec3::splat(f32::MAX);
    let mut mx = Vec3::splat(f32::MIN);
    for p in pos {
        mn = mn.min(*p);
        mx = mx.max(*p);
    }
    if pos.is_empty() {
        mn = Vec3::ZERO;
        mx = Vec3::ZERO;
    }
    let ext = (mx - mn).max(Vec3::splat(1e-12));
    for v in [mn.x, mn.y, mn.z, ext.x, ext.y, ext.z] {
        o.extend_from_slice(&v.to_le_bytes());
    }
    for i in 0..pos.len() {
        let q = (pos[i] - mn) / ext;
        for c in [q.x, q.y, q.z] {
            let v = (c * 65535.0).round().clamp(0.0, 65535.0) as u16;
            o.extend_from_slice(&v.to_le_bytes());
        }
        for c in oct_enc(nrm[i]) {
            o.extend_from_slice(&c.to_le_bytes());
        }
    }
    let mut prev = 0i64;
    for q in quads {
        for &i in q {
            put_var(&mut o, zz(i as i64 - prev));
            prev = i as i64;
        }
    }
    let mut pids = vec![0u32; n as usize];
    for (pid, &t) in page.iter().enumerate() {
        if t != NO_TILE && (t as usize) < pids.len() {
            pids[t as usize] = pid as u32;
        }
    }
    let mut pp = 0i64;
    for &p in &pids {
        put_var(&mut o, zz(p as i64 - pp));
        pp = p as i64;
    }
    let s = d as usize + 1;
    let texels = s * s;
    let tw = ((texels + 1) & !1) * 2;
    for t in 0..n as usize {
        let base = t * tw;
        let hv = |i: usize| -> f32 {
            let k = base + i * 2;
            if k + 1 >= disp.len() {
                0.0
            } else {
                f16_to_f32(u16::from_le_bytes([disp[k], disp[k + 1]]))
            }
        };
        let mut mxa = 0.0f32;
        for i in 0..texels {
            let a = hv(i).abs();
            if a > mxa {
                mxa = a;
            }
        }
        if !(mxa > 0.0) {
            o.extend_from_slice(&0.0f32.to_le_bytes());
            o.extend_from_slice(&0u32.to_le_bytes());
            continue;
        }
        let q: Vec<i32> = (0..texels).map(|i| (hv(i) / mxa * 127.0).round().clamp(-127.0, 127.0) as i32).collect();
        let mut pay: Vec<u8> = Vec::new();
        let mut run = 0u64;
        for i in 0..texels {
            let r = q[i] - mpz_pred(&q, i % s, i / s, s);
            if r == 0 {
                run += 1;
            } else {
                if run > 0 {
                    pay.push(0);
                    put_var(&mut pay, run);
                    run = 0;
                }
                put_var(&mut pay, zz(r as i64));
            }
        }
        if run > 0 {
            pay.push(0);
            put_var(&mut pay, run);
        }
        o.extend_from_slice(&mxa.to_le_bytes());
        o.extend_from_slice(&(pay.len() as u32).to_le_bytes());
        o.extend_from_slice(&pay);
    }
    o
}

pub(crate) struct MpzData {
    pub(crate) mesh: Mesh,
    pub(crate) page: Vec<u32>,
    pub(crate) n: u32,
    pub(crate) d: u32,
    pub(crate) disp: Vec<u8>,
    pub(crate) tile_max: Vec<f32>,
    pub(crate) noise: bool,
}

pub(crate) fn mpz_decode(b: &[u8]) -> Option<MpzData> {
    let mut r = Rd { b, p: 0 };
    if r.take(4)? != &b"MPZ1"[..] {
        return None;
    }
    let pc = r.u32()? as usize;
    let vc = r.u32()? as usize;
    let n = r.u32()? as usize;
    let d = r.u32()? as usize;
    let flags = r.u32()?;
    if d == 0 || d > 1024 || n > pc || pc > (1 << 28) || vc > (1 << 28) {
        return None;
    }
    let mut f = [0f32; 6];
    for v in f.iter_mut() {
        *v = r.f32()?;
    }
    if r.left() < vc * 10 {
        return None;
    }
    let mn = Vec3::new(f[0], f[1], f[2]);
    let ext = Vec3::new(f[3], f[4], f[5]);
    let mut pos: Vec<Vec3> = Vec::with_capacity(vc);
    let mut nrm: Vec<Vec3> = Vec::with_capacity(vc);
    for _ in 0..vc {
        let x = r.u16()? as f32 / 65535.0;
        let y = r.u16()? as f32 / 65535.0;
        let z = r.u16()? as f32 / 65535.0;
        pos.push(mn + Vec3::new(x, y, z) * ext);
        let ox = r.u16()? as i16 as f32 / 32767.0;
        let oy = r.u16()? as i16 as f32 / 32767.0;
        nrm.push(oct_dec(ox, oy));
    }
    if r.left() < pc * 4 {
        return None;
    }
    let mut quads: Vec<[u32; 4]> = Vec::with_capacity(pc);
    let mut prev = 0i64;
    for _ in 0..pc {
        let mut q = [0u32; 4];
        for k in 0..4 {
            let v = prev + unzz(r.var()?);
            if v < 0 || v >= vc as i64 {
                return None;
            }
            q[k] = v as u32;
            prev = v;
        }
        quads.push(q);
    }
    let mut page = vec![NO_TILE; pc];
    let mut pp = 0i64;
    for t in 0..n {
        pp += unzz(r.var()?);
        if pp < 0 || pp >= pc as i64 {
            return None;
        }
        page[pp as usize] = t as u32;
    }
    let s = d + 1;
    let texels = s * s;
    let tw = ((texels + 1) & !1) * 2;
    if (n as u64) * (tw as u64) > (1u64 << 32) {
        return None;
    }
    let mut disp = vec![0u8; n * tw];
    let mut tile_max = vec![0.0f32; n];
    for t in 0..n {
        let scale = r.f32()?;
        let len = r.u32()? as usize;
        let pay = r.take(len)?;
        if len == 0 {
            continue;
        }
        let mut pr = Rd { b: pay, p: 0 };
        let mut q = vec![0i32; texels];
        let mut i = 0usize;
        while i < texels {
            let v = pr.var()?;
            if v == 0 {
                let run = pr.var()? as usize;
                if run == 0 || i + run > texels {
                    return None;
                }
                for _ in 0..run {
                    q[i] = mpz_pred(&q, i % s, i / s, s);
                    i += 1;
                }
            } else {
                q[i] = (mpz_pred(&q, i % s, i / s, s) + unzz(v) as i32).clamp(-127, 127);
                i += 1;
            }
        }
        let mut qm = 0i32;
        for i in 0..texels {
            qm = qm.max(q[i].abs());
            let h = f32_to_f16(q[i] as f32 / 127.0 * scale);
            let k = t * tw + i * 2;
            disp[k] = (h & 0xff) as u8;
            disp[k + 1] = (h >> 8) as u8;
        }
        tile_max[t] = scale * qm as f32 / 127.0;
    }
    Some(MpzData {
        mesh: Mesh { pos, nrm, quads },
        page,
        n: n as u32,
        d: d as u32,
        disp,
        tile_max,
        noise: flags & 1 != 0,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn f16_to_f32(h: u16) -> f32 {
        let s = if h & 0x8000 != 0 { -1.0 } else { 1.0 };
        let e = ((h >> 10) & 31) as i32;
        let m = (h & 0x3ff) as f32;
        match e {
            0 => s * m * 2f32.powi(-24),
            31 => if m == 0.0 { s * f32::INFINITY } else { f32::NAN },
            _ => s * (1.0 + m / 1024.0) * 2f32.powi(e - 15),
        }
    }

    #[test]
    fn f16_exact_values() {
        assert_eq!(f32_to_f16(0.0), 0x0000);
        assert_eq!(f32_to_f16(1.0), 0x3c00);
        assert_eq!(f32_to_f16(-2.0), 0xc000);
        assert_eq!(f32_to_f16(0.5), 0x3800);
        assert_eq!(f32_to_f16(65504.0), 0x7bff);
    }

    #[test]
    fn f16_overflow_underflow_and_specials() {
        assert_eq!(f32_to_f16(1e9), 0x7c00);
        assert_eq!(f32_to_f16(-1e9), 0xfc00);
        assert_eq!(f32_to_f16(f32::INFINITY), 0x7c00);
        assert_eq!(f32_to_f16(1e-12), 0x0000);
        assert_eq!(f32_to_f16(-1e-12), 0x8000);
        assert_eq!(f32_to_f16(f32::NAN) & 0x7c00, 0x7c00);
        assert_ne!(f32_to_f16(f32::NAN) & 0x03ff, 0);
    }

    #[test]
    fn f16_round_trip_error_is_small() {
        for v in [0.1f32, -0.37, 3.14159, 100.5, -1234.5, 0.0009] {
            let r = f16_to_f32(f32_to_f16(v));
            assert!((r - v).abs() <= v.abs() * 1.0e-3 + 1e-6, "{v} -> {r}");
        }
    }

    #[test]
    fn oct_round_trip_axes_and_diagonals() {
        let dirs = [
            Vec3::X, -Vec3::X, Vec3::Y, -Vec3::Y, Vec3::Z, -Vec3::Z,
            Vec3::new(1.0, 1.0, 1.0).normalize(),
            Vec3::new(-1.0, 2.0, -3.0).normalize(),
            Vec3::new(0.3, -0.9, -0.1).normalize(),
        ];
        for n in dirs {
            let e = oct_enc(n);
            let d = oct_dec(e[0] as f32 / 32767.0, e[1] as f32 / 32767.0);
            assert!((d - n).length() < 1e-3, "{n:?} -> {d:?}");
        }
    }

    #[test]
    fn oct_zero_vector_is_safe() {
        assert_eq!(oct_enc(Vec3::ZERO), [0, 0]);
        assert_eq!(oct_dec(0.0, 0.0), Vec3::Z);
    }

    #[test]
    fn zigzag_and_varint_round_trip() {
        for v in [0i64, 1, -1, 63, -64, 64, 1 << 40, -(1 << 40), i64::MAX, i64::MIN] {
            assert_eq!(unzz(zz(v)), v);
            let mut o = Vec::new();
            put_var(&mut o, zz(v));
            let mut r = Rd { b: &o, p: 0 };
            assert_eq!(r.var().map(|u| unzz(u)), Some(v));
            assert_eq!(r.left(), 0);
        }
        assert_eq!(zz(0), 0);
        assert_eq!(zz(-1), 1);
        assert_eq!(zz(1), 2);
    }

    #[test]
    fn reader_rejects_truncated_input() {
        let mut r = Rd { b: &[0x80], p: 0 };
        assert_eq!(r.var(), None);
        let mut r = Rd { b: &[1, 2, 3], p: 0 };
        assert_eq!(r.u32(), None);
        assert_eq!(Rd { b: &[1, 0], p: 0 }.u16(), Some(1));
    }
}
