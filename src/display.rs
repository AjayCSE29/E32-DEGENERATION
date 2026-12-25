use esp_hal::{
    Blocking,
    delay::Delay,
    gpio::{Level, Output, OutputConfig},
    peripherals::{GPIO18, GPIO23, GPIO25, GPIO26, GPIO27, SPI2},
    spi::{
        Error, Mode,
        master::{Config as SpiConfig, ConfigError, Spi},
    },
    time::{Instant, Rate},
};

const WIDTH: u16 = 160;
const HEIGHT: u16 = 128;
const ROW_BYTES: usize = WIDTH as usize * 2;

const BLACK: u16 = 0x0000;
const BLUE: u16 = 0x001F;
const GREEN: u16 = 0x07E0;
const RED: u16 = 0xF800;
const WHITE: u16 = 0xFFFF;

#[allow(dead_code)]
#[derive(Debug)]
pub enum DisplayError {
    Config(ConfigError),
    Spi {
        operation: &'static str,
        source: Error,
    },
    BadTile {
        expected: usize,
        actual: usize,
    },
}

pub struct St7735<'d> {
    spi: Spi<'d, Blocking>,
    cs: Output<'d>,
    dc: Output<'d>,
    rst: Output<'d>,
    delay: Delay,
}

impl<'d> St7735<'d> {
    pub fn new(
        spi: SPI2<'d>,
        sclk: GPIO18<'d>,
        mosi: GPIO23<'d>,
        cs: GPIO27<'d>,
        dc: GPIO26<'d>,
        rst: GPIO25<'d>,
    ) -> Result<Self, ConfigError> {
        let spi = Spi::new(
            spi,
            SpiConfig::default()
                .with_frequency(Rate::from_mhz(1))
                .with_mode(Mode::_0),
        )?
        .with_sck(sclk)
        .with_mosi(mosi);

        Ok(Self {
            spi,
            cs: Output::new(cs, Level::High, OutputConfig::default()),
            dc: Output::new(dc, Level::High, OutputConfig::default()),
            rst: Output::new(rst, Level::High, OutputConfig::default()),
            delay: Delay::new(),
        })
    }

    pub fn set_spi_frequency(&mut self, mhz: u32) -> Result<(), ConfigError> {
        self.cs.set_high();
        self.spi.apply_config(
            &SpiConfig::default()
                .with_frequency(Rate::from_mhz(mhz))
                .with_mode(Mode::_0),
        )
    }

    fn check_stage<T>(
        &mut self,
        requested_mhz: u32,
        operation: &'static str,
        result: Result<T, Error>,
    ) -> Result<T, DisplayError> {
        match result {
            Ok(value) => Ok(value),
            Err(source) => {
                self.cs.set_high();
                esp_println::println!(
                    "spi_sweep_error requested_mhz={requested_mhz} operation={operation} error={source:?}"
                );
                Err(DisplayError::Spi { operation, source })
            }
        }
    }

    fn send_command(&mut self, command: u8, args: &[u8]) -> Result<(), Error> {
        self.dc.set_low();
        self.spi.write(&[command])?;
        self.dc.set_high();
        if !args.is_empty() {
            self.spi.write(args)?;
        }
        Ok(())
    }

    pub fn write_command(&mut self, command: u8, args: &[u8]) -> Result<(), Error> {
        self.cs.set_low();
        let result = self.send_command(command, args);
        self.cs.set_high();
        result
    }

    pub fn write_data(&mut self, data: &[u8]) -> Result<(), Error> {
        self.cs.set_low();
        self.dc.set_high();
        let result = self.spi.write(data);
        self.cs.set_high();
        result
    }

    fn begin_window(&mut self, x0: u16, y0: u16, x1: u16, y1: u16) -> Result<(), Error> {
        self.send_command(
            0x2A,
            &[(x0 >> 8) as u8, x0 as u8, (x1 >> 8) as u8, x1 as u8],
        )?;
        self.send_command(
            0x2B,
            &[(y0 >> 8) as u8, y0 as u8, (y1 >> 8) as u8, y1 as u8],
        )?;
        self.send_command(0x2C, &[])?;
        self.dc.set_high();
        Ok(())
    }

