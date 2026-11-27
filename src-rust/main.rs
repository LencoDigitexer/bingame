#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::egui::{
    self, Align2, Color32, CursorIcon, FontData, FontDefinitions, FontFamily, FontId, Key, Pos2,
    Rect, Rounding, Sense, Shape, Stroke, Vec2,
};
use rand::Rng;
#[cfg(not(target_arch = "wasm32"))]
use std::sync::Arc;
use std::time::Duration;

const APP_TITLE: &str = "Binary Game. Версия 1.0.1.35";
const MAX_ROWS: usize = 6;
const POINTS_PER_ROW: u32 = 20;
const ROWS_PER_LEVEL: u32 = 10;
const BIT_WEIGHTS: [u8; 8] = [128, 64, 32, 16, 8, 4, 2, 1];

#[derive(Clone)]
struct BitRow {
    id: u64,
    target: u8,
    bits: [bool; 8],
    visual_slot: f32,
    solved_timer: Option<f32>,
}

impl BitRow {
    fn new(id: u64, target: u8, spawn_slot: f32) -> Self {
        Self {
            id,
            target,
            bits: [false; 8],
            visual_slot: spawn_slot,
            solved_timer: None,
        }
    }

    fn current_value(&self) -> u8 {
        let mut sum: u8 = 0;
        for (i, &is_one) in self.bits.iter().enumerate() {
            if is_one {
                sum = sum.saturating_add(BIT_WEIGHTS[i]);
            }
        }
        sum
    }

    fn first_one_index(&self) -> Option<usize> {
        self.bits.iter().position(|&b| b)
    }

    fn toggle_bit(&mut self, index: usize) {
        if self.solved_timer.is_some() || index >= 8 {
            return;
        }
        self.bits[index] = !self.bits[index];
        if self.current_value() == self.target {
            self.solved_timer = Some(0.18);
        }
    }
}

struct MatrixCell {
    bit: char,
    alpha: u8,
    speed: f32,
}

struct BinaryGameApp {
    rows: Vec<BitRow>,
    next_row_id: u64,
    score: u32,
    best_score: u32,
    level: u32,
    solved_count: u32,
    spawn_timer: f32,
    last_target: Option<u8>,
    paused: bool,
    show_help: bool,
    game_over: bool,
    matrix_cols: usize,
    matrix_rows: usize,
    matrix_cells: Vec<MatrixCell>,
    matrix_tick: f32,
}

