#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod audio;
mod game;

use audio::Audio;
use eframe::egui::{self, Align2, Color32, Context, FontId, Id, Pos2, Rect, Sense, Stroke, Vec2};
use game::{Controls, Court, Game, GameColour, PaddleSize, Settings, SoundEvent};
use std::time::Duration;

const BLACK: Color32 = Color32::BLACK;
const SETUP_BACKGROUND: Color32 = Color32::from_rgb(30, 16, 12);
const CREAM: Color32 = Color32::from_rgb(244, 232, 193);
const MUTED: Color32 = Color32::from_rgb(208, 208, 208);
const SWITCH_FONT: &str = "righteous";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Screen {
    Setup,
    Game,
}

#[derive(Clone, Copy)]
enum Action {
    None,
    Start,
    Setup,
    TogglePause,
}

#[derive(Clone, Copy, Hash)]
enum SettingId {
    Players,
    Paddle,
    Angle,
    Speed,
    Scanlines,
    Controls,
    Colour,
    Autoserve,
}

struct PaddleApp {
    screen: Screen,
    settings: Settings,
    settings_banner: egui::TextureHandle,
    switch_plate: egui::TextureHandle,
    switch_lever: egui::TextureHandle,
    game: Option<Game>,
    notice: Option<String>,
    audio: Option<Audio>,
    audio_error: Option<String>,
    gilrs: Option<gilrs::Gilrs>,
    joystick_ids: Vec<gilrs::GamepadId>,
    joystick_south_pressed: Vec<bool>,
}

impl PaddleApp {
    fn new(ctx: &Context) -> Result<Self, Box<dyn std::error::Error + Send + Sync>> {
        let mut fonts = egui::FontDefinitions::default();
        fonts.font_data.insert(
            SWITCH_FONT.to_owned(),
            egui::FontData::from_static(include_bytes!("../assets/Righteous-Regular.ttf")),
        );
        fonts.families.insert(
            egui::FontFamily::Name(SWITCH_FONT.into()),
            vec![SWITCH_FONT.to_owned()],
        );
        ctx.set_fonts(fonts);

        let settings_banner = load_texture(
            ctx,
            "paddle76-settings-banner",
            include_bytes!("../assets/paddle76-banner-settings.png"),
        )?;
        let switch_plate = load_texture(
            ctx,
            "switch-plate",
            include_bytes!("../assets/switch-plate.png"),
        )?;
        let switch_lever = load_texture(
            ctx,
            "switch-lever",
            include_bytes!("../assets/switch-lever.png"),
        )?;
        let (audio, audio_error) = match Audio::new() {
            Ok(audio) => (Some(audio), None),
            Err(error) => {
                eprintln!("Audio initialization failed: {error}");
                (None, Some(error))
            }
        };
        Ok(Self {
            screen: Screen::Setup,
            settings: Settings::default(),
            settings_banner,
            switch_plate,
            switch_lever,
            game: None,
            notice: None,
            audio,
            audio_error,
            gilrs: None,
            joystick_ids: Vec::new(),
            joystick_south_pressed: Vec::new(),
        })
    }
}

impl PaddleApp {
    fn draw_settings_banner(
        &self,
        painter: &egui::Painter,
        rect: Rect,
        width_scale: f32,
        y_scale: f32,
    ) {
        let banner_size = self.settings_banner.size_vec2();
        let banner_width = rect.width() * width_scale;
        let banner_height = banner_width * banner_size.y / banner_size.x;
        let banner_rect = Rect::from_center_size(
            Pos2::new(rect.center().x, rect.top() + rect.height() * y_scale),
            Vec2::new(banner_width, banner_height),
        );
        painter.image(
            self.settings_banner.id(),
            banner_rect,
            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
            Color32::WHITE,
        );
    }

