// FBX binary writer building blocks and varint/byte-reader helpers (moved verbatim from main.rs).

pub(crate) enum FP {
    I(i32),
    L(i64),
    S(String),
}

pub(crate) struct FNode {
    pub(crate) name: &'static str,
    pub(crate) props: Vec<FP>,
    pub(crate) ch: Vec<FNode>,
    pub(crate) extra: u64,
}

impl FNode {
    pub(crate) fn new(name: &'static str, props: Vec<FP>, ch: Vec<FNode>) -> Self {
        Self { name, props, ch, extra: 0 }
    }

    pub(crate) fn plen(&self) -> u64 {
        self.props
            .iter()
            .map(|p| match p {
                FP::I(_) => 5u64,
                FP::L(_) => 9u64,
                FP::S(s) => 5 + s.len() as u64,
            })
            .sum()
    }

    pub(crate) fn size(&self) -> u64 {
        let mut s = 25 + self.name.len() as u64 + self.plen();
        if !self.ch.is_empty() || self.extra > 0 {
            s += self.ch.iter().map(|c| c.size()).sum::<u64>() + self.extra + 25;
        }
        s
    }

    pub(crate) fn write_head(&self, start: u64, out: &mut Vec<u8>) {
        out.extend_from_slice(&(start + self.size()).to_le_bytes());
        out.extend_from_slice(&(self.props.len() as u64).to_le_bytes());
        out.extend_from_slice(&self.plen().to_le_bytes());
        out.push(self.name.len() as u8);
        out.extend_from_slice(self.name.as_bytes());
        for p in &self.props {
            match p {
                FP::I(v) => {
                    out.push(b'I');
                    out.extend_from_slice(&v.to_le_bytes());
                }
                FP::L(v) => {
                    out.push(b'L');
                    out.extend_from_slice(&v.to_le_bytes());
                }
                FP::S(s) => {
                    out.push(b'S');
                    out.extend_from_slice(&(s.len() as u32).to_le_bytes());
                    out.extend_from_slice(s.as_bytes());
                }
            }
        }
    }

    pub(crate) fn write(&self, start: u64, out: &mut Vec<u8>) {
        self.write_head(start, out);
        if !self.ch.is_empty() {
            let mut p = start + 25 + self.name.len() as u64 + self.plen();
            for c in &self.ch {
                c.write(p, out);
                p += c.size();
            }
            out.extend_from_slice(&[0u8; 25]);
        }
    }
}

pub(crate) fn fbx_arr_size(name: &str, bytes: u64) -> u64 {
    25 + name.len() as u64 + 13 + bytes
}

pub(crate) fn fbx_arr_head(start: u64, name: &str, tc: u8, count: u32, bytes: u64, out: &mut Vec<u8>) {
    out.extend_from_slice(&(start + fbx_arr_size(name, bytes)).to_le_bytes());
    out.extend_from_slice(&1u64.to_le_bytes());
    out.extend_from_slice(&(13 + bytes).to_le_bytes());
    out.push(name.len() as u8);
    out.extend_from_slice(name.as_bytes());
    out.push(tc);
    out.extend_from_slice(&count.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&(bytes as u32).to_le_bytes());
}

pub(crate) struct FbxOut {
    pub(crate) w: std::io::BufWriter<std::fs::File>,
    pub(crate) pos: u64,
}

impl FbxOut {
    pub(crate) fn put(&mut self, b: &[u8]) -> std::io::Result<()> {
        use std::io::Write;
        self.w.write_all(b)?;
        self.pos += b.len() as u64;
        Ok(())
    }
}