impl BinaryGameApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        configure_fonts(&cc.egui_ctx);

        let mut app = Self {
            rows: Vec::new(),
            next_row_id: 1,
            score: 0,
            best_score: 0,
            level: 0,
            solved_count: 0,
            spawn_timer: 0.0,
            last_target: None,
            paused: false,
            show_help: false,
            game_over: false,
            matrix_cols: 42,
            matrix_rows: 18,
            matrix_cells: Vec::new(),
            matrix_tick: 0.0,
        };
        app.init_matrix();
        app.reset_game();
        app
    }

    fn init_matrix(&mut self) {
        let mut rng = rand::thread_rng();
        let total = self.matrix_cols * self.matrix_rows;
        self.matrix_cells = (0..total)
            .map(|_| MatrixCell {
                bit: if rng.gen_bool(0.5) { '1' } else { '0' },
                alpha: rng.gen_range(28..=105),
                speed: rng.gen_range(0.4..=1.6),
            })
            .collect();
    }

    fn reset_game(&mut self) {
        self.rows.clear();
        self.next_row_id = 1;
        self.score = 0;
        self.level = 0;
        self.solved_count = 0;
        self.last_target = None;
        self.paused = false;
        self.show_help = false;
        self.game_over = false;

        // Start with 3 active rows stacked from the bottom
        for i in 0..3 {
            let target = self.generate_target();
            let id = self.next_row_id;
            self.next_row_id += 1;
            self.rows.push(BitRow::new(id, target, i as f32));
        }
        self.spawn_timer = self.spawn_interval();
    }

    fn spawn_interval(&self) -> f32 {
        match self.level {
            0 => 6.5,
            1 => 5.8,
            2 => 5.0,
            3 => 4.3,
            lvl => (4.3 - (lvl - 3) as f32 * 0.4).max(2.0),
        }
    }

    fn generate_target(&mut self) -> u8 {
        let mut rng = rand::thread_rng();
        let powers = [1u8, 2, 4, 8, 16, 32, 64, 128];
        let easy_two_bit = [
            3u8, 5, 6, 9, 10, 12, 17, 18, 20, 24, 33, 34, 36, 40, 48, 65, 66, 68, 72, 80, 96, 129,
            130, 132, 136, 144, 160, 192,
        ];

        let mut candidate = 1u8;
        for _ in 0..16 {
            candidate = match self.level {
                0 => {
                    if rng.gen_bool(0.75) {
                        powers[rng.gen_range(0..powers.len())]
                    } else {
                        easy_two_bit[rng.gen_range(0..easy_two_bit.len())]
                    }
                }
                1 => {
                    if rng.gen_bool(0.35) {
                        powers[rng.gen_range(0..powers.len())]
                    } else {
                        easy_two_bit[rng.gen_range(0..easy_two_bit.len())]
                    }
                }
                2 => {
                    let bits = rng.gen_range(2..=3);
                    random_with_popcount(&mut rng, bits)
                }
                3 => {
                    let bits = rng.gen_range(2..=5);
                    random_with_popcount(&mut rng, bits)
                }
                _ => rng.gen_range(1..=255),
            };

            if Some(candidate) != self.last_target && candidate != 0 {
                break;
            }
        }
        self.last_target = Some(candidate);
        candidate
    }

    fn spawn_row(&mut self) {
        let active_count = self.rows.len();
        if active_count >= MAX_ROWS {
            self.game_over = true;
            if self.score > self.best_score {
                self.best_score = self.score;
            }
            return;
        }
        let target = self.generate_target();
        let id = self.next_row_id;
        self.next_row_id += 1;
        self.rows.push(BitRow::new(id, target, MAX_ROWS as f32));
    }

    fn update_simulation(&mut self, dt: f32) {
        self.matrix_tick += dt;
        if self.matrix_tick >= 0.35 {
            self.matrix_tick = 0.0;
            let mut rng = rand::thread_rng();
            for cell in &mut self.matrix_cells {
                if rng.gen_bool(0.06 * cell.speed as f64) {
                    cell.bit = if cell.bit == '0' { '1' } else { '0' };
                    cell.alpha = rng.gen_range(26..=112);
                }
            }
        }

        if self.paused || self.show_help || self.game_over {
            return;
        }

        // Advance solved row flash timers and collect finished rows
        let mut any_removed = false;
        for row in &mut self.rows {
            if let Some(t) = &mut row.solved_timer {
                *t -= dt;
            }
        }

        let before = self.rows.len();
        self.rows.retain(|row| match row.solved_timer {
            Some(t) => t > 0.0,
            None => true,
        });
        let removed_count = before.saturating_sub(self.rows.len()) as u32;
        if removed_count > 0 {
            any_removed = true;
            self.solved_count += removed_count;
            self.score += removed_count * POINTS_PER_ROW;
            if self.score > self.best_score {
                self.best_score = self.score;
            }
            self.level = self.solved_count / ROWS_PER_LEVEL;
        }

        // If board cleared completely, spawn a row soon so gameplay stays brisk
        if any_removed && self.rows.is_empty() {
            self.spawn_timer = self.spawn_timer.min(0.65);
        }

        // Smooth falling animation toward each row's target slot (index 0 = bottom)
        let fall_speed = 11.0;
        for (idx, row) in self.rows.iter_mut().enumerate() {
            let target_slot = idx as f32;
            if (row.visual_slot - target_slot).abs() > 0.005 {
                let diff = target_slot - row.visual_slot;
                let step = fall_speed * dt;
                if diff.abs() <= step {
                    row.visual_slot = target_slot;
                } else {
                    row.visual_slot += diff.signum() * step;
                }
            } else {
                row.visual_slot = target_slot;
            }
        }

        // Spawn countdown
        self.spawn_timer -= dt;
        if self.spawn_timer <= 0.0 {
            self.spawn_row();
            self.spawn_timer = self.spawn_interval();
        }
    }

    fn handle_shortcuts(&mut self, ctx: &egui::Context) {
        if ctx.input(|i| i.key_pressed(Key::F1)) {
            self.show_help = !self.show_help;
        }
        if ctx.input(|i| i.key_pressed(Key::Escape)) {
            if self.show_help {
                self.show_help = false;
            } else if !self.game_over {
                self.paused = !self.paused;
            }
        }
        if ctx.input(|i| i.key_pressed(Key::P)) && !self.show_help && !self.game_over {
            self.paused = !self.paused;
        }
        if ctx.input(|i| i.key_pressed(Key::R)) {
            self.reset_game();
        }

        // Keys 1..8 toggle bits on the bottom-most active row
        if !self.paused && !self.show_help && !self.game_over {
            let keys = [
                Key::Num1,
                Key::Num2,
                Key::Num3,
                Key::Num4,
                Key::Num5,
                Key::Num6,
                Key::Num7,
                Key::Num8,
            ];
            for (bit_idx, key) in keys.iter().enumerate() {
                if ctx.input(|i| i.key_pressed(*key)) {
                    if let Some(bottom_row) = self.rows.iter_mut().find(|r| r.solved_timer.is_none())
                    {
                        bottom_row.toggle_bit(bit_idx);
                    }
                }
            }
        }
    }
}