    fn begin_match(&mut self, size: Vec2) {
        if self.settings.controls == Controls::Joystick {
            match gilrs::Gilrs::new() {
                Ok(mut manager) => {
                    while manager.next_event().is_some() {}
                    let ids: Vec<_> = manager.gamepads().map(|(id, _)| id).collect();
                    if ids.len() < self.settings.players {
                        self.notice = Some(format!(
                            "Connect {} joystick{} before starting.",
                            self.settings.players,
                            if self.settings.players == 1 { "" } else { "s" }
                        ));
                        return;
                    }
                    self.joystick_ids = ids.into_iter().take(self.settings.players).collect();
                    self.joystick_south_pressed = vec![false; self.joystick_ids.len()];
                    self.gilrs = Some(manager);
                }
                Err(error) => {
                    self.notice = Some(format!("Joystick support unavailable: {error}"));
                    return;
                }
            }
        }

        self.notice = None;
        self.game = Some(Game::new(&self.settings, size.x.max(1.0), size.y.max(1.0)));
        self.screen = Screen::Game;
    }

    fn finish_match(&mut self) {
        self.game = None;
        self.screen = Screen::Setup;
        self.joystick_ids.clear();
        self.joystick_south_pressed.clear();
        self.gilrs = None;
    }

    fn tick_game(&mut self, ctx: &Context, size: Vec2) {
        let (escape, keyboard_serve, keyboard_replay, keyboard_left, keyboard_right) =
            ctx.input(|input| {
                let escape = input.key_pressed(egui::Key::Escape);
                let serve = input.key_pressed(egui::Key::Space);
                let replay = input.key_pressed(egui::Key::Enter);
                let keyboard_controls = self.settings.controls == Controls::Keyboard;
                let left = if keyboard_controls {
                    f32::from(input.key_down(egui::Key::S))
                        - f32::from(input.key_down(egui::Key::W))
                } else {
                    0.0
                };
                let right = if keyboard_controls && self.settings.players == 2 {
                    f32::from(input.key_down(egui::Key::ArrowDown))
                        - f32::from(input.key_down(egui::Key::ArrowUp))
                } else {
                    0.0
                };
                (escape, serve, replay, left, right)
            });

        let (joystick_left, joystick_right, joystick_action) = if self.settings.controls
            == Controls::Joystick
        {
            if let Some(manager) = self.gilrs.as_mut() {
                while manager.next_event().is_some() {}
                manager.inc();
                let states: Vec<_> = self
                    .joystick_ids
                    .iter()
                    .map(|id| {
                        let gamepad = manager.gamepad(*id);
                        let stick_y = gamepad.value(gilrs::Axis::LeftStickY);
                        let movement = gamepad_vertical_input(
                            stick_y,
                            gamepad.is_pressed(gilrs::Button::DPadUp),
                            gamepad.is_pressed(gilrs::Button::DPadDown),
                        );
                        (movement, gamepad.is_pressed(gilrs::Button::South))
                    })
                    .collect();
                let action = states
                    .iter()
                    .zip(&self.joystick_south_pressed)
                    .any(|((_, pressed), was_pressed)| *pressed && !was_pressed);
                self.joystick_south_pressed = states.iter().map(|(_, pressed)| *pressed).collect();
                (
                    states.first().map_or(0.0, |(movement, _)| *movement),
                    if self.settings.players == 2 {
                        states.get(1).map_or(0.0, |(movement, _)| *movement)
                    } else {
                        0.0
                    },
                    action,
                )
            } else {
                self.joystick_south_pressed.fill(false);
                (0.0, 0.0, false)
            }
        } else {
            self.joystick_south_pressed.fill(false);
            (0.0, 0.0, false)
        };

        let (left, right) = if self.settings.controls == Controls::Joystick {
            (joystick_left, joystick_right)
        } else {
            (keyboard_left, keyboard_right)
        };

        let serve = keyboard_serve || joystick_action;
        let replay = keyboard_replay || joystick_action;
        let Some(game) = self.game.as_mut() else {
            return;
        };
        game.resize(size.x, size.y);

        if escape {
            self.finish_match();
            return;
        }
        if game.game_over {
            if replay {
                game.reset_match(&self.settings);
            }
            return;
        }
        if game.is_paused() {
            return;
        }
        if serve {
            game.serve(&self.settings);
        }

        let dt = ctx.input(|input| input.stable_dt);
        let sound_events = game.tick(&self.settings, dt, left, right);
        for event in sound_events {
            self.play_sound(event);
        }
    }

    fn play_sound(&mut self, event: SoundEvent) {
        let result = match self.audio.as_ref() {
            Some(audio) => audio.play(event),
            None => return,
        };
        if let Err(error) = result {
            eprintln!("Audio playback failed: {error}");
            self.audio_error = Some(error);
            self.audio = None;
        }
    }

