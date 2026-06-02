use eframe::egui;
use eframe::egui::{Color32, FontId, Pos2, Rect, Stroke, Vec2, Align2};
use std::time::{Duration, Instant};
use crate::game::{GameMode, GameSession, Response, StimColor};

const STIM_DUR: Duration = Duration::from_millis(2500);
const ISI_DUR:  Duration = Duration::from_millis(500);

fn stim_color(c: StimColor) -> Color32 {
    match c {
        StimColor::Red =>     Color32::from_rgb(220, 55, 55),
        StimColor::Green =>   Color32::from_rgb(55, 200, 75),
        StimColor::Blue =>    Color32::from_rgb(55, 105, 230),
        StimColor::Yellow =>  Color32::from_rgb(230, 200, 45),
        StimColor::Cyan =>    Color32::from_rgb(45, 210, 230),
        StimColor::Magenta => Color32::from_rgb(190, 55, 230),
    }
}

enum DisplayState {
    Stimulus { timer: Instant, response: Response },
    ISI { timer: Instant },
}

enum Screen {
    Menu,
    Playing { session: GameSession, display: DisplayState },
    Summary { mode: GameMode, n_level: usize, score: usize, max: usize, passed: bool },
}

pub struct NBackApp {
    screen: Screen,
    mode_n_levels: [usize; 4],
}

impl NBackApp {
    pub fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        Self { screen: Screen::Menu, mode_n_levels: [2, 2, 2, 2] }
    }

    fn mode_index(mode: GameMode) -> usize {
        match mode { GameMode::Dual => 0, GameMode::Triple => 1, GameMode::Quad => 2, GameMode::Spatial3D => 3 }
    }

    fn draw_grid(painter: &egui::Painter, origin: Pos2, cell: f32, pos: usize, letter: char, color: Color32) {
        for row in 0..3usize {
            for col in 0..3usize {
                let idx = row * 3 + col;
                let x = origin.x + col as f32 * (cell + 4.0);
                let y = origin.y + row as f32 * (cell + 4.0);
                let rect = Rect::from_min_size(Pos2::new(x, y), Vec2::splat(cell));
                if idx == pos {
                    painter.rect_filled(rect, 8.0, color);
                    painter.text(rect.center(), Align2::CENTER_CENTER,
                        String::from(letter), FontId::proportional(cell * 0.48), Color32::from_rgb(10, 10, 20));
                } else {
                    painter.rect_filled(rect, 8.0, Color32::from_rgb(30, 30, 48));
                    painter.rect_stroke(rect, 8.0, Stroke::new(1.0, Color32::from_rgb(50, 50, 72)));
                }
            }
        }
    }
}