impl eframe::App for BinaryGameApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let dt = ctx.input(|i| i.unstable_dt).min(0.05);
        self.handle_shortcuts(ctx);
        self.update_simulation(dt);

        ctx.request_repaint_after(Duration::from_millis(16));

        egui::CentralPanel::default()
            .frame(egui::Frame::none().fill(Color32::BLACK))
            .show(ctx, |ui| {
                let total_rect = ui.max_rect();
                let painter = ui.painter().clone();

                let w = total_rect.width();
                let h = total_rect.height();

                // Vertical layout regions matching original 400x413 window proportions
                let top_hud_h = 34.0;
                let top_header_h = 28.0;
                let bottom_weights_h = 44.0;
                let footer_h = 22.0;
                let playfield_h =
                    (h - top_hud_h - top_header_h - bottom_weights_h - footer_h).max(160.0);

                let hud_rect = Rect::from_min_size(total_rect.min, Vec2::new(w, top_hud_h));
                let header_rect = Rect::from_min_size(
                    Pos2::new(total_rect.min.x, hud_rect.max.y),
                    Vec2::new(w, top_header_h),
                );
                let playfield_rect = Rect::from_min_size(
                    Pos2::new(total_rect.min.x, header_rect.max.y),
                    Vec2::new(w, playfield_h),
                );
                let weights_rect = Rect::from_min_size(
                    Pos2::new(total_rect.min.x, playfield_rect.max.y),
                    Vec2::new(w, bottom_weights_h),
                );
                let footer_rect = Rect::from_min_size(
                    Pos2::new(total_rect.min.x, weights_rect.max.y),
                    Vec2::new(w, footer_h),
                );

                // Horizontal column geometry (left target | 8 bit columns | right sum)
                let left_col_w = (w * 0.14).clamp(48.0, 68.0);
                let right_col_w = (w * 0.13).clamp(44.0, 64.0);
                let bits_area_w = (w - left_col_w - right_col_w).max(160.0);
                let col_w = bits_area_w / 8.0;

                // 1. Top HUD: Уровень, Star + Счёт, Help (?)
                draw_top_hud(
                    ui,
                    &painter,
                    hud_rect,
                    self.level,
                    self.score,
                    &mut self.show_help,
                );

                // 2. Top column headers (2^7 .. 2^0)
                draw_powers_header(&painter, header_rect, left_col_w, col_w, bits_area_w);

                // 3. Playfield: Matrix background + active falling/stacked bit rows
                draw_matrix_background(
                    &painter,
                    playfield_rect,
                    self.matrix_cols,
                    self.matrix_rows,
                    &self.matrix_cells,
                );

                let row_h = (playfield_h / MAX_ROWS as f32).min(46.0);
                let bottom_pad = 4.0;

                // Clone row indices/rects so we can mutate self.rows on click
                let mut clicked_bit: Option<(usize, usize)> = None;
                let mut hovered_any = false;

                for (idx, row) in self.rows.iter().enumerate() {
                    let row_bottom_y =
                        playfield_rect.max.y - bottom_pad - row.visual_slot * row_h;
                    let row_top_y = row_bottom_y - row_h;
                    let row_rect = Rect::from_min_max(
                        Pos2::new(playfield_rect.min.x, row_top_y),
                        Pos2::new(playfield_rect.max.x, row_bottom_y),
                    );

                    if row_rect.max.y < playfield_rect.min.y
                        || row_rect.min.y > playfield_rect.max.y
                    {
                        continue;
                    }

                    let is_flashing = row.solved_timer.is_some();

                    // Left target number
                    let target_pos = Pos2::new(
                        playfield_rect.min.x + left_col_w - 6.0,
                        row_rect.center().y,
                    );
                    painter.text(
                        target_pos,
                        Align2::RIGHT_CENTER,
                        row.target.to_string(),
                        FontId::proportional((row_h * 0.44).clamp(14.0, 20.0)),
                        if is_flashing {
                            Color32::from_rgb(134, 239, 172)
                        } else {
                            Color32::WHITE
                        },
                    );

                    // 8 Bit Tiles
                    let first_one = row.first_one_index();
                    for col in 0..8 {
                        let cell_x = playfield_rect.min.x + left_col_w + col as f32 * col_w;
                        let tile_rect = Rect::from_min_size(
                            Pos2::new(cell_x + 1.5, row_rect.min.y + 1.5),
                            Vec2::new(col_w - 3.0, row_h - 3.0),
                        );

                        let is_one = row.bits[col];
                        let is_significant_zero =
                            !is_one && first_one.map_or(false, |first| col > first);

                        let resp = ui.interact(
                            tile_rect,
                            ui.id().with(("bit_tile", row.id, col)),
                            Sense::click(),
                        );
                        if resp.hovered() && !self.paused && !self.show_help && !self.game_over {
                            hovered_any = true;
                        }
                        if resp.clicked() && !self.paused && !self.show_help && !self.game_over {
                            clicked_bit = Some((idx, col));
                        }

                        draw_bit_tile(
                            &painter,
                            tile_rect,
                            is_one,
                            is_significant_zero,
                            resp.hovered(),
                            is_flashing,
                        );
                    }

                    // Right decimal sum (hidden when current value is 0, matching original)
                    let current = row.current_value();
                    if current > 0 {
                        let sum_pos = Pos2::new(
                            playfield_rect.min.x + left_col_w + bits_area_w + 6.0,
                            row_rect.center().y,
                        );
                        painter.text(
                            sum_pos,
                            Align2::LEFT_CENTER,
                            current.to_string(),
                            FontId::proportional((row_h * 0.44).clamp(14.0, 20.0)),
                            if is_flashing {
                                Color32::from_rgb(134, 239, 172)
                            } else {
                                Color32::from_rgb(148, 154, 162)
                            },
                        );
                    }
                }

                if let Some((row_idx, col)) = clicked_bit {
                    if let Some(row) = self.rows.get_mut(row_idx) {
                        row.toggle_bit(col);
                    }
                }

                if hovered_any {
                    ctx.set_cursor_icon(CursorIcon::PointingHand);
                }

                // 4. Bottom weights strip (2^7..2^0 + 128..1)
                draw_weights_footer(&painter, weights_rect, left_col_w, col_w, bits_area_w);

                // 5. Attribution footer
                draw_footer_bar(ui, &painter, footer_rect, ctx);

                // 6. Overlays (Pause / Help / Game Over)
                if self.game_over {
                    draw_game_over_overlay(ui, &painter, playfield_rect, self);
                } else if self.show_help {
                    draw_help_overlay(ui, &painter, playfield_rect, self);
                } else if self.paused {
                    draw_pause_overlay(ui, &painter, playfield_rect, self);
                }
            });
    }
}

