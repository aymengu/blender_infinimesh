use glam::Vec3;

use crate::{PBGpu, PatchCpu};

pub(crate) struct MeshRef<'a> {
    pub(crate) pos: &'a [Vec3],
    pub(crate) nrm: &'a [Vec3],
    pub(crate) quads: &'a [[u32; 4]],
}

pub(crate) fn build_bounds(m: MeshRef) -> (Vec<PBGpu>, Vec<PatchCpu>) {
    let mut gpu = Vec::with_capacity(m.quads.len());
    let mut cpu = Vec::with_capacity(m.quads.len());
    for q in m.quads.iter() {
        let p = [
            m.pos[q[0] as usize],
            m.pos[q[1] as usize],
            m.pos[q[2] as usize],
            m.pos[q[3] as usize],
        ];
        let n = [
            m.nrm[q[0] as usize],
            m.nrm[q[1] as usize],
            m.nrm[q[2] as usize],
            m.nrm[q[3] as usize],
        ];
        let c = (p[0] + p[1] + p[2] + p[3]) * 0.25;
        let mut rad = 0.0f32;
        for k in 0..4 {
            rad = rad.max((p[k] - c).length());
        }
        rad = rad * 1.25 + 1e-30;
        let gn = (p[2] - p[0]).cross(p[3] - p[1]).normalize_or_zero();
        let axis = (n[0] + n[1] + n[2] + n[3] + gn).normalize_or_zero();
        let mut sinc = 1.0f32;
        if axis != Vec3::ZERO {
            let mut mind = 1.0f32;
            for v in [n[0], n[1], n[2], n[3], gn] {
                if v != Vec3::ZERO {
                    mind = mind.min(axis.dot(v));
                }
            }
            if mind > 0.0 {
                sinc = (1.0 - mind * mind).max(0.0).sqrt();
            }
        }
        gpu.push(PBGpu { c: [c.x, c.y, c.z, rad], cone: [axis.x, axis.y, axis.z, sinc] });
        cpu.push(PatchCpu { center: c, radius: rad });
    }
    (gpu, cpu)
}



pub(crate) struct PatchGrid {
    origin: Vec3,
    cell: f32,
    dim: [i32; 3],
    cells: Vec<Vec<u32>>,
    max_r: f32,
    pub(crate) avg_r: f32,
}

impl PatchGrid {
    pub(crate) fn build(pb: &[PatchCpu]) -> Self {
        let mut mn = Vec3::splat(f32::MAX);
        let mut mx = Vec3::splat(f32::MIN);
        let mut max_r = 0.0f32;
        let mut sum_r = 0.0f64;
        for p in pb {
            mn = mn.min(p.center);
            mx = mx.max(p.center);
            max_r = max_r.max(p.radius);
            sum_r += p.radius as f64;
        }
        if pb.is_empty() {
            mn = Vec3::ZERO;
            mx = Vec3::ZERO;
        }
        let ext = (mx - mn).max_element().max(1e-6);
        let n = ((pb.len() as f32 / 4.0).cbrt().ceil() as i32).clamp(1, 128);
        let cell = ext / n as f32 + 1e-6;
        let d = ((mx - mn) / cell).floor();
        let dim = [d.x as i32 + 1, d.y as i32 + 1, d.z as i32 + 1];
        let mut cells: Vec<Vec<u32>> = vec![Vec::new(); (dim[0] * dim[1] * dim[2]) as usize];
        for (i, p) in pb.iter().enumerate() {
            let c = ((p.center - mn) / cell).floor();
            let x = (c.x as i32).clamp(0, dim[0] - 1);
            let y = (c.y as i32).clamp(0, dim[1] - 1);
            let z = (c.z as i32).clamp(0, dim[2] - 1);
            cells[((z * dim[1] + y) * dim[0] + x) as usize].push(i as u32);
        }
        Self { origin: mn, cell, dim, cells, max_r, avg_r: (sum_r / pb.len().max(1) as f64) as f32 }
    }

    pub(crate) fn query(&self, pb: &[PatchCpu], hit: Vec3, reach: f32, out: &mut Vec<u32>, cap: usize) {
        let e = Vec3::splat(reach + self.max_r);
        let lo = ((hit - e - self.origin) / self.cell).floor();
        let hi = ((hit + e - self.origin) / self.cell).floor();
        let x0 = (lo.x as i32).clamp(0, self.dim[0] - 1);
        let y0 = (lo.y as i32).clamp(0, self.dim[1] - 1);
        let z0 = (lo.z as i32).clamp(0, self.dim[2] - 1);
        let x1 = (hi.x as i32).clamp(0, self.dim[0] - 1);
        let y1 = (hi.y as i32).clamp(0, self.dim[1] - 1);
        let z1 = (hi.z as i32).clamp(0, self.dim[2] - 1);
        for z in z0..=z1 {
            for y in y0..=y1 {
                for x in x0..=x1 {
                    for &i in &self.cells[((z * self.dim[1] + y) * self.dim[0] + x) as usize] {
                        let p = &pb[i as usize];
                        if (p.center - hit).length() < reach + p.radius {
                            out.push(i);
                            if out.len() > cap {
                                return;
                            }
                        }
                    }
                }
            }
        }
    }
}
