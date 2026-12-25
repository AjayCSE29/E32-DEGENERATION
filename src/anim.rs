//! Baked Leon animation pack. Frames are pre-skinned offline; runtime only
//! applies the player yaw/position and projects triangles.
use crate::texture::{rd_u16, rd_u32};

pub const IDLE: u32 = 0xb49f_6410;
pub const TURN: u32 = 0x0c31_6298;
pub const RUN: u32 = 0xd7fe_da84;
pub const WALKBACK: u32 = 0x0421_d412;
pub const AIM: u32 = 0x6531_7543;
pub const SHOOT: u32 = 0x78a9_15f9;
pub const RELOAD: u32 = 0x8b3e_bbc3;

pub const LEON_HASHES: [u32; 3] = [0x7949_cf7f, 0xd311_293a, 0x584e_8e6c];
pub const PLANE_HASH: u32 = 0x504c_414e;

fn rd_i16(d: &[u8], o: usize) -> i16 {
    u16::from_le_bytes([d[o], d[o + 1]]) as i16
}

pub struct Anim<'a> {
    body: &'a [u8],
    pub clip_count: usize,
    pub vertex_count: usize,
    pub triangle_count: usize,
    pub material_count: usize,
    indices: usize,
    uvs: usize,
    materials: usize,
    colors: usize,
    clips: usize,
}

#[derive(Copy, Clone)]
pub struct ClipInfo {
    pub hash: u32,
    pub frame_count: usize,
    pub loops: bool,
    frame_offset: usize,
}

impl<'a> Anim<'a> {
    pub fn new(body: &'a [u8]) -> Option<Self> {
        if body.len() < 12 || &body[0..4] != b"E32A" {
            return None;
        }
        let clip_count = rd_u16(body, 4) as usize;
        let vertex_count = rd_u16(body, 6) as usize;
        let triangle_count = rd_u16(body, 8) as usize;
        let material_count = body[10] as usize;
        let indices = 12;
        let uvs = indices + triangle_count * 6;
        let materials = uvs + triangle_count * 24;
        let colors = materials + triangle_count;
        let clips = colors + material_count * 3;
        if clips + clip_count * 12 > body.len() {
            return None;
        }
        Some(Self {
            body,
            clip_count,
            vertex_count,
            triangle_count,
            material_count,
            indices,
            uvs,
            materials,
            colors,
            clips,
        })
    }

    pub fn clip(&self, index: usize) -> Option<ClipInfo> {
        if index >= self.clip_count {
            return None;
        }
        let o = self.clips + index * 12;
        Some(ClipInfo {
            hash: rd_u32(self.body, o),
            frame_count: rd_u16(self.body, o + 4) as usize,
            loops: rd_u16(self.body, o + 6) != 0,
            frame_offset: rd_u32(self.body, o + 8) as usize,
        })
    }

    pub fn find_clip(&self, hash: u32) -> Option<(usize, ClipInfo)> {
        let mut i = 0;
        while i < self.clip_count {
            if let Some(c) = self.clip(i) {
                if c.hash == hash {
                    return Some((i, c));
                }
            }
            i += 1;
        }
        None
    }

    pub fn vertex(&self, clip: &ClipInfo, frame: usize, index: usize) -> [i16; 3] {
        let o = clip.frame_offset + (frame * self.vertex_count + index) * 6;
        [
            rd_i16(self.body, o),
            rd_i16(self.body, o + 2),
            rd_i16(self.body, o + 4),
        ]
    }

    pub fn index(&self, tri: usize, corner: usize) -> usize {
        rd_u16(self.body, self.indices + (tri * 3 + corner) * 2) as usize
    }

    pub fn uv(&self, tri: usize, corner: usize) -> (f32, f32) {
        let o = self.uvs + (tri * 3 + corner) * 8;
        (
            f32::from_bits(rd_u32(self.body, o)),
            f32::from_bits(rd_u32(self.body, o + 4)),
        )
    }

    pub fn material(&self, tri: usize) -> usize {
        self.body[self.materials + tri] as usize
    }

    pub fn base_color(&self, material: usize) -> [u8; 3] {
        let o = self.colors + material * 3;
        [self.body[o], self.body[o + 1], self.body[o + 2]]
    }
}