fn draw_top_hud(
    ui: &mut egui::Ui,
    painter: &egui::Painter,
    rect: Rect,
    level: u32,
    score: u32,
    show_help: &mut bool,
) {
    painter.rect_filled(rect, Rounding::ZERO, Color32::BLACK);
    let cyan = Color32::from_rgb(156, 235, 255);

    painter.text(
        Pos2::new(rect.min.x + 10.0, rect.center().y),
        Align2::LEFT_CENTER,
        format!("Уровень: {level}"),
        FontId::proportional(20.0),
        cyan,
    );

    let star_center = Pos2::new(rect.min.x + rect.width() * 0.385, rect.center().y);
    draw_score_star(painter, star_center, 9.0);

    painter.text(
        Pos2::new(star_center.x + 14.0, rect.center().y),
        Align2::LEFT_CENTER,
        format!("Счёт: {score}"),
        FontId::proportional(20.0),
        cyan,
    );

    // Blue circular '?' help button
    let help_center = Pos2::new(rect.max.x - 16.0, rect.center().y);
    let help_radius = 10.0;
    let help_rect = Rect::from_center_size(help_center, Vec2::splat(help_radius * 2.2));
    let help_resp = ui.interact(help_rect, ui.id().with("help_btn"), Sense::click());
    if help_resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    if help_resp.clicked() {
        *show_help = !*show_help;
    }

    let bg = if help_resp.hovered() || *show_help {
        Color32::from_rgb(59, 130, 246)
    } else {
        Color32::from_rgb(30, 64, 175)
    };
    painter.circle_filled(help_center, help_radius, bg);
    painter.circle_stroke(
        help_center,
        help_radius,
        Stroke::new(1.2, Color32::from_rgb(191, 219, 254)),
    );
    painter.text(
        help_center,
        Align2::CENTER_CENTER,
        "?",
        FontId::proportional(14.0),
        Color32::WHITE,
    );
}

