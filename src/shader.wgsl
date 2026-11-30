@group(0) @binding(0) var<uniform> u: U;

fn eval_pos_u(pid: u32, uv: vec2<f32>) -> vec3<f32> {
  return eval_pos_b(pid, uv, u.cfg4.x);
}
@group(0) @binding(1) var<storage, read> verts: array<vec4<f32>>;
@group(0) @binding(2) var<storage, read> quads: array<u32>;
@group(0) @binding(3) var<storage, read> disp: array<u32>;
@group(0) @binding(4) var<storage, read> lists: array<vec4<u32>>;
@group(0) @binding(5) var<storage, read> ptable: array<u32>;

struct LevelU {
  level: u32,
  a: u32,
  b: u32,
  c: u32,
};
@group(1) @binding(0) var<uniform> lv: LevelU;

struct VOut {
  @builtin(position) pos: vec4<f32>,
  @location(0) world: vec3<f32>,
  @location(1) @interpolate(flat) lodc: f32,
  @location(2) nrm: vec3<f32>,
  @location(3) @interpolate(flat) pk0: u32,
  @location(4) @interpolate(flat) pk1: u32,
  @location(5) @interpolate(flat) pk2: u32,
  @location(6) uvt: vec2<f32>,
};

fn noise_d(p: vec3<f32>) -> f32 {
  let a = sin(p.x * 7.0 + sin(p.y * 5.0)) * sin(p.y * 6.0 + sin(p.z * 4.0)) * sin(p.z * 8.0 + sin(p.x * 3.0));
  let b = sin(p.x * 23.0) * sin(p.y * 29.0) * sin(p.z * 31.0);
  return a * 0.6 + b * 0.25;
}

fn dh(gi: u32) -> f32 {
  let uu = unpack2x16float(disp[gi >> 1u]);
  return select(uu.x, uu.y, (gi & 1u) == 1u);
}


fn dtex(b: u32, x: i32, y: i32, d: i32) -> f32 {
  let cx = u32(clamp(x, 0, d));
  let cy = u32(clamp(y, 0, d));
  return dh(b + cy * (u32(d) + 1u) + cx);
}

fn cr4(p0: f32, p1: f32, p2: f32, p3: f32, t: f32) -> f32 {
  return p1 + 0.5 * t * (p2 - p0 + t * (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3 + t * (3.0 * (p1 - p2) + p3 - p0)));
}

fn crow(b: u32, xi: i32, y: i32, d: i32, t: f32) -> f32 {
  return cr4(dtex(b, xi - 1, y, d), dtex(b, xi, y, d), dtex(b, xi + 1, y, d), dtex(b, xi + 2, y, d), t);
}


fn disp_at(pid: u32, uv: vec2<f32>) -> f32 {
  let tile = ptable[pid];
  if (tile == 0xFFFFFFFFu) {
    return 0.0;
  }
  return disp_tile(tile, patch_s(pid), uv);
}

fn disp_tile(tile: u32, sc: f32, uv: vec2<f32>) -> f32 {
  let d = u32(u.cfg0.z);
  let s = d + 1u;
  let fx = uv.x * f32(d);
  let fy = uv.y * f32(d);
  let x0 = min(u32(fx), d - 1u);
  let y0 = min(u32(fy), d - 1u);
  let tx = fx - f32(x0);
  let ty = fy - f32(y0);
  let b = tile * ((s * s + 1u) & ~1u);
  let di = i32(d);
  let xi = i32(x0);
  let yi = i32(y0);
  return cr4(crow(b, xi, yi - 1, di, tx), crow(b, xi, yi, di, tx), crow(b, xi, yi + 1, di, tx), crow(b, xi, yi + 2, di, tx), ty) * sc;
}

fn snap(i: u32, l: u32, e: u32) -> u32 {
  let s = l - e;
  return (i >> s) << s;
}

fn heat(t: f32) -> vec3<f32> {
  return clamp(
    vec3<f32>(1.5 - abs(4.0 * t - 3.0), 1.5 - abs(4.0 * t - 2.0), 1.5 - abs(4.0 * t - 1.0)),
    vec3<f32>(0.0),
    vec3<f32>(1.0)
  );
}

fn surf(pid: u32, uv: vec2<f32>) -> vec3<f32> {
  let pos = eval_pos_u(pid, uv);
  let n = eval_nrm(pid, uv);
  var dd = disp_at(pid, uv);
  if (u.cfg1.x > 0.5) {
    dd = dd + u.cfg1.y * noise_d(pos);
  }
  return pos + n * dd;
}


fn unit_safe(v: vec3<f32>) -> vec3<f32> {
  let m = max(abs(v.x), max(abs(v.y), abs(v.z)));
  if (m < 1e-38) {
    return vec3<f32>(0.0);
  }
  return v / m;
}