    fn draw_setup(&mut self, ui: &mut egui::Ui, rect: Rect) -> Action {
        let painter = ui.painter().clone();
        self.draw_settings_banner(&painter, rect, 0.24, 0.10);
        painter.text(
            Pos2::new(rect.center().x, rect.top() + rect.height() * 0.235),
            Align2::CENTER_CENTER,
            "GAME SETUP",
            FontId::proportional(24.0),
            CREAM,
        );

        let gap_x = 12.0;
        let gap_y = 14.0;
        let grid_width = (rect.width().min(840.0) - 32.0).max(0.0);
        let cell_width = (grid_width - gap_x * 3.0) / 4.0;
        let grid_left = rect.center().x - grid_width / 2.0;
        let grid_top = rect.top() + rect.height() * 0.31;
        let grid_bottom = rect.top() + rect.height() * 0.81;
        let card_height = ((grid_bottom - grid_top - gap_y) / 2.0).max(0.0);

        let mut action = Action::None;
        for (index, id) in [
            SettingId::Players,
            SettingId::Paddle,
            SettingId::Angle,
            SettingId::Speed,
            SettingId::Scanlines,
            SettingId::Controls,
            SettingId::Colour,
            SettingId::Autoserve,
        ]
        .into_iter()
        .enumerate()
        {
            let row = index / 4;
            let column = index % 4;
            let left = grid_left + column as f32 * (cell_width + gap_x);
            let top = grid_top + row as f32 * (card_height + gap_y);
            let card_rect =
                Rect::from_min_size(Pos2::new(left, top), Vec2::new(cell_width, card_height));
            painter.rect_filled(card_rect, 6.0, Color32::from_rgb(43, 29, 22));
            painter.rect_stroke(
                card_rect,
                6.0,
                Stroke::new(1.0_f32, Color32::from_rgb(91, 69, 45)),
            );
            let title = setting_title(id);
            painter.text(
                Pos2::new(card_rect.center().x, top + 14.0),
                Align2::CENTER_CENTER,
                title,
                FontId::new(11.0, egui::FontFamily::Name(SWITCH_FONT.into())),
                MUTED,
            );
            let slider_rect = Rect::from_min_max(
                Pos2::new(left + 4.0, top + 25.0),
                Pos2::new(left + cell_width - 4.0, top + card_height - 4.0),
            );
            let selected = self.setting_value(id);
            if let Some(new_value) = draw_setting_slider(
                ui,
                slider_rect,
                id,
                setting_choices(id),
                selected,
                &self.switch_plate,
                &self.switch_lever,
            ) {
                self.set_setting(id, new_value);
                self.notice = None;
            }
        }

        let notice = self.notice.as_deref().or_else(|| {
            self.audio_error
                .as_ref()
                .map(|_| "Sound output unavailable; see terminal for details.")
        });
        if let Some(notice) = notice {
            painter.text(
                Pos2::new(rect.center().x, rect.top() + rect.height() * 0.855),
                Align2::CENTER_CENTER,
                notice,
                FontId::proportional(14.0),
                Color32::from_rgb(255, 120, 100),
            );
        }
        let start_rect = Rect::from_center_size(
            Pos2::new(rect.center().x, rect.top() + rect.height() * 0.93),
            Vec2::new(170.0, 42.0),
        );
        if ui
            .put(
                start_rect,
                egui::Button::new(
                    egui::RichText::new("Start Game")
                        .size(14.0)
                        .family(egui::FontFamily::Name(SWITCH_FONT.into()))
                        .strong()
                        .color(CREAM),
                )
                .fill(Color32::from_rgb(36, 36, 36))
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(80, 68, 46))),
            )
            .clicked()
        {
            action = Action::Start;
        }
        action
    }

    fn draw_game(&mut self, ui: &mut egui::Ui, rect: Rect) -> Action {
        let Some(game) = self.game.as_ref() else {
            return Action::Setup;
        };
        let painter = ui.painter().clone();
        let court = Court::new(rect.width(), rect.height(), &self.settings);
        let scale = rect.width() / 800.0;
        let color = game_colour(self.settings.colour);
        let center_x = rect.center().x;
        if self.audio_error.is_some() {
            painter.text(
                Pos2::new(center_x, rect.top() + rect.height() * 0.12),
                Align2::CENTER_CENTER,
                "SOUND OUTPUT UNAVAILABLE",
                FontId::new(12.0 * scale, egui::FontFamily::Name(SWITCH_FONT.into())),
                Color32::from_rgb(255, 120, 100),
            );
        }
        let top = rect.top() + court.top;
        let bottom = rect.top() + court.bottom;

        let mut dash_y = top;
        while dash_y < bottom {
            painter.line_segment(
                [
                    Pos2::new(center_x, dash_y),
                    Pos2::new(center_x, (dash_y + 8.0 * scale).min(bottom)),
                ],
                Stroke::new(4.0 * scale, Color32::from_rgb(86, 86, 86)),
            );
            dash_y += 18.0 * scale;
        }

        let paddle_half = court.paddle_height / 2.0;
        let left = Rect::from_min_max(
            Pos2::new(
                rect.left() + court.left_x,
                rect.top() + game.left_y - paddle_half,
            ),
            Pos2::new(
                rect.left() + court.left_x + court.paddle_width,
                rect.top() + game.left_y + paddle_half,
            ),
        );
        let right = Rect::from_min_max(
            Pos2::new(
                rect.left() + court.right_x,
                rect.top() + game.right_y - paddle_half,
            ),
            Pos2::new(
                rect.left() + court.right_x + court.paddle_width,
                rect.top() + game.right_y + paddle_half,
            ),
        );
        painter.rect_filled(left, 0.0, color);
        painter.rect_filled(right, 0.0, color);

        if !game.game_over {
            let radius = court.ball_radius;
            let ball = Rect::from_center_size(
                Pos2::new(rect.left() + game.ball_x, rect.top() + game.ball_y),
                Vec2::splat(radius * 2.0),
            );
            painter.rect_filled(ball, 0.0, color);
        }

        let left_label = if self.settings.players == 2 {
            "PLAYER 1"
        } else {
            "YOU"
        };
        let right_label = if self.settings.players == 2 {
            "PLAYER 2"
        } else {
            "COMPUTER"
        };
        let score_font = FontId::new(
            (rect.width() * 0.0325).max(10.0),
            egui::FontFamily::Name(SWITCH_FONT.into()),
        );
        painter.text(
            Pos2::new(
                rect.left() + rect.width() * 0.25,
                rect.top() + rect.height() * 0.07,
            ),
            Align2::CENTER_CENTER,
            format!("{left_label}  {}", game.left_score),
            score_font.clone(),
            color,
        );
        painter.text(
            Pos2::new(
                rect.left() + rect.width() * 0.75,
                rect.top() + rect.height() * 0.07,
            ),
            Align2::CENTER_CENTER,
            format!("{right_label}  {}", game.right_score),
            score_font,
            color,
        );

        let mut action = Action::None;
        if game.game_over {
            let replay_prompt = if self.settings.controls == Controls::Joystick {
                "PRESS SOUTH / ENTER TO PLAY AGAIN"
            } else {
                "PRESS ENTER TO PLAY AGAIN"
            };
            painter.text(
                rect.center(),
                Align2::CENTER_CENTER,
                format!("{} WINS\n{replay_prompt}", game.winner),
                FontId::new(
                    (rect.width() * 0.04).max(14.0),
                    egui::FontFamily::Name(SWITCH_FONT.into()),
                ),
                color,
            );
        } else if game.is_paused() {
            painter.text(
                rect.center(),
                Align2::CENTER_CENTER,
                "PAUSED",
                FontId::new(
                    (rect.width() * 0.04).max(14.0),
                    egui::FontFamily::Name(SWITCH_FONT.into()),
                ),
                color,
            );
        } else if game.waiting_to_serve() {
            painter.text(
                Pos2::new(rect.center().x, rect.top() + rect.height() * 0.78),
                Align2::CENTER_CENTER,
                "PRESS SOUTH OR SPACE TO SERVE",
                FontId::new(
                    (rect.width() * 0.018).max(10.0),
                    egui::FontFamily::Name(SWITCH_FONT.into()),
                ),
                MUTED,
            );
        }

        let controls_y = rect.top() + rect.height() * 0.95;
        let mut labels = match (self.settings.controls, self.settings.players) {
            (Controls::Joystick, _) => Vec::new(),
            (Controls::Keyboard, 2) => vec!["P1: W/S  |  P2: UP/DOWN"],
            _ => Vec::new(),
        };
        if !game.game_over {
            labels.push(if game.is_paused() {
                "P:Resume"
            } else {
                "P:Pause"
            });
        }
        labels.push("ESC: SETUP");
        let total_width = labels
            .iter()
            .map(|label| (label.len() as f32 * 7.0 + 32.0) * scale)
            .sum::<f32>()
            + (labels.len().saturating_sub(1) as f32 * 6.0 * scale);
        let mut x = center_x - total_width / 2.0;
        for label in labels {
            let width = (label.len() as f32 * 7.0 + 32.0) * scale;
            let button_rect = Rect::from_center_size(
                Pos2::new(x + width / 2.0, controls_y),
                Vec2::new(width, 32.0 * scale),
            );
            if ui
                .put(
                    button_rect,
                    egui::Button::new(
                        egui::RichText::new(label)
                            .size((rect.width() * 0.014).max(8.0))
                            .family(egui::FontFamily::Name(SWITCH_FONT.into()))
                            .strong()
                            .color(CREAM),
                    )
                    .fill(Color32::from_rgb(36, 36, 36))
                    .stroke(Stroke::new(1.0_f32, Color32::from_rgb(80, 80, 80))),
                )
                .clicked()
            {
                action = if label == "P:Pause" || label == "P:Resume" {
                    Action::TogglePause
                } else if label.starts_with("ESC") {
                    Action::Setup
                } else {
                    Action::None
                };
            }
            x += width + 6.0 * scale;
        }
        action
    }

    fn setting_value(&self, id: SettingId) -> usize {
        match id {
            SettingId::Players => self.settings.players - 1,
            SettingId::Paddle => usize::from(self.settings.paddle_size == PaddleSize::Large),
            SettingId::Angle => usize::from(self.settings.angle_degrees > 20.0),
            SettingId::Speed => usize::from(self.settings.fast),
            SettingId::Scanlines => usize::from(!self.settings.scanlines),
            SettingId::Controls => usize::from(self.settings.controls == Controls::Joystick),
            SettingId::Colour => match self.settings.colour {
                GameColour::White => 0,
                GameColour::Green => 1,
                GameColour::Amber => 2,
            },
            SettingId::Autoserve => usize::from(!self.settings.autoserve),
        }
    }

    fn set_setting(&mut self, id: SettingId, value: usize) {
        match id {
            SettingId::Players => self.settings.players = value + 1,
            SettingId::Paddle => {
                self.settings.paddle_size = if value == 0 {
                    PaddleSize::Small
                } else {
                    PaddleSize::Large
                }
            }
            SettingId::Angle => self.settings.angle_degrees = if value == 0 { 20.0 } else { 40.0 },
            SettingId::Speed => self.settings.fast = value != 0,
            SettingId::Scanlines => self.settings.scanlines = value == 0,
            SettingId::Controls => {
                self.settings.controls = if value == 0 {
                    Controls::Keyboard
                } else {
                    Controls::Joystick
                }
            }
            SettingId::Colour => {
                self.settings.colour = match value {
                    1 => GameColour::Green,
                    2 => GameColour::Amber,
                    _ => GameColour::White,
                }
            }
            SettingId::Autoserve => self.settings.autoserve = value == 0,
        }
    }
}