    pub fn set_address_window(&mut self, x0: u16, y0: u16, x1: u16, y1: u16) -> Result<(), Error> {
        self.cs.set_low();
        let result = self.begin_window(x0, y0, x1, y1);
        self.cs.set_high();
        result
    }

    pub fn initialize(&mut self) -> Result<(), Error> {
        self.rst.set_high();
        self.delay.delay_millis(100);
        self.rst.set_low();
        self.delay.delay_millis(100);
        self.rst.set_high();
        self.delay.delay_millis(200);

        self.write_command(0x01, &[])?;
        self.delay.delay_millis(150);
        self.write_command(0x11, &[])?;
        self.delay.delay_millis(500);
        self.write_command(0xB1, &[0x01, 0x2C, 0x2D])?;
        self.write_command(0xB2, &[0x01, 0x2C, 0x2D])?;
        self.write_command(0xB3, &[0x01, 0x2C, 0x2D, 0x01, 0x2C, 0x2D])?;
        self.write_command(0xB4, &[0x07])?;
        self.write_command(0xC0, &[0xA2, 0x02, 0x84])?;
        self.write_command(0xC1, &[0xC5])?;
        self.write_command(0xC2, &[0x0A, 0x00])?;
        self.write_command(0xC3, &[0x8A, 0x2A])?;
        self.write_command(0xC4, &[0x8A, 0xEE])?;
        self.write_command(0xC5, &[0x0E])?;
        self.write_command(0x20, &[])?;
        self.write_command(0x36, &[0xC8])?;
        self.write_command(0x3A, &[0x05])?;

        self.write_command(0x2A, &[0x00, 0x00, 0x00, 0x7F])?;
        self.write_command(0x2B, &[0x00, 0x00, 0x00, 0x9F])?;

        self.write_command(
            0xE0,
            &[
                0x02, 0x1C, 0x07, 0x12, 0x37, 0x32, 0x29, 0x2D, 0x29, 0x25, 0x2B, 0x39, 0x00, 0x01,
                0x03, 0x10,
            ],
        )?;
        self.write_command(
            0xE1,
            &[
                0x03, 0x1D, 0x07, 0x06, 0x2E, 0x2C, 0x29, 0x2D, 0x2E, 0x2E, 0x37, 0x3F, 0x00, 0x00,
                0x02, 0x10,
            ],
        )?;
        self.write_command(0x13, &[])?;
        self.delay.delay_millis(10);
        self.write_command(0x29, &[])?;
        self.delay.delay_millis(100);

        self.write_command(0x36, &[0xC0])?;
        self.write_command(0x36, &[0xC0])?;
        self.write_command(0x36, &[0xA0])?;

        Ok(())
    }

    fn fill_rect_inner(
        &mut self,
        x: u16,
        y: u16,
        width: u16,
        height: u16,
        color: u16,
    ) -> Result<(), Error> {
        if width == 0 || height == 0 {
            return Ok(());
        }

        let x1 = x + width - 1;
        let y1 = y + height - 1;
        self.begin_window(x, y, x1, y1)?;

        let row_bytes = width as usize * 2;
        let mut row = [0u8; ROW_BYTES];
        let color_bytes = color.to_be_bytes();
        for chunk in row[..row_bytes].chunks_exact_mut(2) {
            chunk.copy_from_slice(&color_bytes);
        }

        for _ in 0..height {
            self.spi.write(&row[..row_bytes])?;
        }

        Ok(())
    }

    fn fill_rect(
        &mut self,
        x: u16,
        y: u16,
        width: u16,
        height: u16,
        color: u16,
    ) -> Result<(), Error> {
        self.cs.set_low();
        let result = self.fill_rect_inner(x, y, width, height, color);
        self.cs.set_high();
        result
    }

    pub fn fill_screen(&mut self, color: u16) -> Result<(), Error> {
        self.fill_rect(0, 0, WIDTH, HEIGHT, color)
    }

