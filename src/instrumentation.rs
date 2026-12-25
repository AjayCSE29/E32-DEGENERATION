//! Bounded instrumentation. No dynamic allocation.
unsafe extern "C" {
    static _stack_start: u32;
    static _stack_end: u32;
    static _data_start: u32;
    static _data_end: u32;
    static _bss_start: u32;
    static _bss_end: u32;
}

pub struct StackSnapshot {
    pub start: usize,
    pub end: usize,
    pub sp: usize,
    pub capacity: usize,
    pub depth_snapshot: usize,
}

pub fn stack_snapshot() -> StackSnapshot {
    let start = core::ptr::addr_of!(_stack_start) as usize;
    let end = core::ptr::addr_of!(_stack_end) as usize;
    let sp = xtensa_lx::get_stack_pointer() as usize;
    StackSnapshot {
        start,
        end,
        sp,
        capacity: start.saturating_sub(end),
        depth_snapshot: start.saturating_sub(sp),
    }
}

pub struct RegionSnapshot {
    pub data_start: usize,
    pub data_end: usize,
    pub bss_start: usize,
    pub bss_end: usize,
}

pub fn region_snapshot() -> RegionSnapshot {
    RegionSnapshot {
        data_start: core::ptr::addr_of!(_data_start) as usize,
        data_end: core::ptr::addr_of!(_data_end) as usize,
        bss_start: core::ptr::addr_of!(_bss_start) as usize,
        bss_end: core::ptr::addr_of!(_bss_end) as usize,
    }
}

pub fn heap_status() -> &'static str {
    "NO_ALLOCATOR_LINKED"
}

#[derive(Copy, Clone, Default)]
pub struct FrameMetrics {
    pub tile_render_cycles: u32,
    pub spi_transfer_cycles: u32,
    pub total_cycles: u32,
    pub tiles: u32,
    pub triangles_submitted: u32,
    pub triangles_rasterized: u32,
    pub pixels_tested: u32,
    pub pixels_shaded: u32,
    pub depth_rejected: u32,
}

pub fn cycles() -> u32 {
    xtensa_lx::timer::get_cycle_count()
}