impl eframe::App for PaddleApp {
    fn update(&mut self, ctx: &Context, _frame: &mut eframe::Frame) {
        let mut action = Action::None;
        let mut game_size = Vec2::ZERO;
        egui::CentralPanel::default()
            .frame(egui::Frame::none().fill(BLACK))
            .show(ctx, |ui| {
                let rect = ui.max_rect();
                let game_rect = gameplay_rect(rect);
                game_size = game_rect.size();
                if self.screen == Screen::Game {
                    self.tick_game(ctx, game_size);
                }
                let background = if self.screen == Screen::Setup {
                    SETUP_BACKGROUND
                } else {
                    BLACK
                };
                ui.painter().rect_filled(rect, 0.0, background);
                if self.screen == Screen::Game && self.settings.scanlines {
                    draw_scanlines(ui.painter(), game_rect, ui.ctx().pixels_per_point());
                }
                action = match self.screen {
                    Screen::Setup => self.draw_setup(ui, rect),
                    Screen::Game => self.draw_game(ui, game_rect),
                };
            });

        match action {
            Action::Start => self.begin_match(game_size),
            Action::Setup => self.finish_match(),
            Action::TogglePause => {
                if let Some(game) = self.game.as_mut() {
                    game.toggle_pause();
                }
            }
            Action::None => {}
        }

        if self.screen == Screen::Game {
            ctx.request_repaint_after(Duration::from_millis(16));
        }
    }
}