    pub fn draw_horizontal_color_bars(&mut self) -> Result<(), Error> {
        let colors = [RED, GREEN, BLUE, WHITE, BLACK];
        for (index, color) in colors.iter().enumerate() {
            let y0 = index as u16 * 26;
            let y1 = if index == colors.len() - 1 {
                HEIGHT
            } else {
                (index as u16 + 1) * 26
            };
            self.fill_rect(0, y0, WIDTH, y1 - y0, *color)?;
        }
        Ok(())
    }

    fn draw_vertical_color_bars_inner(&mut self) -> Result<(), Error> {
        let colors = [RED, GREEN, BLUE, WHITE, BLACK];
        let mut row = [0u8; ROW_BYTES];

        for x in 0..WIDTH {
            let color = colors[(x as usize) / 32];
            let bytes = color.to_be_bytes();
            let offset = x as usize * 2;
            row[offset..offset + 2].copy_from_slice(&bytes);
        }

        self.begin_window(0, 0, WIDTH - 1, HEIGHT - 1)?;

        for _ in 0..HEIGHT {
            self.spi.write(&row)?;
        }

        Ok(())
    }

    pub fn draw_vertical_color_bars(&mut self) -> Result<(), Error> {
        self.cs.set_low();
        let result = self.draw_vertical_color_bars_inner();
        self.cs.set_high();
        result
    }

    pub fn draw_pixel(&mut self, x: u16, y: u16, color: u16) -> Result<(), Error> {
        self.set_address_window(x, y, x, y)?;
        self.write_data(&color.to_be_bytes())
    }

    /// Transfer one RGB565 tile through a single address window.
    /// Pixels are big-endian on the ST7735 data bus, matching the existing driver.
    pub fn write_rgb565_tile(
        &mut self,
        x0: u16,
        y0: u16,
        x1: u16,
        y1: u16,
        pixels: &[u16],
    ) -> Result<(), DisplayError> {
        let width = (x1 - x0 + 1) as usize;
        let height = (y1 - y0 + 1) as usize;
        let expected = width * height;
        if pixels.len() != expected {
            return Err(DisplayError::BadTile {
                expected,
                actual: pixels.len(),
            });
        }
        self.cs.set_low();
        let result = (|| {
            self.begin_window(x0, y0, x1, y1)?;
            let mut row = [0u8; 320];
            let mut y = 0;
            while y < height {
                let mut x = 0;
                while x < width {
                    let c = pixels[y * width + x].to_be_bytes();
                    row[x * 2] = c[0];
                    row[x * 2 + 1] = c[1];
                    x += 1;
                }
                self.spi.write(&row[..width * 2])?;
                y += 1;
            }
            Ok(())
        })();
        self.cs.set_high();
        result.map_err(|source| DisplayError::Spi {
            operation: "tile_transfer",
            source,
        })
    }

    pub fn draw_test_pattern(&mut self) -> Result<(), Error> {
        self.fill_rect(0, 0, 80, 64, RED)?;
        self.fill_rect(80, 0, 80, 64, GREEN)?;
        self.fill_rect(0, 64, 80, 64, BLUE)?;
        self.fill_rect(80, 64, 80, 64, WHITE)?;
        self.fill_rect(0, 60, WIDTH, 8, BLACK)?;
        self.draw_pixel(0, 0, BLACK)?;
        self.draw_pixel(WIDTH - 1, 0, BLACK)?;
        self.draw_pixel(0, HEIGHT - 1, BLACK)?;
        self.draw_pixel(WIDTH - 1, HEIGHT - 1, BLACK)?;
        Ok(())
    }

    pub fn draw_edge_diagnostic(&mut self) -> Result<(), Error> {
        self.fill_screen(WHITE)?;
        self.fill_rect(0, 0, WIDTH, 1, RED)?;
        self.fill_rect(0, HEIGHT - 1, WIDTH, 1, RED)?;
        self.fill_rect(0, 0, 1, HEIGHT, RED)?;
        self.fill_rect(WIDTH - 1, 0, 1, HEIGHT, RED)?;
        self.draw_pixel(0, 0, GREEN)?;
        self.draw_pixel(WIDTH - 1, 0, BLUE)?;
        self.draw_pixel(0, HEIGHT - 1, BLACK)?;
        self.draw_pixel(WIDTH - 1, HEIGHT - 1, WHITE)?;
        Ok(())
    }

