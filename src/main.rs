#![no_std]
#![no_main]

use esp_backtrace as _;
use esp_hal::{main, time::Instant};

esp_bootloader_esp_idf::esp_app_desc!();

#[main]
fn main() -> ! {
    let _peripherals = esp_hal::init(esp_hal::Config::default());

    esp_println::println!("E32-DEGENERATION Phase 1A boot OK");

    loop {
        esp_println::println!("E32-DEGENERATION alive");
        let start = Instant::now();
        while start.elapsed().as_millis() < 2000 {}
    }
}
