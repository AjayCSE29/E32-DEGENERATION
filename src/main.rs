#![no_std]
#![no_main]

use esp_backtrace as _;
use esp_hal::{
    clock::{self, CpuClock},
    main,
    time::Instant,
};

esp_bootloader_esp_idf::esp_app_desc!();

unsafe extern "C" {
    static _stack_start: u32;
    static _stack_end: u32;
}

fn cpu_clock_mhz(clock: CpuClock) -> u32 {
    match clock {
        CpuClock::_80MHz => 80,
        CpuClock::_160MHz => 160,
        CpuClock::_240MHz => 240,
        _ => 0,
    }
}

fn print_startup_diagnostics() {
    let requested_mhz = cpu_clock_mhz(CpuClock::max());
    let runtime_mhz = clock::cpu_clock().as_mhz();
    let xtal_mhz = clock::xtal_clock().as_mhz();

    esp_println::println!("requested_cpu_clock_mhz={requested_mhz}");
    esp_println::println!("runtime_cpu_clock_mhz={runtime_mhz}");
    esp_println::println!("xtal_clock_mhz={xtal_mhz}");
    esp_println::println!("flash_spi_note=40 MHz DIO, separate from CPU clock");

    for sample in 0..3 {
        let start = Instant::now();
        let cycle_start = xtensa_lx::timer::get_cycle_count();
        while start.elapsed().as_millis() < 100 {}
        let elapsed_us = start.elapsed().as_micros();
        let cycle_end = xtensa_lx::timer::get_cycle_count();
        let cycles = cycle_end.wrapping_sub(cycle_start);
        let mhz_x100 = (u64::from(cycles) * 100)
            .checked_div(elapsed_us)
            .unwrap_or(0);

        esp_println::println!(
            "ccount_sample_{sample}: cycles={cycles} elapsed_us={elapsed_us} measured_mhz={}.{}",
            mhz_x100 / 100,
            mhz_x100 % 100
        );
    }

    let stack_start = core::ptr::addr_of!(_stack_start) as usize;
    let stack_end = core::ptr::addr_of!(_stack_end) as usize;
    let stack_pointer = xtensa_lx::get_stack_pointer() as usize;
    let stack_capacity = stack_start.saturating_sub(stack_end);
    let snapshot_depth = stack_start.saturating_sub(stack_pointer);

    esp_println::println!(
        "stack_start=0x{stack_start:08x} stack_end=0x{stack_end:08x} capacity_bytes={stack_capacity}"
    );
    esp_println::println!(
        "sp_snapshot=0x{stack_pointer:08x} snapshot_depth_bytes={snapshot_depth} note=not_high_water"
    );
}

#[main]
fn main() -> ! {
    let _peripherals = esp_hal::init(esp_hal::Config::default().with_cpu_clock(CpuClock::max()));

    esp_println::println!("E32-DEGENERATION Phase 1A boot OK");
    print_startup_diagnostics();

    loop {
        esp_println::println!("E32-DEGENERATION alive");
        let start = Instant::now();
        while start.elapsed().as_millis() < 2000 {}
    }
}