fn draw_score_star(painter: &egui::Painter, center: Pos2, radius: f32) {
    // White circular badge + golden 5-point star inside (matches screenshot)
    painter.circle_filled(center, radius, Color32::from_rgb(245, 245, 245));
    painter.circle_stroke(
        center,
        radius,
        Stroke::new(1.0, Color32::from_rgb(180, 180, 180)),
    );

    let outer_r = radius * 0.78;
    let inner_r = radius * 0.34;
    let gold = Color32::from_rgb(255, 196, 20);
    let gold_border = Color32::from_rgb(180, 110, 0);

    let mut pts = Vec::with_capacity(10);
    for i in 0..10 {
        let angle = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::PI / 5.0;
        let r = if i % 2 == 0 { outer_r } else { inner_r };
        pts.push(Pos2::new(
            center.x + r * angle.cos(),
            center.y + r * angle.sin(),
        ));
    }

    // Draw star triangles from center for guaranteed concavity correctness
    for i in 0..10 {
        let p1 = pts[i];
        let p2 = pts[(i + 1) % 10];
        painter.add(Shape::convex_polygon(
            vec![center, p1, p2],
            gold,
            Stroke::NONE,
        ));
    }
    for i in 0..10 {
        painter.line_segment(
            [pts[i], pts[(i + 1) % 10]],
            Stroke::new(0.8, gold_border),
        );
    }
}

fn draw_power_of_two(
    painter: &egui::Painter,
    center: Pos2,
    exp: usize,
    base_size: f32,
    color: Color32,
) {
    let base_pos = Pos2::new(center.x - base_size * 0.22, center.y + 1.0);
    let exp_pos = Pos2::new(center.x + base_size * 0.32, center.y - base_size * 0.28);

    painter.text(
        base_pos,
        Align2::CENTER_CENTER,
        "2",
        FontId::proportional(base_size),
        color,
    );
    painter.text(
        exp_pos,
        Align2::CENTER_CENTER,
        exp.to_string(),
        FontId::proportional(base_size * 0.62),
        color,
    );
}

fn draw_powers_header(
    painter: &egui::Painter,
    rect: Rect,
    left_col_w: f32,
    col_w: f32,
    bits_area_w: f32,
) {
    painter.rect_filled(rect, Rounding::ZERO, Color32::BLACK);
    let border = Stroke::new(1.0, Color32::from_rgb(115, 115, 115));

    painter.line_segment([rect.left_top(), rect.right_top()], border);
    painter.line_segment([rect.left_bottom(), rect.right_bottom()], border);

    let start_x = rect.min.x + left_col_w;
    for col in 0..=8 {
        let x = start_x + col as f32 * col_w;
        painter.line_segment(
            [Pos2::new(x, rect.min.y), Pos2::new(x, rect.max.y)],
            border,
        );
    }
    let _ = bits_area_w;

    for col in 0..8 {
        let exp = 7 - col;
        let center = Pos2::new(start_x + (col as f32 + 0.5) * col_w, rect.center().y);
        draw_power_of_two(painter, center, exp, 17.0, Color32::WHITE);
    }
}

fn draw_weights_footer(
    painter: &egui::Painter,
    rect: Rect,
    left_col_w: f32,
    col_w: f32,
    _bits_area_w: f32,
) {
    painter.rect_filled(rect, Rounding::ZERO, Color32::BLACK);
    let border = Stroke::new(1.0, Color32::from_rgb(115, 115, 115));

    painter.line_segment([rect.left_top(), rect.right_top()], border);
    painter.line_segment([rect.left_bottom(), rect.right_bottom()], border);

    let start_x = rect.min.x + left_col_w;
    for col in 0..=8 {
        let x = start_x + col as f32 * col_w;
        painter.line_segment(
            [Pos2::new(x, rect.min.y), Pos2::new(x, rect.max.y)],
            border,
        );
    }

    for col in 0..8 {
        let exp = 7 - col;
        let cx = start_x + (col as f32 + 0.5) * col_w;
        draw_power_of_two(
            painter,
            Pos2::new(cx, rect.min.y + rect.height() * 0.34),
            exp,
            16.0,
            Color32::WHITE,
        );
        painter.text(
            Pos2::new(cx, rect.min.y + rect.height() * 0.76),
            Align2::CENTER_CENTER,
            BIT_WEIGHTS[col].to_string(),
            FontId::proportional(13.0),
            Color32::from_rgb(156, 163, 175),
        );
    }
}

fn draw_matrix_background(
    painter: &egui::Painter,
    rect: Rect,
    cols: usize,
    rows: usize,
    cells: &[MatrixCell],
) {
    painter.rect_filled(rect, Rounding::ZERO, Color32::BLACK);
    let cell_w = rect.width() / cols as f32;
    let cell_h = rect.height() / rows as f32;
    let font = FontId::monospace((cell_h * 0.72).clamp(8.0, 12.0));

    for r in 0..rows {
        for c in 0..cols {
            if let Some(cell) = cells.get(r * cols + c) {
                let pos = Pos2::new(
                    rect.min.x + (c as f32 + 0.5) * cell_w,
                    rect.min.y + (r as f32 + 0.5) * cell_h,
                );
                let color = Color32::from_rgba_unmultiplied(0, 130, 195, cell.alpha);
                let mut buf = [0u8; 4];
                let s = cell.bit.encode_utf8(&mut buf);
                painter.text(pos, Align2::CENTER_CENTER, s, font.clone(), color);
            }
        }
    }
}