fn gameplay_rect(rect: Rect) -> Rect {
    let width = rect.width().min(rect.height() * 16.0 / 9.0);
    Rect::from_center_size(rect.center(), Vec2::new(width, width * 9.0 / 16.0))
}

fn setting_title(id: SettingId) -> &'static str {
    match id {
        SettingId::Players => "PLAYER MODE",
        SettingId::Paddle => "PADDLE SIZE",
        SettingId::Angle => "BALL ANGLE",
        SettingId::Speed => "GAME SPEED",
        SettingId::Scanlines => "SCANLINES",
        SettingId::Controls => "CONTROLS",
        SettingId::Colour => "GAME COLOUR",
        SettingId::Autoserve => "AUTO SERVE",
    }
}

fn setting_choices(id: SettingId) -> &'static [&'static str] {
    match id {
        SettingId::Players => &["PLAYER 1", "PLAYER 2"],
        SettingId::Paddle => &["SMALL", "LARGE"],
        SettingId::Angle => &["20 DEGREES", "40 DEGREES"],
        SettingId::Speed => &["SLOW", "FAST"],
        SettingId::Scanlines => &["ON", "OFF"],
        SettingId::Controls => &["KEYBOARD", "JOYSTICK"],
        SettingId::Colour => &["WHITE", "GREEN", "AMBER"],
        SettingId::Autoserve => &["YES", "NO"],
    }
}