fn tang(pid: u32, tile: u32, sc: f32, a: vec2<f32>, b: vec2<f32>) -> vec3<f32> {
  let pa = eval_pos_u(pid, a);
  let pb = eval_pos_u(pid, b);
  var da = 0.0;
  var db = 0.0;
  if (tile != 0xFFFFFFFFu) {
    da = disp_tile(tile, sc, a);
    db = disp_tile(tile, sc, b);
  }
  if (u.cfg1.x > 0.5) {
    da = da + u.cfg1.y * noise_d(pa);
    db = db + u.cfg1.y * noise_d(pb);
  }
  return (pa - pb) + (eval_nrm(pid, a) * da - eval_nrm(pid, b) * db);
}


fn cr4d(p0: f32, p1: f32, p2: f32, p3: f32, t: f32) -> f32 {
  return 0.5 * (p2 - p0 + t * (2.0 * (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) + t * 3.0 * (3.0 * (p1 - p2) + p3 - p0)));
}

// (value, d/du, d/dv) of disp_tile from ONE 4x4 footprint (16 taps), scaled by sc. CPU mirror: src/disp_ref.rs disp_grad.
fn disp_grad(tile: u32, sc: f32, uv: vec2<f32>) -> vec3<f32> {
  let d = u32(u.cfg0.z);
  let s = d + 1u;
  let fx = uv.x * f32(d);
  let fy = uv.y * f32(d);
  let x0 = min(u32(fx), d - 1u);
  let y0 = min(u32(fy), d - 1u);
  let tx = fx - f32(x0);
  let ty = fy - f32(y0);
  let b = tile * ((s * s + 1u) & ~1u);
  let di = i32(d);
  let xi = i32(x0);
  let yi = i32(y0);
  var rv = vec4<f32>(0.0);
  var rd = vec4<f32>(0.0);
  for (var k = 0; k < 4; k = k + 1) {
    let y = yi - 1 + k;
    let a = dtex(b, xi - 1, y, di);
    let c = dtex(b, xi, y, di);
    let e = dtex(b, xi + 1, y, di);
    let g = dtex(b, xi + 2, y, di);
    rv[k] = cr4(a, c, e, g, tx);
    rd[k] = cr4d(a, c, e, g, tx);
  }
  let df = f32(d);
  return vec3<f32>(cr4(rv.x, rv.y, rv.z, rv.w, ty), cr4(rd.x, rd.y, rd.z, rd.w, ty) * df, cr4d(rv.x, rv.y, rv.z, rv.w, ty) * df) * sc;
}

// Tangent along one uv axis with the displacement derivative taken from `g` (no extra texel taps).
fn tang_g(pid: u32, a: vec2<f32>, b: vec2<f32>, dd: f32, dgrad: f32, n0: vec3<f32>) -> vec3<f32> {
  let pa = eval_pos_u(pid, a);
  let pb = eval_pos_u(pid, b);
  var dn = 0.0;
  if (u.cfg1.x > 0.5) {
    dn = u.cfg1.y * (noise_d(pa) - noise_d(pb));
  }
  let span = (a.x - b.x) + (a.y - b.y);
  return (pa - pb) + (eval_nrm(pid, a) - eval_nrm(pid, b)) * dd + n0 * (dgrad * span + dn);
}

// Default path: level from the per-level uniform (dynamic offset), slot = instance index.
@vertex
fn vs(@builtin(vertex_index) vi: u32, @builtin(instance_index) ii: u32) -> VOut {
  return vs_core(vi, lv.level, ii);
}

// Multi-draw path (not wired up yet): one draw covers all levels, instance_index = level * list_capacity + slot
// (first_instance = level * cap in the indirect args). Level uniform `lv.a` (display flag) is still read.
@vertex
fn vs_mi(@builtin(vertex_index) vi: u32, @builtin(instance_index) ii: u32) -> VOut {
  let cap = u32(u.cfg3.x);
  return vs_core(vi, ii / cap, ii % cap);
}

