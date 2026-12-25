#![no_std]
#![no_main]

mod anim;
mod dialogue;
mod display;
mod gameplay;
mod input;
mod instrumentation;
mod menu;
mod raw_sprite;
mod text;
mod texture;
mod tile;
mod ui;

use anim::Anim;
use dialogue::Dialogue;
use display::St7735;
use esp_backtrace as _;
use esp_hal::{
    clock::{self, CpuClock},
    delay::Delay,
    main,
};
use gameplay::Game;
use input::{Edges, InputReader, make_boot, make_uart_rx};
use instrumentation::FrameMetrics;
use menu::{HASH_LOGO, HASH_SMALL, HASH_WIDE, Key, Menu, MenuAction, MenuState, MenuTextures};
use raw_sprite::Sprite;
use text::{NARRATION, NARRATION_COUNT, TextPack};
use texture::{Pack, Texture};
use tile::{Stats, draw_text_abs};
use ui::{draw_wrapped, fill_screen, render_frame};

esp_bootloader_esp_idf::esp_app_desc!();

const PORT_PACK: &[u8] = include_bytes!("assets/port_pack.bin");
const CAPCOM_HASH: u32 = 0x4341_5043;
const AIRPLAY_HASH: u32 = 0x4149_5250;
const TEXT_HASH: u32 = 0x5445_5854;
const ANIM_HASH: u32 = 0x414e_494d;
const LEON_PORTRAIT: u32 = 0x3a9c_01e8;
const HUNNIGAN_PORTRAIT: u32 = 0x04bb_8432;

const TICK_MS: u32 = 30;
const SPLASH_HOLD: [u32; 3] = [2200, 2200, 2500];
const PROLOGUE_TITLE_MS: u32 = 3200;

#[derive(Copy, Clone, PartialEq)]
enum State {
    Splash,
    PrologueTitle,
    PrologueLine,
    Menu,
    Dialogue,
    Game,
    Pause,
}

struct App<'a> {
    menu: Menu,
    menu_textures: MenuTextures<'a>,
    capcom: Sprite<'a>,
    airplay: Sprite<'a>,
    text: TextPack<'a>,
    dialogue: Dialogue<'a>,
    game: Game<'a>,
    state: State,
    splash_index: usize,
    splash_ms: u32,
    prologue_index: usize,
    prologue_ms: u32,
    title_ms: u32,
    pause_selected: usize,
    metrics: FrameMetrics,
    stats: Stats,
}