fn load_texture(
    ctx: &Context,
    name: &str,
    bytes: &[u8],
) -> Result<egui::TextureHandle, image::ImageError> {
    let rgba = image::load_from_memory(bytes)?.to_rgba8();
    let size = [rgba.width() as usize, rgba.height() as usize];
    let image = egui::ColorImage::from_rgba_unmultiplied(size, rgba.as_raw());
    Ok(ctx.load_texture(name, image, egui::TextureOptions::LINEAR))
}

fn draw_setting_slider(
    ui: &mut egui::Ui,
    rect: Rect,
    id: SettingId,
    choices: &[&str],
    selected: usize,
    plate_texture: &egui::TextureHandle,
    lever_texture: &egui::TextureHandle,
) -> Option<usize> {
    let response = ui.interact(rect, Id::new(("setting", id)), Sense::click_and_drag());
    let painter = ui.painter();
    let scale = rect.height() / 136.0;
    let plate_height = 96.0 * scale;
    let plate_rect = Rect::from_center_size(
        rect.center(),
        Vec2::new(plate_height * 365.0 / 978.0, plate_height),
    );
    let lever_size = Vec2::splat(plate_rect.width() * 185.0 / 365.0);
    let track_top = plate_rect.top() + plate_height * 0.13 + lever_size.y / 2.0;
    let track_bottom = plate_rect.top() + plate_height * 0.84 - lever_size.y / 2.0;
    let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
    painter.image(plate_texture.id(), plate_rect, uv, Color32::WHITE);

    let positions: Vec<f32> = if choices.len() == 1 {
        vec![track_top]
    } else {
        (0..choices.len())
            .map(|index| {
                track_top + index as f32 * (track_bottom - track_top) / (choices.len() - 1) as f32
            })
            .collect()
    };
    for (index, label) in choices.iter().enumerate() {
        let (position, align) = if index == 0 {
            (
                Pos2::new(rect.center().x, rect.top() + 8.0 * scale),
                Align2::CENTER_CENTER,
            )
        } else if index == choices.len() - 1 {
            (
                Pos2::new(rect.center().x, rect.bottom() - 8.0 * scale),
                Align2::CENTER_CENTER,
            )
        } else {
            (
                Pos2::new(plate_rect.left() - 3.0 * scale, positions[index]),
                Align2::RIGHT_CENTER,
            )
        };
        let color = if index == selected {
            Color32::from_rgb(255, 225, 163)
        } else {
            Color32::from_rgb(156, 135, 96)
        };
        painter.text(
            position,
            align,
            *label,
            FontId::new(
                (9.0 * scale).max(7.0),
                egui::FontFamily::Name(SWITCH_FONT.into()),
            ),
            color,
        );
    }

    let knob_y = positions[selected.min(positions.len() - 1)];
    let knob = Rect::from_center_size(Pos2::new(rect.center().x, knob_y), lever_size);
    painter.image(lever_texture.id(), knob, uv, Color32::WHITE);

    if response.dragged() || response.clicked() {
        if let Some(pos) = response.interact_pointer_pos() {
            let selected = positions
                .iter()
                .enumerate()
                .min_by(|(_, a), (_, b)| (pos.y - **a).abs().total_cmp(&(pos.y - **b).abs()))
                .map(|(index, _)| index);
            return selected;
        }
    }
    None
}