fn vs_core(vi: u32, l: u32, ii: u32) -> VOut {
  let r = 1u << l;
  let pc = u32(u.cfg0.w);
  let inst = lists[l * u32(u.cfg3.x) + ii];
  let nd = (inst.y >> 16u) & 63u;
  let xh = inst.x >> 26u;
  let ntx = f32(inst.z) + f32(((inst.y >> 22u) & 31u) | ((xh & 7u) << 5u)) * 4294967296.0;
  let nty = f32(inst.w) + f32((inst.y >> 27u) | ((xh >> 3u) << 5u)) * 4294967296.0;
  let kk = exp2(f32(nd));
  let pid = inst.x & 0x3FFFFFFu;
  let tile = ptable[pid];
  var sc = 0.0;
  if (tile != 0xFFFFFFFFu) {
    sc = patch_s(pid);
  }
  let el = inst.y;
  let e0 = el & 15u;
  let e1 = (el >> 4u) & 15u;
  let e2 = (el >> 8u) & 15u;
  let e3 = (el >> 12u) & 15u;

  var ogi = vi % (r + 1u);
  var ogj = vi / (r + 1u);
  if (lv.a == 1u) {
    let q = vi / 6u;
    let k = vi % 6u;
    ogi = q % r + u32(k == 1u || k == 2u || k == 4u);
    ogj = q / r + u32(k == 2u || k == 4u || k == 5u);
  }
  var gi = ogi;
  var gj = ogj;
  if (ogj == 0u) { gi = snap(ogi, l, e0); }
  if (ogj == r) { gi = snap(ogi, l, e2); }
  if (ogi == 0u) { gj = snap(ogj, l, e3); }
  if (ogi == r) { gj = snap(ogj, l, e1); }

  let uvt = vec2<f32>(f32(gi), f32(gj)) / f32(r);
  let uv = vec2<f32>(ntx, nty) / kk + uvt / kk;
  let pos = eval_pos_u(pid, uv);
  let n = eval_nrm(pid, uv);
  var dd = 0.0;
  var g = vec3<f32>(0.0);
  let one = u.cfg4.y > 0.5;
  if (tile != 0xFFFFFFFFu) {
    if (one) {
      g = disp_grad(tile, sc, uv);
      dd = g.x;
    } else {
      dd = disp_tile(tile, sc, uv);
    }
  }
  if (u.cfg1.x > 0.5) {
    dd = dd + u.cfg1.y * noise_d(pos);
  }
  let p = pos + n * dd;
  let eps = 3.0 / f32(u32(u.cfg0.z));
  let ua = vec2<f32>(min(uv.x + eps, 1.0), uv.y);
  let ub = vec2<f32>(max(uv.x - eps, 0.0), uv.y);
  let va = vec2<f32>(uv.x, min(uv.y + eps, 1.0));
  let vb = vec2<f32>(uv.x, max(uv.y - eps, 0.0));
  var tu: vec3<f32>;
  var tv: vec3<f32>;
  if (one) {
    tu = unit_safe(tang_g(pid, ua, ub, dd, g.y, n));
    tv = unit_safe(tang_g(pid, va, vb, dd, g.z, n));
  } else {
    tu = unit_safe(tang(pid, tile, sc, ua, ub));
    tv = unit_safe(tang(pid, tile, sc, va, vb));
  }
  let cr = cross(tu, tv);
  let gnrm = select(n, cr * inverseSqrt(max(dot(cr, cr), 1e-30)), dot(cr, cr) > 1e-30);

  var o: VOut;
  o.world = p;
  o.pos = u.view_proj * vec4<f32>(p, 1.0);
  o.lodc = f32(l);
  o.nrm = gnrm;
  // Pick record words (see PickId::pack in main.rs): pid | level << 26, tile x, tile y (24 bits each).
  o.pk0 = pid | (l << 26u);
  o.pk1 = inst.z & 0xFFFFFFu;
  o.pk2 = inst.w & 0xFFFFFFu;
  o.uvt = uvt;
  return o;
}

@fragment
fn fs(inp: VOut) -> @location(0) vec4<f32> {
  var n = normalize(inp.nrm + vec3<f32>(1e-12));
  let v = normalize(u.cam.xyz - inp.world);
  if (dot(n, v) < 0.0) { n = -n; }
  let rt = normalize(cross(vec3<f32>(0.0, 1.0, 0.0), v) + vec3<f32>(1e-9, 0.0, 0.0));
  let key = normalize(v * 0.8 + vec3<f32>(0.0, 0.9, 0.0) - rt * 0.6);
  let fill = normalize(v * 0.4 + rt * 0.8 - vec3<f32>(0.0, 0.3, 0.0));
  let diff = max(dot(n, key), 0.0) * 0.8 + max(dot(n, fill), 0.0) * 0.25 + 0.12;
  let h = normalize(key + v);
  let spec = pow(max(dot(n, h), 0.0), 24.0) * 0.1 + pow(1.0 - max(dot(n, v), 0.0), 3.0) * 0.035;
  var base = vec3<f32>(0.13, 0.13, 0.137);
  let mode = u.cfg2.x;
  if (mode > 0.5) {
    base = heat(inp.lodc / 8.0);
  }
  if (mode > 1.5) {
    return vec4<f32>(heat(inp.lodc / 8.0), 1.0);
  }
  return vec4<f32>(base * diff + vec3<f32>(spec), 1.0);
}

// Id pass: writes [pid | level << 26, tx, ty, u8 | v8 << 8] to an Rgba32Uint target (PICK_NONE = w0 all ones is the clear
// value, set by the pass). Not wired to a pipeline yet.
@fragment
fn fs_pick(inp: VOut) -> @location(0) vec4<u32> {
  let q = vec2<u32>(clamp(inp.uvt, vec2<f32>(0.0), vec2<f32>(1.0)) * 255.0 + vec2<f32>(0.5));
  return vec4<u32>(inp.pk0, inp.pk1, inp.pk2, q.x | (q.y << 8u));
}