fn draw_bit_tile(
    painter: &egui::Painter,
    rect: Rect,
    is_one: bool,
    is_significant_zero: bool,
    hovered: bool,
    flashing: bool,
) {
    let rounding = Rounding::same(5.0);

    let (top_color, main_color, border_color, text_color) = if flashing {
        (
            Color32::from_rgb(167, 243, 208),
            Color32::from_rgb(52, 211, 153),
            Color32::from_rgb(16, 185, 129),
            Color32::BLACK,
        )
    } else if is_one {
        (
            Color32::from_rgb(255, 218, 92),
            if hovered {
                Color32::from_rgb(255, 184, 36)
            } else {
                Color32::from_rgb(255, 166, 0)
            },
            Color32::from_rgb(200, 120, 0),
            Color32::BLACK,
        )
    } else if is_significant_zero {
        (
            Color32::from_rgb(20, 162, 196),
            if hovered {
                Color32::from_rgb(0, 140, 176)
            } else {
                Color32::from_rgb(0, 122, 156)
            },
            Color32::from_rgb(0, 82, 108),
            Color32::WHITE,
        )
    } else {
        (
            Color32::from_rgb(128, 128, 128),
            if hovered {
                Color32::from_rgb(112, 112, 112)
            } else {
                Color32::from_rgb(98, 98, 98)
            },
            Color32::from_rgb(68, 68, 68),
            Color32::from_rgb(212, 212, 212),
        )
    };

    // Main beveled body
    painter.rect_filled(rect, rounding, main_color);

    // Glossy upper highlight bevel
    let sheen_rect = Rect::from_min_max(
        Pos2::new(rect.min.x + 1.0, rect.min.y + 1.0),
        Pos2::new(rect.max.x - 1.0, rect.min.y + rect.height() * 0.44),
    );
    painter.rect_filled(sheen_rect, Rounding::same(4.0), top_color);

    // Soft transition band so bevel reads smoothly
    let mid_rect = Rect::from_min_max(
        Pos2::new(rect.min.x + 1.0, rect.min.y + rect.height() * 0.30),
        Pos2::new(rect.max.x - 1.0, rect.max.y - 2.0),
    );
    painter.rect_filled(
        mid_rect,
        Rounding::same(3.5),
        Color32::from_rgba_unmultiplied(main_color.r(), main_color.g(), main_color.b(), 200),
    );

    // Crisp outer border
    painter.rect_stroke(rect, rounding, Stroke::new(1.0, border_color));

    let label = if is_one { "1" } else { "0" };
    painter.text(
        rect.center(),
        Align2::CENTER_CENTER,
        label,
        FontId::proportional((rect.height() * 0.56).clamp(16.0, 24.0)),
        text_color,
    );
}

fn draw_footer_bar(
    ui: &mut egui::Ui,
    painter: &egui::Painter,
    rect: Rect,
    ctx: &egui::Context,
) {
    painter.rect_filled(rect, Rounding::ZERO, Color32::BLACK);
    painter.text(
        Pos2::new(rect.min.x + 8.0, rect.center().y),
        Align2::LEFT_CENTER,
        "© Константин Поляков, 2017",
        FontId::proportional(11.0),
        Color32::from_rgb(160, 165, 172),
    );

    let link_text = "http://kpolyakov.spb.ru";
    let link_rect = Rect::from_min_max(
        Pos2::new(rect.max.x - 140.0, rect.min.y),
        Pos2::new(rect.max.x - 6.0, rect.max.y),
    );
    let resp = ui.interact(link_rect, ui.id().with("footer_link"), Sense::click());
    if resp.hovered() {
        ctx.set_cursor_icon(CursorIcon::PointingHand);
    }
    if resp.clicked() {
        ctx.open_url(egui::OpenUrl::new_tab("http://kpolyakov.spb.ru"));
    }

    let link_color = if resp.hovered() {
        Color32::from_rgb(156, 235, 255)
    } else {
        Color32::from_rgb(175, 180, 188)
    };
    let galley = painter.layout_no_wrap(
        link_text.to_string(),
        FontId::proportional(11.0),
        link_color,
    );
    let text_pos = Pos2::new(
        rect.max.x - 8.0 - galley.size().x,
        rect.center().y - galley.size().y * 0.5,
    );
    let underline_y = text_pos.y + galley.size().y;
    let underline_start = Pos2::new(text_pos.x, underline_y);
    let underline_end = Pos2::new(text_pos.x + galley.size().x, underline_y);
    painter.galley(text_pos, galley, link_color);
    painter.line_segment([underline_start, underline_end], Stroke::new(1.0, link_color));
}