impl<'a> App<'a> {
    fn state_name(&self) -> &'static str {
        match self.state {
            State::Splash => "SPLASH",
            State::PrologueTitle => "PROLOGUE_TITLE",
            State::PrologueLine => "PROLOGUE",
            State::Menu => "MAIN_MENU",
            State::Dialogue => "DIALOGUE",
            State::Game => "FLAT_PLANE",
            State::Pause => "PAUSE",
        }
    }

    fn set_state(&mut self, state: State) {
        self.state = state;
        esp_println::println!("port_state={}", self.state_name());
    }

    fn prologue_duration(&self, index: usize) -> u32 {
        let text = self.text.get(NARRATION + index);
        (2400 + text.len() as u32 * 1000 / 38).clamp(3200, 7500)
    }

    fn update(&mut self, input: &mut InputReader<'_>, edges: &Edges, dt: u32) {
        self.menu.update(dt);
        match self.state {
            State::Splash => {
                self.splash_ms += dt;
                if edges.confirm || edges.pause || self.splash_ms >= SPLASH_HOLD[self.splash_index]
                {
                    self.splash_index += 1;
                    self.splash_ms = 0;
                    if self.splash_index >= 3 {
                        self.title_ms = 0;
                        self.set_state(State::PrologueTitle);
                    }
                }
            }
            State::PrologueTitle => {
                self.title_ms += dt;
                if edges.confirm || edges.pause || self.title_ms >= PROLOGUE_TITLE_MS {
                    self.prologue_index = 0;
                    self.prologue_ms = 0;
                    self.set_state(State::PrologueLine);
                }
            }
            State::PrologueLine => {
                self.prologue_ms += dt;
                if edges.confirm
                    || edges.pause
                    || self.prologue_ms >= self.prologue_duration(self.prologue_index)
                {
                    self.prologue_index += 1;
                    self.prologue_ms = 0;
                    if self.prologue_index >= NARRATION_COUNT {
                        self.menu.state = MenuState::MainMenu;
                        self.set_state(State::Menu);
                    }
                }
            }
            State::Menu => {
                if edges.up {
                    let _ = self.menu.handle(Key::Up);
                } else if edges.down {
                    let _ = self.menu.handle(Key::Down);
                } else if edges.confirm {
                    if self.menu.handle(Key::Confirm) == MenuAction::StartGame {
                        self.set_state(State::Dialogue);
                    }
                } else if edges.back || edges.pause {
                    self.menu.state = MenuState::Title;
                }
            }
            State::Dialogue => {
                self.dialogue
                    .update(dt, edges.confirm, edges.back || edges.pause);
                if self.dialogue.done() {
                    self.game.reset();
                    self.set_state(State::Game);
                }
            }
            State::Game => {
                if edges.pause {
                    self.pause_selected = 0;
                    self.set_state(State::Pause);
                } else {
                    self.game.update(input.game_input(), dt);
                }
            }
            State::Pause => {
                if edges.pause {
                    self.set_state(State::Game);
                } else if edges.up {
                    self.pause_selected = (self.pause_selected + 3) % 4;
                } else if edges.down {
                    self.pause_selected = (self.pause_selected + 1) % 4;
                } else if edges.confirm {
                    match self.pause_selected {
                        0 => self.set_state(State::Game),
                        1 => {
                            self.menu.state = MenuState::MainMenu;
                            self.set_state(State::Menu);
                        }
                        2 => {
                            self.game.reset();
                            self.set_state(State::Game);
                        }
                        _ => {
                            self.menu.state = MenuState::Title;
                            self.set_state(State::Menu);
                        }
                    }
                }
            }
        }
    }

    fn render<'d>(&mut self, display: &mut St7735<'d>) -> Result<(), display::DisplayError> {
        match self.state {
            State::Splash => render_frame(display, |ty| {
                fill_screen(ty, (0, 0, 0));
                match self.splash_index {
                    0 => self.capcom.draw_center(ty),
                    1 => self.airplay.draw_center(ty),
                    _ => {
                        let logo = &self.menu_textures.logo;
                        let x = (160 - logo.width as i32) / 2;
                        let y = (128 - logo.height as i32) / 2;
                        tile::blit_texture_abs(
                            logo,
                            x,
                            y,
                            logo.width as i32,
                            logo.height as i32,
                            ty,
                            true,
                        );
                    }
                }
                draw_text_abs("ENTER  SKIP", 3, 118, ty, tile::rgb565(130, 136, 150), 1);
            })?,
            State::PrologueTitle => render_frame(display, |ty| {
                fill_screen(ty, (0, 0, 0));
                draw_prologue_labels(ty);
                draw_text_abs(
                    "ORIGINAL PROLOGUE TEXT",
                    3,
                    83,
                    ty,
                    tile::rgb565(190, 200, 215),
                    1,
                );
                draw_text_abs("ENTER/ESC SKIP", 3, 98, ty, tile::rgb565(150, 158, 175), 1);
            })?,
            State::PrologueLine => render_frame(display, |ty| {
                fill_screen(ty, (0, 0, 0));
                draw_prologue_labels(ty);
                draw_wrapped(
                    self.text.get(NARRATION + self.prologue_index),
                    5,
                    74,
                    ty,
                    (255, 255, 255),
                    150,
                );
                draw_text_abs("ENTER/ESC SKIP", 4, 119, ty, tile::rgb565(150, 158, 175), 1);
            })?,
            State::Menu => self
                .menu
                .render(display, &self.menu_textures, &mut self.metrics)?,
            State::Dialogue => self.dialogue.render(display)?,
            State::Game => {
                self.game.render(display, &mut self.stats)?;
            }
            State::Pause => render_frame(display, |ty| {
                fill_screen(ty, (0, 0, 0));
                tile::fill_rect_abs(24, 30, 135, 96, ty, tile::rgb565(12, 16, 24));
                tile::fill_rect_abs(24, 30, 135, 30, ty, tile::rgb565(60, 70, 90));
                tile::fill_rect_abs(24, 96, 135, 96, ty, tile::rgb565(60, 70, 90));
                tile::fill_rect_abs(24, 30, 24, 96, ty, tile::rgb565(60, 70, 90));
                tile::fill_rect_abs(135, 30, 135, 96, ty, tile::rgb565(60, 70, 90));
                draw_text_abs("PAUSE", 40, 34, ty, tile::rgb565(225, 225, 235), 1);
                let items = ["RESUME", "MAIN MENU", "RESET LEVEL", "QUIT"];
                let mut i = 0;
                while i < 4 {
                    let y = 50 + i as i32 * 10;
                    let colour = if i == self.pause_selected {
                        (255, 255, 80)
                    } else {
                        (210, 210, 220)
                    };
                    if i == self.pause_selected {
                        draw_text_abs(">", 32, y, ty, tile::rgb565(255, 255, 80), 1);
                    }
                    draw_text_abs(
                        items[i],
                        40,
                        y,
                        ty,
                        tile::rgb565(colour.0, colour.1, colour.2),
                        1,
                    );
                    i += 1;
                }
                draw_text_abs(
                    "ESC RESUME  ENTER MENU",
                    28,
                    86,
                    ty,
                    tile::rgb565(140, 150, 165),
                    1,
                );
            })?,
        }
        Ok(())
    }
}

