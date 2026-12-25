//! Host control adapter for the port.
//!
//! The board's BOOT button is always available.  A serial terminal on the
//! UART0 RX pad can also send the desktop keys.  Serial key taps are converted
//! to short movement pulses because a terminal does not report key release.
use esp_hal::{
    Blocking,
    gpio::{Input, InputConfig, Pull},
    uart::{Config as UartConfig, UartRx},
};

use crate::gameplay::GameInput;

pub struct Edges {
    pub up: bool,
    pub down: bool,
    pub confirm: bool,
    pub back: bool,
    pub pause: bool,
}

pub struct InputReader<'d> {
    boot: Input<'d>,
    rx: Option<UartRx<'d, Blocking>>,
    last_boot: bool,
    forward_ms: u32,
    backward_ms: u32,
    turn_left_ms: u32,
    turn_right_ms: u32,
    run_ms: u32,
    pub aim: bool,
    shoot_pulse: bool,
    reload_pulse: bool,
    up_edge: bool,
    down_edge: bool,
    confirm_edge: bool,
    back_edge: bool,
    pause_edge: bool,
}

impl<'d> InputReader<'d> {
    pub fn new(boot: Input<'d>, rx: Option<UartRx<'d, Blocking>>) -> Self {
        Self {
            boot,
            rx,
            last_boot: false,
            forward_ms: 0,
            backward_ms: 0,
            turn_left_ms: 0,
            turn_right_ms: 0,
            run_ms: 0,
            aim: false,
            shoot_pulse: false,
            reload_pulse: false,
            up_edge: false,
            down_edge: false,
            confirm_edge: false,
            back_edge: false,
            pause_edge: false,
        }
    }

    pub fn tick(&mut self, dt_ms: u32) {
        self.forward_ms = self.forward_ms.saturating_sub(dt_ms);
        self.backward_ms = self.backward_ms.saturating_sub(dt_ms);
        self.turn_left_ms = self.turn_left_ms.saturating_sub(dt_ms);
        self.turn_right_ms = self.turn_right_ms.saturating_sub(dt_ms);
        self.run_ms = self.run_ms.saturating_sub(dt_ms);

        let low = self.boot.is_low();
        if low && !self.last_boot {
            self.confirm_edge = true;
        }
        self.last_boot = low;

        if let Some(rx) = self.rx.as_mut() {
            let mut buf = [0u8; 16];
            if rx.read_ready() {
                if let Ok(n) = rx.read(&mut buf) {
                    for &b in &buf[..n] {
                        self.handle_byte(b);
                    }
                }
            }
        }
    }

    fn handle_byte(&mut self, b: u8) {
        match b {
            b'w' | b'u' => {
                self.forward_ms = 240;
                self.up_edge = true;
            }
            b'W' | b'U' => {
                self.forward_ms = 500;
                self.run_ms = 500;
                self.up_edge = true;
            }
            b's' | b'n' => {
                self.backward_ms = 240;
                self.down_edge = true;
            }
            b'S' | b'N' => {
                self.backward_ms = 500;
                self.down_edge = true;
            }
            b'a' | b'A' => {
                self.turn_right_ms = 240;
            }
            b'd' | b'D' => {
                self.turn_left_ms = 240;
            }
            b'j' => self.shoot_pulse = true,
            b'f' => {
                self.shoot_pulse = true;
                self.confirm_edge = true;
            }
            b'r' => self.reload_pulse = true,
            b'k' => self.aim = !self.aim,
            b'e' => self.confirm_edge = true,
            b'q' => self.back_edge = true,
            b'p' | 0x1b => self.pause_edge = true,
            b'\r' | b'\n' | b' ' => self.confirm_edge = true,
            _ => {}
        }
    }

    pub fn take_edges(&mut self) -> Edges {
        let e = Edges {
            up: self.up_edge,
            down: self.down_edge,
            confirm: self.confirm_edge,
            back: self.back_edge,
            pause: self.pause_edge,
        };
        self.up_edge = false;
        self.down_edge = false;
        self.confirm_edge = false;
        self.back_edge = false;
        self.pause_edge = false;
        e
    }

    pub fn game_input(&mut self) -> GameInput {
        let g = GameInput {
            forward: self.forward_ms > 0,
            backward: self.backward_ms > 0,
            turn_left: self.turn_left_ms > 0,
            turn_right: self.turn_right_ms > 0,
            run: self.run_ms > 0,
            aim: self.aim,
            shoot: self.shoot_pulse,
            reload: self.reload_pulse,
        };
        self.shoot_pulse = false;
        self.reload_pulse = false;
        g
    }
}

pub fn make_uart_rx<'d>(
    uart: esp_hal::peripherals::UART1<'d>,
    rx_pin: esp_hal::peripherals::GPIO3<'d>,
) -> Option<UartRx<'d, Blocking>> {
    UartRx::new(uart, UartConfig::default().with_baudrate(115_200))
        .ok()
        .map(|rx| rx.with_rx(rx_pin))
}

pub fn make_boot<'d>(gpio: esp_hal::peripherals::GPIO0<'d>) -> Input<'d> {
    Input::new(gpio, InputConfig::default().with_pull(Pull::Up))
}