fn draw_help_overlay(
    ui: &mut egui::Ui,
    painter: &egui::Painter,
    playfield: Rect,
    app: &mut BinaryGameApp,
) {
    painter.rect_filled(
        playfield,
        Rounding::ZERO,
        Color32::from_rgba_unmultiplied(0, 0, 0, 215),
    );

    let card = playfield.shrink2(Vec2::new(22.0, 16.0));
    painter.rect_filled(card, Rounding::same(8.0), Color32::from_rgb(14, 22, 34));
    painter.rect_stroke(
        card,
        Rounding::same(8.0),
        Stroke::new(1.5, Color32::from_rgb(56, 189, 248)),
    );

    painter.text(
        Pos2::new(card.center().x, card.min.y + 20.0),
        Align2::CENTER_CENTER,
        "Binary Game — Правила игры",
        FontId::proportional(16.0),
        Color32::from_rgb(156, 235, 255),
    );

    let help_lines = [
        "• Слева от цепочки указано десятичное число.",
        "• Щёлкайте по битам (0 / 1), чтобы набрать его",
        "  в двоичной системе счисления (или клавиши 1–8).",
        "• Справа отображается текущая сумма битов.",
        "• Когда сумма совпадёт с целью, строка исчезнет (+20).",
        "• Серые 0 — незначащие нули, синие 0 — значащие.",
        "• Каждые 10 строк уровень растёт. P — пауза, R — сброс.",
    ];

    let mut y = card.min.y + 46.0;
    for line in help_lines {
        painter.text(
            Pos2::new(card.min.x + 14.0, y),
            Align2::LEFT_CENTER,
            line,
            FontId::proportional(12.2),
            Color32::from_rgb(226, 232, 240),
        );
        y += 20.0;
    }

    let btn_w = 122.0;
    let btn_h = 30.0;
    let resume_rect = Rect::from_center_size(
        Pos2::new(card.center().x - 68.0, card.max.y - 26.0),
        Vec2::new(btn_w, btn_h),
    );
    let restart_rect = Rect::from_center_size(
        Pos2::new(card.center().x + 68.0, card.max.y - 26.0),
        Vec2::new(btn_w, btn_h),
    );

    if draw_modal_button(
        ui,
        painter,
        resume_rect,
        "Продолжить",
        Color32::from_rgb(2, 132, 199),
    ) {
        app.show_help = false;
    }
    if draw_modal_button(
        ui,
        painter,
        restart_rect,
        "Новая игра",
        Color32::from_rgb(217, 119, 6),
    ) {
        app.reset_game();
    }
}

fn draw_pause_overlay(
    ui: &mut egui::Ui,
    painter: &egui::Painter,
    playfield: Rect,
    app: &mut BinaryGameApp,
) {
    painter.rect_filled(
        playfield,
        Rounding::ZERO,
        Color32::from_rgba_unmultiplied(0, 0, 0, 200),
    );
    painter.text(
        Pos2::new(playfield.center().x, playfield.center().y - 22.0),
        Align2::CENTER_CENTER,
        "Пауза",
        FontId::proportional(24.0),
        Color32::from_rgb(156, 235, 255),
    );
    let btn_rect = Rect::from_center_size(
        Pos2::new(playfield.center().x, playfield.center().y + 20.0),
        Vec2::new(140.0, 32.0),
    );
    if draw_modal_button(
        ui,
        painter,
        btn_rect,
        "Продолжить",
        Color32::from_rgb(2, 132, 199),
    ) {
        app.paused = false;
    }
}

fn draw_game_over_overlay(
    ui: &mut egui::Ui,
    painter: &egui::Painter,
    playfield: Rect,
    app: &mut BinaryGameApp,
) {
    painter.rect_filled(
        playfield,
        Rounding::ZERO,
        Color32::from_rgba_unmultiplied(0, 0, 0, 218),
    );

    let card = Rect::from_center_size(playfield.center(), Vec2::new(260.0, 175.0));
    painter.rect_filled(card, Rounding::same(8.0), Color32::from_rgb(20, 18, 28));
    painter.rect_stroke(
        card,
        Rounding::same(8.0),
        Stroke::new(1.5, Color32::from_rgb(255, 166, 0)),
    );

    painter.text(
        Pos2::new(card.center().x, card.min.y + 28.0),
        Align2::CENTER_CENTER,
        "Игра окончена!",
        FontId::proportional(20.0),
        Color32::from_rgb(255, 184, 36),
    );
    painter.text(
        Pos2::new(card.center().x, card.min.y + 64.0),
        Align2::CENTER_CENTER,
        format!("Счёт: {}   •   Уровень: {}", app.score, app.level),
        FontId::proportional(14.0),
        Color32::WHITE,
    );
    painter.text(
        Pos2::new(card.center().x, card.min.y + 88.0),
        Align2::CENTER_CENTER,
        format!(
            "Решено строк: {}   •   Рекорд: {}",
            app.solved_count, app.best_score
        ),
        FontId::proportional(13.0),
        Color32::from_rgb(156, 235, 255),
    );

    let btn_rect = Rect::from_center_size(
        Pos2::new(card.center().x, card.max.y - 32.0),
        Vec2::new(150.0, 32.0),
    );
    if draw_modal_button(
        ui,
        painter,
        btn_rect,
        "Играть снова",
        Color32::from_rgb(217, 119, 6),
    ) {
        app.reset_game();
    }
}