fn draw_prologue_labels(ty: i32) {
    draw_text_abs(
        "E32 PROLOGUE RECONSTRUCTION",
        3,
        1,
        ty,
        tile::rgb565(200, 210, 225),
        1,
    );
    draw_text_abs(
        "ORIGINAL CINEMATIC UNAVAILABLE",
        3,
        10,
        ty,
        tile::rgb565(235, 160, 140),
        1,
    );
}

fn load_texture<'a>(pack: &Pack<'a>, hash: u32) -> Texture<'a> {
    Texture::from_body(hash, pack.body(hash).expect("texture missing")).expect("invalid texture")
}

#[main]
fn main() -> ! {
    let peripherals = esp_hal::init(esp_hal::Config::default().with_cpu_clock(CpuClock::max()));
    esp_println::println!(
        "E32 port boot cpu_mhz={} xtal_mhz={} pack_bytes={}",
        clock::cpu_clock().as_mhz(),
        clock::xtal_clock().as_mhz(),
        PORT_PACK.len()
    );
    let mut display = St7735::new(
        peripherals.SPI2,
        peripherals.GPIO18,
        peripherals.GPIO23,
        peripherals.GPIO27,
        peripherals.GPIO26,
        peripherals.GPIO25,
    )
    .expect("display SPI init failed");
    display.initialize().expect("display init failed");
    display
        .set_spi_frequency(20)
        .expect("display spi freq failed");

    let pack = Pack::new(PORT_PACK).expect("pack invalid");
    let menu_textures = MenuTextures {
        logo: load_texture(&pack, HASH_LOGO),
        small: load_texture(&pack, HASH_SMALL),
        wide: load_texture(&pack, HASH_WIDE),
    };
    let leon_textures = [
        load_texture(&pack, anim::LEON_HASHES[0]),
        load_texture(&pack, anim::LEON_HASHES[1]),
        load_texture(&pack, anim::LEON_HASHES[2]),
    ];
    let plane = load_texture(&pack, anim::PLANE_HASH);
    let anim = Anim::new(pack.body(ANIM_HASH).expect("anim missing")).expect("anim invalid");
    let text = TextPack::new(pack.body(TEXT_HASH).expect("text missing")).expect("text invalid");
    let dialogue = Dialogue::new(
        text,
        load_texture(&pack, LEON_PORTRAIT),
        load_texture(&pack, HUNNIGAN_PORTRAIT),
    );
    let game = Game::new(anim, leon_textures, plane).expect("idle clip missing");
    let capcom =
        Sprite::new(pack.body(CAPCOM_HASH).expect("capcom missing")).expect("capcom invalid");
    let airplay =
        Sprite::new(pack.body(AIRPLAY_HASH).expect("airplay missing")).expect("airplay invalid");

    let boot = make_boot(peripherals.GPIO0);
    let rx = make_uart_rx(peripherals.UART1, peripherals.GPIO3);
    let mut input = InputReader::new(boot, rx);
    let delay = Delay::new();
    let mut app = App {
        menu: Menu::new(),
        menu_textures,
        capcom,
        airplay,
        text,
        dialogue,
        game,
        state: State::Splash,
        splash_index: 0,
        splash_ms: 0,
        prologue_index: 0,
        prologue_ms: 0,
        title_ms: 0,
        pause_selected: 0,
        metrics: FrameMetrics::default(),
        stats: Stats::default(),
    };
    esp_println::println!("port_state=SPLASH");
    esp_println::println!(
        "port_assets menu=3 leon_tex=3 portraits=2 anim_clips={} anim_vertices={} anim_triangles={}",
        app.game_clip_count(),
        app.game_vertex_count(),
        app.game_triangle_count()
    );

    loop {
        delay.delay_millis(TICK_MS);
        input.tick(TICK_MS);
        let edges = input.take_edges();
        app.update(&mut input, &edges, TICK_MS);
        app.render(&mut display).expect("render failed");
    }
}

impl<'a> App<'a> {
    fn game_clip_count(&self) -> usize {
        self.game.clip_count()
    }
    fn game_vertex_count(&self) -> usize {
        self.game.vertex_count()
    }
    fn game_triangle_count(&self) -> usize {
        self.game.triangle_count()
    }
}