impl eframe::App for NBackApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        ctx.request_repaint_after(Duration::from_millis(16));

        // --- State transitions ---
        let mut next_screen: Option<Screen> = None;

        if let Screen::Playing { session, display } = &mut self.screen {
            match display {
                DisplayState::Stimulus { timer, response } => {
                    // Handle key input
                    let mode = session.mode;
                    ctx.input(|i| {
                        if i.key_pressed(egui::Key::P) { response.position = !response.position; }
                        if i.key_pressed(egui::Key::L) { response.letter   = !response.letter;   }
                        if matches!(mode, GameMode::Triple | GameMode::Quad | GameMode::Spatial3D) {
                            if i.key_pressed(egui::Key::C) { response.color = !response.color; }
                        }
                        if matches!(mode, GameMode::Quad) {
                            if i.key_pressed(egui::Key::N) { response.number = !response.number; }
                        }
                    });

                    if timer.elapsed() >= STIM_DUR {
                        let r = std::mem::take(response);
                        session.advance(r);
                        if session.is_done() {
                            let (s, m) = session.calculate_score();
                            let p = session.passed();
                            next_screen = Some(Screen::Summary {
                                mode: session.mode, n_level: session.n_level,
                                score: s, max: m, passed: p,
                            });
                        } else {
                            *display = DisplayState::ISI { timer: Instant::now() };
                        }
                    }
                }
                DisplayState::ISI { timer } => {
                    if timer.elapsed() >= ISI_DUR {
                        *display = DisplayState::Stimulus { timer: Instant::now(), response: Response::default() };
                    }
                }
            }
        }

        // Escape to menu from playing
        let esc = ctx.input(|i| i.key_pressed(egui::Key::Escape));
        if esc {
            if matches!(&self.screen, Screen::Playing { .. }) {
                next_screen = Some(Screen::Menu);
            }
        }

        // Summary: go back
        if let Screen::Summary { .. } = &self.screen {
            let go = ctx.input(|i| i.key_pressed(egui::Key::Enter) || i.key_pressed(egui::Key::Space) || i.key_pressed(egui::Key::Escape));
            if go { next_screen = Some(Screen::Menu); }
        }

        if let Some(ns) = next_screen {
            // Update n_levels if finishing a session
            if let Screen::Summary { mode, n_level, passed, .. } = &ns {
                let mi = Self::mode_index(*mode);
                if *passed && *n_level == self.mode_n_levels[mi] {
                    self.mode_n_levels[mi] = (self.mode_n_levels[mi] + 1).min(10);
                }
            }
            self.screen = ns;
        }

        // --- Rendering ---
        let bg = Color32::from_rgb(8, 8, 18);

        match &self.screen {
            Screen::Menu => {
                let mut start_mode: Option<GameMode> = None;
                egui::CentralPanel::default()
                    .frame(egui::Frame::none().fill(bg))
                    .show(ctx, |ui| {
                        ui.vertical_centered(|ui| {
                            ui.add_space(60.0);
                            ui.label(egui::RichText::new("BRAIN OVERCLOCK PROTOCOL")
                                .font(FontId::proportional(32.0))
                                .color(Color32::from_rgb(55, 200, 230)));
                            ui.add_space(8.0);
                            ui.label(egui::RichText::new("N-Back Cognitive Training")
                                .font(FontId::proportional(15.0))
                                .color(Color32::from_rgb(90, 90, 130)));
                            ui.add_space(50.0);

                            let items: &[(GameMode, &str, &str, Color32)] = &[
                                (GameMode::Dual,      "Phase 1: Dual N-Back",    "Pos + Letter",                  Color32::from_rgb(55, 200, 200)),
                                (GameMode::Triple,    "Phase 2: Triple N-Back",  "Pos + Letter + Color",          Color32::from_rgb(155, 75, 230)),
                                (GameMode::Quad,      "Phase 3: Quad N-Back",    "Pos + Letter + Color + Number", Color32::from_rgb(75, 115, 230)),
                                (GameMode::Spatial3D, "Phase 4: 3D Spatial",     "3D-Pos + Letter + Color",       Color32::from_rgb(55, 185, 95)),
                            ];

                            for (mode, name, desc, color) in items.iter().copied() {
                                let n = self.mode_n_levels[Self::mode_index(mode)];
                                let btn_label = format!("  {}  [{}]  ", name, n);
                                let btn = egui::Button::new(
                                    egui::RichText::new(btn_label).font(FontId::proportional(17.0)).color(color)
                                )
                                .min_size(Vec2::new(400.0, 52.0))
                                .fill(Color32::from_rgb(18, 20, 32))
                                .stroke(Stroke::new(1.5, color));

                                if ui.add(btn).clicked() {
                                    start_mode = Some(mode);
                                }
                                ui.label(egui::RichText::new(desc)
                                    .font(FontId::monospace(12.0))
                                    .color(Color32::from_rgb(90, 90, 115)));
                                ui.add_space(14.0);
                            }

                            ui.add_space(30.0);
                            ui.label(egui::RichText::new("P = Position  L = Letter  C = Color  N = Number  |  Esc = Menu")
                                .font(FontId::monospace(12.0))
                                .color(Color32::from_rgb(65, 65, 90)));
                        });
                    });

                if let Some(mode) = start_mode {
                    let n = self.mode_n_levels[Self::mode_index(mode)];
                    self.screen = Screen::Playing {
                        session: GameSession::new(mode, n),
                        display: DisplayState::Stimulus { timer: Instant::now(), response: Response::default() },
                    };
                }
            }

            Screen::Playing { session, display } => {
                let avail = ctx.available_rect();
                let aw = avail.width();
                let ah = avail.height();

                egui::CentralPanel::default()
                    .frame(egui::Frame::none().fill(bg))
                    .show(ctx, |ui| {
                        let painter = ui.painter();

                        // --- Header ---
                        let mode_name = match session.mode {
                            GameMode::Dual =>      "DUAL N-BACK",
                            GameMode::Triple =>    "TRIPLE N-BACK",
                            GameMode::Quad =>      "QUAD N-BACK",
                            GameMode::Spatial3D => "3D SPATIAL",
                        };
                        let hdr = format!("{} | {}-Back | Round {}/{}",
                            mode_name, session.n_level,
                            session.current_round.min(session.total_rounds()),
                            session.total_rounds());
                        painter.text(
                            Pos2::new(aw / 2.0, 22.0), Align2::CENTER_CENTER,
                            hdr, FontId::monospace(13.0), Color32::from_rgb(110, 110, 150),
                        );

                        // Progress bar
                        let prog = session.current_round as f32 / session.total_rounds() as f32;
                        let pb = Rect::from_min_size(Pos2::new(20.0, 40.0), Vec2::new(aw - 40.0, 5.0));
                        painter.rect_filled(pb, 2.0, Color32::from_rgb(25, 25, 40));
                        painter.rect_filled(
                            Rect::from_min_size(pb.min, Vec2::new(pb.width() * prog.min(1.0), 5.0)),
                            2.0, Color32::from_rgb(55, 175, 215),
                        );

                        // Timer bar (only during Stimulus)
                        if let DisplayState::Stimulus { timer, .. } = display {
                            let t = 1.0 - (timer.elapsed().as_secs_f32() / STIM_DUR.as_secs_f32()).min(1.0);
                            let tb = Rect::from_min_size(Pos2::new(20.0, 48.0), Vec2::new(aw - 40.0, 4.0));
                            painter.rect_filled(tb, 1.0, Color32::from_rgb(18, 18, 30));
                            let tc = if t > 0.5 { Color32::from_rgb(55, 215, 95) }
                                     else if t > 0.25 { Color32::from_rgb(215, 195, 45) }
                                     else { Color32::from_rgb(215, 55, 55) };
                            painter.rect_filled(
                                Rect::from_min_size(tb.min, Vec2::new(tb.width() * t, 4.0)),
                                1.0, tc,
                            );
                        }

                        // --- Stimulus area ---
                        let stim_area_top = 70.0f32;

                        if let DisplayState::Stimulus { .. } = display {
                            if let Some(stim) = session.current_stimulus() {
                                let sc = stim_color(stim.color);

                                match session.mode {
                                    GameMode::Spatial3D => {
                                        // 3 grids side by side
                                        let slice_cell = 42.0f32;
                                        let slice_w = 3.0 * slice_cell + 2.0 * 4.0;
                                        let total_w = 3.0 * slice_w + 2.0 * 24.0;
                                        let sx = (aw - total_w) / 2.0;
                                        let sy = stim_area_top + 30.0;
                                        let labels = ["FRONT (Z=0)", "CENTER (Z=1)", "BACK (Z=2)"];
                                        for z in 0..3usize {
                                            let zx = sx + z as f32 * (slice_w + 24.0);
                                            painter.text(
                                                Pos2::new(zx + slice_w / 2.0, sy - 18.0),
                                                Align2::CENTER_CENTER, labels[z],
                                                FontId::monospace(11.0), Color32::from_rgb(75, 75, 105),
                                            );
                                            for row in 0..3usize {
                                                for col in 0..3usize {
                                                    let is_t = z == stim.z && row == stim.y && col == stim.x;
                                                    let rx = zx + col as f32 * (slice_cell + 4.0);
                                                    let ry = sy + row as f32 * (slice_cell + 4.0);
                                                    let rect = Rect::from_min_size(Pos2::new(rx, ry), Vec2::splat(slice_cell));
                                                    if is_t {
                                                        painter.rect_filled(rect, 7.0, sc);
                                                        painter.text(rect.center(), Align2::CENTER_CENTER,
                                                            String::from(stim.letter),
                                                            FontId::proportional(slice_cell * 0.45),
                                                            Color32::from_rgb(10, 10, 20));
                                                    } else {
                                                        painter.rect_filled(rect, 7.0, Color32::from_rgb(28, 28, 44));
                                                        painter.rect_stroke(rect, 7.0, Stroke::new(1.0, Color32::from_rgb(44, 44, 65)));
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    _ => {
                                        let cell = 78.0f32;
                                        let grid_w = 3.0 * cell + 2.0 * 4.0;
                                        let gx = (aw - grid_w) / 2.0;
                                        let gy = stim_area_top + 20.0;
                                        Self::draw_grid(painter, Pos2::new(gx, gy), cell, stim.position, stim.letter, sc);

                                        if matches!(session.mode, GameMode::Quad) {
                                            painter.text(
                                                Pos2::new(aw / 2.0, gy + grid_w + 22.0),
                                                Align2::CENTER_CENTER,
                                                format!("NUMBER:  {}", stim.number),
                                                FontId::proportional(22.0),
                                                Color32::from_rgb(55, 200, 230),
                                            );
                                        }
                                    }
                                }
                            }
                        } else {
                            // ISI - blank
                            painter.text(
                                Pos2::new(aw / 2.0, ah / 2.0),
                                Align2::CENTER_CENTER, "+",
                                FontId::proportional(36.0), Color32::from_rgb(60, 60, 85),
                            );
                        }

                        // --- Response buttons (bottom) ---
                        let btn_y = ah - 95.0;
                        if let DisplayState::Stimulus { response, .. } = display {
                            let keys: &[(&str, bool, &str)] = match session.mode {
                                GameMode::Dual =>
                                    &[("P", response.position, "Pos"), ("L", response.letter, "Letter")],
                                GameMode::Triple | GameMode::Spatial3D =>
                                    &[("P", response.position, "Pos"), ("L", response.letter, "Letter"), ("C", response.color, "Color")],
                                GameMode::Quad =>
                                    &[("P", response.position, "Pos"), ("L", response.letter, "Letter"), ("C", response.color, "Color"), ("N", response.number, "Num")],
                            };
                            let n_k = keys.len();
                            let bw = 85.0f32;
                            let gap = 14.0f32;
                            let total_bw = n_k as f32 * bw + (n_k - 1) as f32 * gap;
                            let bx0 = (aw - total_bw) / 2.0;
                            for (i, (key, active, label)) in keys.iter().enumerate() {
                                let bx = bx0 + i as f32 * (bw + gap);
                                let rect = Rect::from_min_size(Pos2::new(bx, btn_y), Vec2::new(bw, 44.0));
                                let (bg2, fg) = if *active {
                                    (Color32::from_rgb(45, 175, 75), Color32::WHITE)
                                } else {
                                    (Color32::from_rgb(22, 25, 40), Color32::from_rgb(95, 95, 125))
                                };
                                painter.rect_filled(rect, 7.0, bg2);
                                painter.rect_stroke(rect, 7.0, Stroke::new(1.0, Color32::from_rgb(55, 55, 85)));
                                painter.text(Pos2::new(rect.center().x, rect.center().y - 7.0),
                                    Align2::CENTER_CENTER, *key, FontId::monospace(17.0), fg);
                                painter.text(Pos2::new(rect.center().x, rect.center().y + 11.0),
                                    Align2::CENTER_CENTER, *label, FontId::monospace(10.0),
                                    Color32::from_rgb(110, 110, 140));
                            }
                        }

                        painter.text(
                            Pos2::new(aw / 2.0, ah - 20.0), Align2::CENTER_CENTER,
                            "Esc: back to menu",
                            FontId::monospace(11.0), Color32::from_rgb(55, 55, 78),
                        );
                    });
            }

            Screen::Summary { mode: _, n_level, score, max, passed } => {
                let nl = *n_level; let s = *score; let m = *max; let p = *passed;
                let acc = if m > 0 { s as f64 / m as f64 * 100.0 } else { 0.0 };

                egui::CentralPanel::default()
                    .frame(egui::Frame::none().fill(bg))
                    .show(ctx, |ui| {
                        ui.vertical_centered(|ui| {
                            ui.add_space(80.0);
                            ui.label(egui::RichText::new("SESSION COMPLETE")
                                .font(FontId::proportional(28.0)).color(Color32::WHITE));
                            ui.add_space(30.0);
                            ui.label(egui::RichText::new(format!("Target Level: {}-Back", nl))
                                .font(FontId::proportional(18.0)).color(Color32::from_rgb(175, 175, 200)));
                            ui.add_space(10.0);
                            ui.label(egui::RichText::new(format!("Score: {} / {}", s, m))
                                .font(FontId::proportional(22.0)).color(Color32::from_rgb(215, 215, 95)));
                            ui.add_space(10.0);
                            let acc_c = if p { Color32::from_rgb(55, 215, 95) } else { Color32::from_rgb(215, 75, 75) };
                            ui.label(egui::RichText::new(format!("Accuracy: {:.1}%", acc))
                                .font(FontId::proportional(22.0)).color(acc_c));
                            ui.add_space(20.0);
                            let verdict = if p { ">>> Level Up! <<<" } else { ">>> Keep Training <<<" };
                            ui.label(egui::RichText::new(verdict).font(FontId::proportional(20.0)).color(acc_c));
                            ui.add_space(40.0);
                            ui.label(egui::RichText::new("Press Enter / Space / Esc to return to menu")
                                .font(FontId::monospace(12.0)).color(Color32::from_rgb(75, 75, 100)));
                        });
                    });
            }
        }
    }
}