fn draw_modal_button(
    ui: &mut egui::Ui,
    painter: &egui::Painter,
    rect: Rect,
    label: &str,
    fill: Color32,
) -> bool {
    let resp = ui.interact(rect, ui.id().with(("modal_btn", label)), Sense::click());
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let bg = if resp.hovered() {
        Color32::from_rgb(
            fill.r().saturating_add(24),
            fill.g().saturating_add(24),
            fill.b().saturating_add(24),
        )
    } else {
        fill
    };
    painter.rect_filled(rect, Rounding::same(5.0), bg);
    painter.rect_stroke(
        rect,
        Rounding::same(5.0),
        Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 100)),
    );
    painter.text(
        rect.center(),
        Align2::CENTER_CENTER,
        label,
        FontId::proportional(13.5),
        Color32::WHITE,
    );
    resp.clicked()
}

fn random_with_popcount(rng: &mut impl Rng, count: usize) -> u8 {
    let mut positions = [0usize, 1, 2, 3, 4, 5, 6, 7];
    for i in (1..8).rev() {
        let j = rng.gen_range(0..=i);
        positions.swap(i, j);
    }
    let mut val = 0u8;
    for &pos in positions.iter().take(count.clamp(1, 8)) {
        val |= 1u8 << pos;
    }
    val
}

fn configure_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    fonts.font_data.insert(
        "dejavu_bold".to_owned(),
        FontData::from_static(include_bytes!("../assets/DejaVuSans-Bold.ttf")),
    );
    fonts
        .families
        .entry(FontFamily::Proportional)
        .or_default()
        .insert(0, "dejavu_bold".to_owned());
    fonts
        .families
        .entry(FontFamily::Monospace)
        .or_default()
        .insert(0, "dejavu_bold".to_owned());
    ctx.set_fonts(fonts);
}

#[cfg(not(target_arch = "wasm32"))]
fn load_icon() -> egui::IconData {
    let png_bytes = include_bytes!("../assets/icon.png");
    let img = image::load_from_memory(png_bytes)
        .expect("Embedded assets/icon.png must be a valid PNG")
        .into_rgba8();
    let (width, height) = img.dimensions();
    egui::IconData {
        rgba: img.into_raw(),
        width,
        height,
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn main() -> eframe::Result<()> {
    let icon = Arc::new(load_icon());
    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(APP_TITLE)
            .with_inner_size([408.0, 422.0])
            .with_min_inner_size([360.0, 380.0])
            .with_icon(icon),
        ..Default::default()
    };

    eframe::run_native(
        APP_TITLE,
        native_options,
        Box::new(|cc| Ok(Box::new(BinaryGameApp::new(cc)))),
    )
}

#[cfg(target_arch = "wasm32")]
fn main() {
    use eframe::wasm_bindgen::JsCast as _;

    let web_options = eframe::WebOptions::default();

    wasm_bindgen_futures::spawn_local(async {
        let document = web_sys::window()
            .expect("No window")
            .document()
            .expect("No document");

        let canvas = document
            .get_element_by_id("the_canvas_id")
            .expect("Failed to find the_canvas_id")
            .dyn_into::<web_sys::HtmlCanvasElement>()
            .expect("the_canvas_id was not an HtmlCanvasElement");

        let start_result = eframe::WebRunner::new()
            .start(
                canvas,
                web_options,
                Box::new(|cc| Ok(Box::new(BinaryGameApp::new(cc)))),
            )
            .await;

        if let Some(loading_text) = document.get_element_id("loading_text") {
            match start_result {
                Ok(_) => loading_text.remove(),
                Err(e) => {
                    loading_text.set_inner_html("<p>Ошибка запуска WebAssembly-приложения.</p>");
                    panic!("Failed to start eframe: {e:?}");
                }
            }
        }
    });
}
