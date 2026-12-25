//! Bounded 4bpp indexed texture access using the protected Phase 4C layout.
use crate::tile::rgb565;

pub const PALETTE_ENTRIES: usize = 16;
pub const MAX_CACHE_ENTRIES: usize = 8;

fn wrap01(mut x: f32) -> f32 {
    while x < 0.0 {
        x += 1.0;
    }
    while x >= 1.0 {
        x -= 1.0;
    }
    x
}

pub fn rd_u16(d: &[u8], o: usize) -> u16 {
    (d[o] as u16) | ((d[o + 1] as u16) << 8)
}
pub fn rd_u32(d: &[u8], o: usize) -> u32 {
    (d[o] as u32) | ((d[o + 1] as u32) << 8) | ((d[o + 2] as u32) << 16) | ((d[o + 3] as u32) << 24)
}

pub struct Pack<'a> {
    data: &'a [u8],
}

impl<'a> Pack<'a> {
    pub fn new(data: &'a [u8]) -> Option<Self> {
        if data.len() < 12 || &data[0..4] != b"E32M" {
            return None;
        }
        Some(Self { data })
    }
    pub fn body(&self, hash: u32) -> Option<&'a [u8]> {
        let count = rd_u16(self.data, 6) as usize;
        let mut i = 0;
        while i < count {
            let o = 12 + i * 12;
            if o + 12 > self.data.len() {
                return None;
            }
            if rd_u32(self.data, o) == hash {
                let off = rd_u32(self.data, o + 4) as usize;
                let size = rd_u32(self.data, o + 8) as usize;
                if off + size <= self.data.len() {
                    return Some(&self.data[off..off + size]);
                }
                return None;
            }
            i += 1;
        }
        None
    }
}

pub struct Texture<'a> {
    pub hash: u32,
    pub body: &'a [u8],
    pub width: u32,
    pub height: u32,
    pub pitch: u32,
    pub palette_rgba: [[u8; 4]; PALETTE_ENTRIES],
    pub palette565: [u16; PALETTE_ENTRIES],
}

impl<'a> Texture<'a> {
    pub fn from_body(hash: u32, body: &'a [u8]) -> Option<Self> {
        if body.len() < 0x38 {
            return None;
        }
        let width = rd_u16(body, 0x0d) as u32;
        let height = rd_u16(body, 0x0f) as u32;
        let pitch = rd_u16(body, 0x11) as u32;
        if width == 0 || height == 0 || pitch == 0 || pitch * 2 < width {
            return None;
        }
        if body.len() != 0x38 + (pitch * height) as usize {
            return None;
        }
        let mut palette_rgba = [[0u8; 4]; PALETTE_ENTRIES];
        let mut palette565 = [0u16; PALETTE_ENTRIES];
        let mut i = 0;
        while i < PALETTE_ENTRIES {
            let v = rd_u16(body, 0x16 + i * 2);
            let r = ((v >> 12) & 0xF) as u8 * 17;
            let g = ((v >> 8) & 0xF) as u8 * 17;
            let b = ((v >> 4) & 0xF) as u8 * 17;
            let a = (v & 0xF) as u8 * 17;
            palette_rgba[i] = [r, g, b, a];
            palette565[i] = rgb565(r, g, b);
            i += 1;
        }
        Some(Self {
            hash,
            body,
            width,
            height,
            pitch,
            palette_rgba,
            palette565,
        })
    }

    pub fn index(&self, x: u32, y: u32) -> u8 {
        if x >= self.width || y >= self.height {
            return 0;
        }
        let off = 0x38 + (y * self.pitch + (x >> 1)) as usize;
        let b = self.body[off];
        if (x & 1) == 0 { b & 0x0F } else { b >> 4 }
    }

    pub fn pixel(&self, x: u32, y: u32) -> (u8, u8, u8, u8) {
        let p = self.palette_rgba[self.index(x, y) as usize];
        (p[0], p[1], p[2], p[3])
    }

    pub fn sample(&self, u: f32, v: f32) -> (u8, u8, u8, u8) {
        let uu = wrap01(u);
        let vv = wrap01(v);
        let x = ((uu * self.width as f32) as u32).min(self.width - 1);
        let y = ((vv * self.height as f32) as u32).min(self.height - 1);
        self.pixel(x, y)
    }
}

#[derive(Copy, Clone, Default)]
struct Entry {
    hash: u32,
    off: usize,
    len: usize,
}

#[repr(C, align(16))]
pub struct TextureCache<const N: usize> {
    data: [u8; N],
    entries: [Entry; MAX_CACHE_ENTRIES],
    count: usize,
    used: usize,
    pub hits: u32,
    pub misses: u32,
    pub rejects: u32,
    pub evictions: u32,
}

impl<const N: usize> TextureCache<N> {
    pub const fn new() -> Self {
        Self {
            data: [0; N],
            entries: [Entry {
                hash: 0,
                off: 0,
                len: 0,
            }; MAX_CACHE_ENTRIES],
            count: 0,
            used: 0,
            hits: 0,
            misses: 0,
            rejects: 0,
            evictions: 0,
        }
    }

    pub fn get(&mut self, hash: u32) -> Option<&[u8]> {
        let mut i = 0;
        while i < self.count {
            let e = self.entries[i];
            if e.hash == hash {
                self.hits += 1;
                return Some(&self.data[e.off..e.off + e.len]);
            }
            i += 1;
        }
        self.misses += 1;
        None
    }

    /// Insert a body if it fits. On pressure, evict all entries (safe and observable).
    pub fn insert(&mut self, hash: u32, body: &[u8]) -> bool {
        if body.len() > N {
            self.rejects += 1;
            return false;
        }
        if self.used + body.len() > N || self.count == MAX_CACHE_ENTRIES {
            self.used = 0;
            self.count = 0;
            self.evictions += 1;
        }
        let off = self.used;
        self.data[off..off + body.len()].copy_from_slice(body);
        self.entries[self.count] = Entry {
            hash,
            off,
            len: body.len(),
        };
        self.count += 1;
        self.used += body.len();
        true
    }

    /// Immutable lookup used after preloading, so several Texture views can coexist.
    pub fn get_existing(&self, hash: u32) -> Option<&[u8]> {
        let mut i = 0;
        while i < self.count {
            let e = self.entries[i];
            if e.hash == hash {
                return Some(&self.data[e.off..e.off + e.len]);
            }
            i += 1;
        }
        None
    }

    pub fn resident_bytes(&self) -> usize {
        self.used
    }
    pub fn resident_entries(&self) -> usize {
        self.count
    }
    pub fn capacity(&self) -> usize {
        N
    }
}

pub const EMBEDDED_CACHE_BYTES: usize = 16 * 1024;

static mut TEXTURE_CACHE: TextureCache<EMBEDDED_CACHE_BYTES> = TextureCache::new();

/// Single-threaded static cache accessor (bare-metal main loop).
pub fn embedded_cache() -> &'static mut TextureCache<EMBEDDED_CACHE_BYTES> {
    unsafe { &mut *core::ptr::addr_of_mut!(TEXTURE_CACHE) }
}