    fn run_sweep_stage(&mut self, mhz: u32) -> Result<(), DisplayError> {
        self.cs.set_high();
        if let Err(source) = self.set_spi_frequency(mhz) {
            esp_println::println!(
                "spi_sweep_error requested_mhz={mhz} operation=apply_config error={source:?}"
            );
            return Err(DisplayError::Config(source));
        }

        let theory_us = 327_680u64 / u64::from(mhz);
        esp_println::println!("spi_sweep_stage=start requested_mhz={mhz} theory_us={theory_us}");

        for (operation, color) in [
            ("fill_red", RED),
            ("fill_green", GREEN),
            ("fill_blue", BLUE),
            ("fill_white", WHITE),
            ("fill_black", BLACK),
        ] {
            let result = self.fill_screen(color);
            self.check_stage(mhz, operation, result)?;
        }

        let result = self.draw_horizontal_color_bars();
        self.check_stage(mhz, "horizontal_bars", result)?;
        let result = self.draw_vertical_color_bars();
        self.check_stage(mhz, "vertical_bars", result)?;

        let result = self.draw_edge_diagnostic();
        self.check_stage(mhz, "edge_diagnostic", result)?;
        esp_println::println!("spi_sweep_edge_inspection requested_mhz={mhz} hold_ms=1000");
        self.delay.delay_millis(1000);

        let result = self.draw_test_pattern();
        self.check_stage(mhz, "diagnostic_pattern", result)?;

        let mut durations = [0u64; 3];
        for (sample, duration) in durations.iter_mut().enumerate() {
            let start = Instant::now();
            let result = self.fill_screen(RED);
            self.check_stage(mhz, "benchmark_fill_red", result)?;
            let elapsed_us = start.elapsed().as_micros();
            *duration = elapsed_us;
            esp_println::println!(
                "spi_sweep_fill requested_mhz={mhz} sample={sample} elapsed_us={elapsed_us}"
            );
        }

        durations.sort_unstable();
        let min_us = durations[0];
        let median_us = durations[1];
        let denominator = median_us.max(1);
        let throughput_bps = 40_960u64 * 1_000_000 / denominator;
        let efficiency_hundredths = theory_us * 10_000 / denominator;
        let efficiency_whole = efficiency_hundredths / 100;
        let efficiency_frac = efficiency_hundredths % 100;

        esp_println::println!(
            "spi_sweep_result requested_mhz={mhz} min_us={min_us} median_us={median_us} throughput_bps={throughput_bps} theory_us={theory_us} efficiency_percent={efficiency_whole}.{efficiency_frac:02}"
        );

        let result = self.draw_test_pattern();
        self.check_stage(mhz, "restore_diagnostic", result)?;
        esp_println::println!("spi_sweep_inspection requested_mhz={mhz} hold_ms=5000");
        self.delay.delay_millis(5000);
        esp_println::println!("spi_sweep_stage=done requested_mhz={mhz}");

        Ok(())
    }

    pub fn run_stage2_sweep(&mut self) -> Result<(), DisplayError> {
        esp_println::println!("display_stage=init_start");
        let result = self.initialize();
        self.check_stage(0, "initialize", result)?;
        esp_println::println!("display_stage=init_done");

        const FREQUENCIES_MHZ: [u32; 7] = [8, 12, 16, 20, 24, 26, 32];
        const SPI_SWEEP_MAX_MHZ: u32 = 32;

        esp_println::println!(
            "spi_sweep=stage2 frequencies_mhz=8,12,16,20,24,26,32 cap_mhz=32 payload_bytes=40960"
        );
        esp_println::println!(
            "spi_sweep_note=requested_frequencies_are_divider_rounded_by_hardware"
        );

        for mhz in FREQUENCIES_MHZ {
            if mhz > SPI_SWEEP_MAX_MHZ {
                break;
            }
            self.run_sweep_stage(mhz)?;
        }

        Ok(())
    }
}