fn draw_scanlines(painter: &egui::Painter, rect: Rect, pixels_per_point: f32) {
    let pixels_per_point = pixels_per_point.max(f32::EPSILON);
    let pixel_height = 1.0 / pixels_per_point;
    let color = Color32::from_gray(32);
    let mut y = (rect.top() * pixels_per_point).ceil() / pixels_per_point;
    while y < rect.bottom() {
        let line = Rect::from_min_max(
            Pos2::new(rect.left(), y),
            Pos2::new(rect.right(), (y + pixel_height).min(rect.bottom())),
        );
        painter.rect_filled(line, 0.0, color);
        y += pixel_height * 2.0;
    }
}

fn game_colour(colour: GameColour) -> Color32 {
    let (r, g, b) = colour.rgb();
    Color32::from_rgb(r, g, b)
}

fn gamepad_vertical_input(stick_y: f32, dpad_up: bool, dpad_down: bool) -> f32 {
    let stick_y = -stick_y;
    if stick_y.abs() > 0.18 {
        stick_y
    } else {
        f32::from(dpad_down) - f32::from(dpad_up)
    }
}

fn main() -> eframe::Result<()> {
    let icon = eframe::icon_data::from_png_bytes(include_bytes!("../assets/paddle76-icon.png"))
        .expect("embedded Paddle '76 icon must be a valid PNG");
    let app_id = if std::env::var_os("SNAP").is_some() {
        "paddle-76"
    } else {
        "io.github.felthamn136.Paddle76"
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Paddle '76")
            .with_app_id(app_id)
            .with_icon(icon)
            .with_inner_size([960.0, 540.0])
            .with_min_inner_size([640.0, 480.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Paddle '76",
        options,
        Box::new(|creation_context| Ok(Box::new(PaddleApp::new(&creation_context.egui_ctx)?))),
    )
}

#[cfg(test)]
mod joystick_tests {
    use super::gamepad_vertical_input;

    #[test]
    fn gamepad_directions_match_game_coordinates() {
        assert_eq!(gamepad_vertical_input(0.8, false, false), -0.8);
        assert_eq!(gamepad_vertical_input(-0.8, false, false), 0.8);
        assert_eq!(gamepad_vertical_input(0.0, true, false), -1.0);
        assert_eq!(gamepad_vertical_input(0.0, false, true), 1.0);
    }
}

#[cfg(test)]
mod layout_tests {
    use super::{gameplay_rect, Pos2, Rect, Vec2};

    #[test]
    fn gameplay_fits_and_centers_on_wide_tall_and_four_by_three_windows() {
        for (window, expected) in [
            (Vec2::new(1920.0, 1080.0), Vec2::new(1920.0, 1080.0)),
            (Vec2::new(1080.0, 1920.0), Vec2::new(1080.0, 607.5)),
            (Vec2::new(800.0, 600.0), Vec2::new(800.0, 450.0)),
            (Vec2::new(2560.0, 1080.0), Vec2::new(1920.0, 1080.0)),
        ] {
            let bounds = Rect::from_min_size(Pos2::new(25.0, 40.0), window);
            let game = gameplay_rect(bounds);
            assert_eq!(game.size(), expected);
            assert_eq!(game.center(), bounds.center());
            assert_eq!(game.width() * 9.0, game.height() * 16.0);
            assert!(bounds.contains_rect(game));
        }
    }
}
