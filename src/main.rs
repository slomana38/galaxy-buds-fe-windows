#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod i18n;
mod protocol;

use eframe::egui::{
    self, Align, Align2, Color32, ColorImage, CornerRadius, FontId, Frame, Label, Layout, Margin,
    Order, Pos2, Rect, RichText, Sense, Shadow, Stroke, StrokeKind, TextWrapMode, TextureHandle,
    TextureOptions, Vec2,
};
use i18n::{
    ambient_vol_toast, draw_flag, eq_toast, eta_remaining, install_multilingual_fonts,
    load_saved_lang, placement_label, save_lang, strings, Lang, ALL_LANGS,
};
use protocol::{BudsController, NoiseMode};
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, TAU};
use std::sync::Arc;
use std::time::{Duration, Instant};

const BUDS_PNG: &[u8] = include_bytes!("../buds-fe.png");
const ICON_PNG: &[u8] = include_bytes!("../icon-256.png");
const GLOW_PNG: &[u8] = include_bytes!("../glow.png");

/// Matches itsukistudyclub.com theme-switch.js REVEAL_MS = 650ms & icon turn = 300ms.
const THEME_REVEAL_SECS: f32 = 0.65;
const ICON_TURN_SECS: f32 = 0.30;

#[derive(Clone, Copy)]
struct Palette {
    bg: Color32,
    card: Color32,
    card_border: Color32,
    ink: Color32,
    muted: Color32,
    pill: Color32,
    pill_hover: Color32,
    blue: Color32,
    blue_soft: Color32,
    teal: Color32,
    teal_soft: Color32,
    green: Color32,
    amber: Color32,
    red: Color32,
    switch_off: Color32,
    divider: Color32,
}

fn lerp_u8(a: u8, b: u8, t: f32) -> u8 {
    ((a as f32) + ((b as f32) - (a as f32)) * t.clamp(0.0, 1.0)).round() as u8
}

fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    Color32::from_rgba_unmultiplied(
        lerp_u8(a.r(), b.r(), t),
        lerp_u8(a.g(), b.g(), t),
        lerp_u8(a.b(), b.b(), t),
        lerp_u8(a.a(), b.a(), t),
    )
}

impl Palette {
    fn dark() -> Self {
        Self {
            bg: Color32::from_rgb(0, 0, 0),
            card: Color32::from_rgb(23, 23, 27),
            card_border: Color32::from_rgba_unmultiplied(255, 255, 255, 16),
            ink: Color32::from_rgb(245, 246, 250),
            muted: Color32::from_rgb(154, 158, 170),
            pill: Color32::from_rgb(38, 40, 48),
            pill_hover: Color32::from_rgb(50, 53, 64),
            blue: Color32::from_rgb(59, 130, 246),
            blue_soft: Color32::from_rgba_unmultiplied(59, 130, 246, 48),
            teal: Color32::from_rgb(45, 212, 191),
            teal_soft: Color32::from_rgba_unmultiplied(20, 184, 166, 40),
            green: Color32::from_rgb(34, 197, 94),
            amber: Color32::from_rgb(245, 158, 11),
            red: Color32::from_rgb(239, 68, 68),
            switch_off: Color32::from_rgb(66, 69, 80),
            divider: Color32::from_rgba_unmultiplied(255, 255, 255, 18),
        }
    }

    fn light() -> Self {
        Self {
            bg: Color32::from_rgb(242, 242, 247),
            card: Color32::from_rgb(255, 255, 255),
            card_border: Color32::from_rgba_unmultiplied(0, 0, 0, 14),
            ink: Color32::from_rgb(17, 18, 22),
            muted: Color32::from_rgb(108, 112, 124),
            pill: Color32::from_rgb(234, 237, 244),
            pill_hover: Color32::from_rgb(222, 228, 241),
            blue: Color32::from_rgb(18, 89, 255),
            blue_soft: Color32::from_rgba_unmultiplied(18, 89, 255, 32),
            teal: Color32::from_rgb(13, 148, 136),
            teal_soft: Color32::from_rgba_unmultiplied(20, 184, 166, 36),
            green: Color32::from_rgb(22, 163, 74),
            amber: Color32::from_rgb(217, 119, 6),
            red: Color32::from_rgb(220, 38, 38),
            switch_off: Color32::from_rgb(204, 210, 222),
            divider: Color32::from_rgba_unmultiplied(0, 0, 0, 16),
        }
    }

    fn lerp(a: Self, b: Self, t: f32) -> Self {
        Self {
            bg: lerp_color(a.bg, b.bg, t),
            card: lerp_color(a.card, b.card, t),
            card_border: lerp_color(a.card_border, b.card_border, t),
            ink: lerp_color(a.ink, b.ink, t),
            muted: lerp_color(a.muted, b.muted, t),
            pill: lerp_color(a.pill, b.pill, t),
            pill_hover: lerp_color(a.pill_hover, b.pill_hover, t),
            blue: lerp_color(a.blue, b.blue, t),
            blue_soft: lerp_color(a.blue_soft, b.blue_soft, t),
            teal: lerp_color(a.teal, b.teal, t),
            teal_soft: lerp_color(a.teal_soft, b.teal_soft, t),
            green: lerp_color(a.green, b.green, t),
            amber: lerp_color(a.amber, b.amber, t),
            red: lerp_color(a.red, b.red, t),
            switch_off: lerp_color(a.switch_off, b.switch_off, t),
            divider: lerp_color(a.divider, b.divider, t),
        }
    }
}

/// Refined studio battery color (soft emerald -> warm gold -> coral red).
/// Light mode uses richer, deeper saturation so the halo stays clearly visible against pure white cards.
fn battery_studio_rgb(pct: Option<u8>, dark: bool) -> (u8, u8, u8) {
    let Some(v) = pct else {
        return if dark { (148, 163, 184) } else { (100, 116, 139) };
    };
    let (green, amber, red) = if dark {
        ((46, 204, 113), (234, 179, 48), (239, 68, 68))
    } else {
        ((16, 185, 84), (245, 158, 11), (220, 38, 38))
    };
    if v >= 55 {
        let t = (100.0 - v.min(100) as f32) / 45.0;
        (
            lerp_u8(green.0, amber.0, t),
            lerp_u8(green.1, amber.1, t),
            lerp_u8(green.2, amber.2, t),
        )
    } else if v >= 20 {
        let t = (55.0 - v as f32) / 35.0;
        (
            lerp_u8(amber.0, red.0, t),
            lerp_u8(amber.1, red.1, t),
            lerp_u8(amber.2, red.2, t),
        )
    } else {
        red
    }
}

fn load_window_icon() -> egui::IconData {
    let img = image::load_from_memory(ICON_PNG)
        .expect("embedded icon png")
        .into_rgba8();
    let (width, height) = img.dimensions();
    egui::IconData {
        rgba: img.into_raw(),
        width,
        height,
    }
}

fn load_texture(ctx: &egui::Context, name: &str, bytes: &[u8]) -> TextureHandle {
    let img = image::load_from_memory(bytes)
        .expect("embedded png")
        .into_rgba8();
    let (w, h) = img.dimensions();
    let color_image = ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &img.into_raw());
    ctx.load_texture(name, color_image, TextureOptions::LINEAR)
}

fn one_ui_card(p: &Palette, ui: &mut egui::Ui, add_contents: impl FnOnce(&mut egui::Ui)) {
    let w = ui.available_width();
    Frame::new()
        .fill(p.card)
        .stroke(Stroke::new(1.0_f32, p.card_border))
        .corner_radius(CornerRadius::same(24))
        .inner_margin(Margin::symmetric(16, 15))
        .show(ui, |ui| {
            ui.set_width((w - 34.0).max(100.0));
            add_contents(ui);
        });
}

fn hairline(ui: &mut egui::Ui, p: &Palette) {
    ui.add_space(8.0);
    let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 1.0), Sense::hover());
    ui.painter().rect_filled(r, 0.0, p.divider);
    ui.add_space(8.0);
}

fn toggle_switch(ui: &mut egui::Ui, on: bool, p: &Palette) -> bool {
    let desired = Vec2::new(46.0, 26.0);
    let (rect, resp) = ui.allocate_exact_size(desired, Sense::click());
    if ui.is_rect_visible(rect) {
        let how_on = ui.ctx().animate_bool_responsive(resp.id, on);
        let bg = if on { p.blue } else { p.switch_off };
        ui.painter().rect_filled(rect, CornerRadius::same(13), bg);
        let cx = egui::lerp((rect.left() + 13.0)..=(rect.right() - 13.0), how_on);
        ui.painter()
            .circle_filled(Pos2::new(cx, rect.center().y), 10.0, Color32::WHITE);
    }
    resp.clicked()
}

/// itsukistudyclub.com style minimal circular theme switch:
/// shows a clean Sun in dark mode / Crescent Moon in light mode, rotating in from -90 deg on press.
fn draw_itsuki_theme_switch(
    ui: &mut egui::Ui,
    dark: bool,
    p: &Palette,
    turn_progress: f32,
) -> (bool, Pos2) {
    let size = Vec2::splat(34.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        let bg = if resp.hovered() { p.pill_hover } else { p.card };
        painter.circle_filled(rect.center(), 17.0, bg);
        painter.circle_stroke(rect.center(), 17.0, Stroke::new(1.0_f32, p.card_border));

        let ease = 1.0 - (1.0 - turn_progress.clamp(0.0, 1.0)).powi(3);
        let rot = -FRAC_PI_2 * (1.0 - ease);
        let scale = 0.55 + 0.45 * ease;
        let alpha = (255.0 * (0.15 + 0.85 * ease)).round() as u8;
        let icon_col = Color32::from_rgba_unmultiplied(p.ink.r(), p.ink.g(), p.ink.b(), alpha);
        let c = rect.center();

        if dark {
            // In dark mode, icon shows Sun (clicking takes you to Light mode — exact itsukistudyclub behavior)
            painter.circle_stroke(c, 4.2 * scale, Stroke::new(1.6_f32, icon_col));
            for step in 0..8 {
                let ang = rot + (step as f32) * FRAC_PI_4;
                let (s, co) = ang.sin_cos();
                painter.line_segment(
                    [
                        Pos2::new(c.x + co * 6.5 * scale, c.y + s * 6.5 * scale),
                        Pos2::new(c.x + co * 8.6 * scale, c.y + s * 8.6 * scale),
                    ],
                    Stroke::new(1.5_f32, icon_col),
                );
            }
        } else {
            // In light mode, icon shows Crescent Moon (clicking takes you to Dark mode)
            let off_ang = rot - 0.55;
            let (s, co) = off_ang.sin_cos();
            painter.circle_filled(c, 6.4 * scale, icon_col);
            painter.circle_filled(
                Pos2::new(c.x + co * 3.2 * scale, c.y + s * 3.2 * scale),
                5.3 * scale,
                bg,
            );
        }
    }
    (resp.clicked(), rect.center())
}

fn draw_gear_icon(painter: &egui::Painter, c: Pos2, color: Color32) {
    let stroke = Stroke::new(1.8_f32, color);
    painter.circle_stroke(c, 4.2, stroke);
    for i in 0..8 {
        let ang = (i as f32) * (TAU / 8.0);
        let (s, co) = ang.sin_cos();
        painter.line_segment(
            [
                Pos2::new(c.x + co * 6.0, c.y + s * 6.0),
                Pos2::new(c.x + co * 8.6, c.y + s * 8.6),
            ],
            Stroke::new(2.1_f32, color),
        );
    }
}

fn setting_row(
    ui: &mut egui::Ui,
    p: &Palette,
    title: &str,
    subtitle: &str,
    right_width: f32,
    add_right: impl FnOnce(&mut egui::Ui),
) {
    let total_w = ui.available_width();
    let text_w = (total_w - right_width - 12.0).max(120.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 12.0;
        ui.allocate_ui_with_layout(
            Vec2::new(text_w, 0.0),
            Layout::top_down(Align::LEFT),
            |ui| {
                ui.set_width(text_w);
                ui.spacing_mut().item_spacing.y = 2.0;
                ui.add(Label::new(RichText::new(title).size(14.0).color(p.ink).strong()).wrap());
                ui.add(Label::new(RichText::new(subtitle).size(11.5).color(p.muted)).wrap());
            },
        );
        ui.allocate_ui_with_layout(
            Vec2::new(right_width, 36.0),
            Layout::right_to_left(Align::Center),
            add_right,
        );
    });
}

fn draw_nc_icon(painter: &egui::Painter, center: Pos2, mode: NoiseMode, color: Color32) {
    let stroke = Stroke::new(2.0_f32, color);
    match mode {
        NoiseMode::Anc => {
            painter.circle_stroke(center, 9.0, stroke);
            painter.circle_filled(center, 2.8, color);
            painter.line_segment(
                [
                    Pos2::new(center.x - 8.0, center.y + 8.0),
                    Pos2::new(center.x + 8.0, center.y - 8.0),
                ],
                Stroke::new(2.1_f32, color),
            );
        }
        NoiseMode::Off => {
            painter.circle_stroke(center, 9.0, stroke);
            painter.line_segment(
                [
                    Pos2::new(center.x - 4.5, center.y),
                    Pos2::new(center.x + 4.5, center.y),
                ],
                stroke,
            );
        }
        NoiseMode::Ambient => {
            painter.circle_filled(center, 2.8, color);
            for (dx, dy) in [(6.5_f32, 4.5_f32), (10.5_f32, 7.2_f32)] {
                painter.line_segment(
                    [
                        Pos2::new(center.x - dx, center.y - dy),
                        Pos2::new(center.x - dx, center.y + dy),
                    ],
                    stroke,
                );
                painter.line_segment(
                    [
                        Pos2::new(center.x + dx, center.y - dy),
                        Pos2::new(center.x + dx, center.y + dy),
                    ],
                    stroke,
                );
            }
        }
    }
}

#[derive(Default)]
struct DrainTracker {
    anchor: Option<(Instant, u8)>,
    last: Option<(Instant, u8)>,
}

impl DrainTracker {
    fn record(&mut self, pct: Option<u8>) {
        let Some(v) = pct else { return };
        let now = Instant::now();
        match self.anchor {
            None => {
                self.anchor = Some((now, v));
                self.last = Some((now, v));
            }
            Some((_, start_v)) => {
                if v > start_v {
                    self.anchor = Some((now, v));
                }
                self.last = Some((now, v));
            }
        }
    }

    fn estimate(&self, pct: Option<u8>, mode: NoiseMode) -> Option<(u32, u32, bool)> {
        let v = pct?;
        if v == 0 {
            return Some((0, 0, false));
        }
        let baseline_mins = match mode {
            NoiseMode::Off => 510.0_f64,
            NoiseMode::Anc | NoiseMode::Ambient => 360.0_f64,
        };
        let (mins, live) = if let (Some((t0, v0)), Some((t1, v1))) = (self.anchor, self.last) {
            let elapsed_mins = t1.duration_since(t0).as_secs_f64() / 60.0;
            let drop = v0.saturating_sub(v1);
            if drop >= 2 && elapsed_mins >= 1.0 {
                let mins_per_pct = (elapsed_mins / drop as f64).clamp(1.2, 12.0);
                (mins_per_pct * v as f64, true)
            } else {
                (baseline_mins * (v as f64 / 100.0), false)
            }
        } else {
            (baseline_mins * (v as f64 / 100.0), false)
        };
        let total_m = mins.round() as u32;
        Some((total_m / 60, total_m % 60, live))
    }
}

struct ThemeTransition {
    started: Instant,
    origin: Pos2,
    to_dark: bool,
}

struct BudsApp {
    controller: Arc<BudsController>,
    buds_tex: TextureHandle,
    glow_tex: TextureHandle,
    dark: bool,
    theme_anim: Option<ThemeTransition>,
    lang: Lang,
    settings_open: bool,
    toast: Option<(String, Instant)>,
    drain_l: DrainTracker,
    drain_r: DrainTracker,
}

impl BudsApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        install_multilingual_fonts(&cc.egui_ctx);
        cc.egui_ctx
            .style_mut(|style| style.interaction.selectable_labels = false);
        let buds_tex = load_texture(&cc.egui_ctx, "buds_fe_hero", BUDS_PNG);
        let glow_tex = load_texture(&cc.egui_ctx, "studio_glow", GLOW_PNG);
        let ctx_bg = cc.egui_ctx.clone();
        let controller = Arc::new(BudsController::start(Arc::new(move || {
            ctx_bg.request_repaint();
        })));
        Self {
            controller,
            buds_tex,
            glow_tex,
            dark: true,
            theme_anim: None,
            lang: load_saved_lang(),
            settings_open: false,
            toast: None,
            drain_l: DrainTracker::default(),
            drain_r: DrainTracker::default(),
        }
    }

    fn show_toast(&mut self, msg: impl Into<String>) {
        self.toast = Some((msg.into(), Instant::now()));
    }

    fn draw_battery_pill(
        ui: &mut egui::Ui,
        p: &Palette,
        lang: Lang,
        side: &str,
        pct: Option<u8>,
        sub: &str,
        wearing: bool,
        eta: Option<(u32, u32, bool)>,
    ) {
        let w = ui.available_width();
        let resp = Frame::new()
            .fill(p.pill)
            .corner_radius(CornerRadius::same(16))
            .inner_margin(Margin::symmetric(12, 10))
            .show(ui, |ui| {
                ui.set_width((w - 24.0).max(60.0));
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(Vec2::splat(20.0), Sense::hover());
                    ui.painter().circle_filled(r.center(), 10.0, p.card);
                    ui.painter().text(
                        r.center(),
                        Align2::CENTER_CENTER,
                        side,
                        FontId::proportional(11.0),
                        p.ink,
                    );
                    ui.add_space(4.0);
                    let pct_text = pct.map(|v| format!("{v}%")).unwrap_or_else(|| "--%".into());
                    ui.label(RichText::new(pct_text).size(18.0).color(p.ink).strong());
                });
                ui.add_space(6.0);
                let (bar, _) =
                    ui.allocate_exact_size(Vec2::new(ui.available_width(), 4.5), Sense::hover());
                ui.painter().rect_filled(bar, CornerRadius::same(3), p.divider);
                if let Some(v) = pct {
                    let frac = (v.min(100) as f32) / 100.0;
                    let (r, g, b) = battery_studio_rgb(Some(v), true);
                    let fill_rect =
                        Rect::from_min_size(bar.min, Vec2::new(bar.width() * frac, bar.height()));
                    ui.painter()
                        .rect_filled(fill_rect, CornerRadius::same(3), Color32::from_rgb(r, g, b));
                }
                ui.add_space(5.0);
                ui.label(
                    RichText::new(sub)
                        .size(11.0)
                        .color(if wearing { p.blue } else { p.muted })
                        .strong(),
                );
            })
            .response;

        if let Some((h, m, live)) = eta {
            resp.on_hover_ui_at_pointer(|ui| {
                ui.add(
                    Label::new(
                        RichText::new(eta_remaining(lang, h, m, live))
                            .size(12.0)
                            .color(p.ink)
                            .strong(),
                    )
                    .wrap_mode(TextWrapMode::Extend),
                );
            });
        }
    }
}

impl eframe::App for BudsApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Compute live palette & itsukistudyclub 650ms circular reveal progress
        let (p, turn_progress, reveal_info) = if let Some(anim) = &self.theme_anim {
            let elapsed = anim.started.elapsed().as_secs_f32();
            if elapsed >= THEME_REVEAL_SECS {
                let final_p = if self.dark { Palette::dark() } else { Palette::light() };
                self.theme_anim = None;
                (final_p, 1.0, None)
            } else {
                ctx.request_repaint();
                let raw_t = (elapsed / THEME_REVEAL_SECS).clamp(0.0, 1.0);
                let ease = 1.0 - (1.0 - raw_t).powi(3);
                let (from, to) = if anim.to_dark {
                    (Palette::light(), Palette::dark())
                } else {
                    (Palette::dark(), Palette::light())
                };
                let turn_t = (elapsed / ICON_TURN_SECS).clamp(0.0, 1.0);
                (Palette::lerp(from, to, ease), turn_t, Some((anim.origin, ease, anim.to_dark)))
            }
        } else {
            (if self.dark { Palette::dark() } else { Palette::light() }, 1.0, None)
        };

        let s = strings(self.lang);
        let st = self.controller.snapshot();

        if st.connected {
            self.drain_l.record(st.battery_l);
            self.drain_r.record(st.battery_r);
            ctx.input(|i| {
                if i.key_pressed(egui::Key::Num1) && self.controller.set_noise_mode(NoiseMode::Anc) {
                    self.show_toast(s.anc);
                } else if i.key_pressed(egui::Key::Num2)
                    && self.controller.set_noise_mode(NoiseMode::Off)
                {
                    self.show_toast(s.anc_off_toast);
                } else if i.key_pressed(egui::Key::Num3)
                    && self.controller.set_noise_mode(NoiseMode::Ambient)
                {
                    self.show_toast(s.ambient);
                }
            });
        }

        let mut visuals = if self.dark {
            egui::Visuals::dark()
        } else {
            egui::Visuals::light()
        };
        visuals.panel_fill = p.bg;
        visuals.window_fill = p.bg;
        visuals.popup_shadow = Shadow {
            offset: [0, 6],
            blur: 18,
            spread: 0,
            color: Color32::from_rgba_unmultiplied(0, 0, 0, 80),
        };
        ctx.set_visuals(visuals);

        egui::CentralPanel::default()
            .frame(Frame::new().fill(p.bg).inner_margin(Margin::symmetric(14, 12)))
            .show(ctx, |ui| {
                let scroll_w = (ui.available_width() - 10.0).max(260.0);
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.set_width(scroll_w);
                        ui.spacing_mut().item_spacing = Vec2::new(8.0, 12.0);

                        // Top Bar
                        ui.horizontal(|ui| {
                            ui.vertical(|ui| {
                                ui.spacing_mut().item_spacing.y = 1.0;
                                ui.label(
                                    RichText::new("GALAXY WEARABLE")
                                        .size(10.0)
                                        .color(p.muted)
                                        .strong(),
                                );
                                ui.label(
                                    RichText::new("Galaxy Buds FE")
                                        .size(21.0)
                                        .color(p.ink)
                                        .strong(),
                                );
                            });

                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                ui.spacing_mut().item_spacing.x = 8.0;
                                let (clicked, center) =
                                    draw_itsuki_theme_switch(ui, self.dark, &p, turn_progress);
                                if clicked {
                                    self.dark = !self.dark;
                                    self.theme_anim = Some(ThemeTransition {
                                        started: Instant::now(),
                                        origin: center,
                                        to_dark: self.dark,
                                    });
                                    ctx.request_repaint();
                                }

                                let conn_label = if st.connected {
                                    match &st.port {
                                        Some(port) => format!("{} · {port}", s.connected),
                                        None => s.connected.into(),
                                    }
                                } else {
                                    s.disconnected.into()
                                };
                                let btn = Frame::new()
                                    .fill(p.card)
                                    .stroke(Stroke::new(1.0_f32, p.card_border))
                                    .corner_radius(CornerRadius::same(16))
                                    .inner_margin(Margin::symmetric(10, 6))
                                    .show(ui, |ui| {
                                        ui.horizontal(|ui| {
                                            ui.spacing_mut().item_spacing.x = 6.0;
                                            let (drect, _) = ui
                                                .allocate_exact_size(Vec2::splat(8.0), Sense::hover());
                                            let dot_col = if st.connected {
                                                p.green
                                            } else if st.error.is_some() {
                                                p.red
                                            } else {
                                                p.amber
                                            };
                                            ui.painter().circle_filled(drect.center(), 4.0, dot_col);
                                            ui.label(
                                                RichText::new(conn_label)
                                                    .size(11.5)
                                                    .color(p.ink)
                                                    .strong(),
                                            );
                                        });
                                    });
                                if ui
                                    .interact(btn.response.rect, ui.id().with("reconn"), Sense::click())
                                    .clicked()
                                {
                                    self.controller.reconnect();
                                    self.show_toast(s.reconnecting_toast);
                                }
                            });
                        });

                        // Disconnected notice
                        if !st.connected {
                            if let Some(err) = &st.error {
                                Frame::new()
                                    .fill(Color32::from_rgba_unmultiplied(245, 158, 11, 30))
                                    .stroke(Stroke::new(
                                        1.0_f32,
                                        Color32::from_rgba_unmultiplied(245, 158, 11, 90),
                                    ))
                                    .corner_radius(CornerRadius::same(16))
                                    .inner_margin(Margin::symmetric(12, 10))
                                    .show(ui, |ui| {
                                        ui.set_width((scroll_w - 26.0).max(100.0));
                                        setting_row(ui, &p, s.connection_waiting, err, 88.0, |ui| {
                                            if ui
                                                .add(
                                                    egui::Button::new(
                                                        RichText::new(s.retry).size(11.5).strong(),
                                                    )
                                                    .fill(p.pill)
                                                    .corner_radius(CornerRadius::same(12)),
                                                )
                                                .clicked()
                                            {
                                                self.controller.reconnect();
                                            }
                                        });
                                    });
                            }
                        }

                        // 1. Hero Earbuds + Studio Gaussian Battery Backlight + Battery Cards
                        one_ui_card(&p, ui, |ui| {
                            let avail = ui.available_width();
                            ui.horizontal(|ui| {
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    let (bg, fg) = if !st.connected {
                                        (p.pill, p.muted)
                                    } else {
                                        match st.noise_mode {
                                            NoiseMode::Anc => (p.blue_soft, p.blue),
                                            NoiseMode::Ambient => (p.teal_soft, p.teal),
                                            NoiseMode::Off => (p.pill, p.muted),
                                        }
                                    };
                                    Frame::new()
                                        .fill(bg)
                                        .corner_radius(CornerRadius::same(12))
                                        .inner_margin(Margin::symmetric(10, 4))
                                        .show(ui, |ui| {
                                            let txt = if st.connected {
                                                match st.noise_mode {
                                                    NoiseMode::Anc => s.anc_short,
                                                    NoiseMode::Ambient => s.ambient_short,
                                                    NoiseMode::Off => s.off_short,
                                                }
                                            } else {
                                                s.waiting_badge
                                            };
                                            ui.label(RichText::new(txt).size(11.0).color(fg).strong());
                                        });
                                });
                            });

                            let (stage_rect, _) =
                                ui.allocate_exact_size(Vec2::new(avail, 134.0), Sense::hover());

                            // Silky-smooth GPU Gaussian studio backlight per earbud (ZERO concentric rings!)
                            let left_c = Pos2::new(stage_rect.center().x - 66.0, stage_rect.center().y + 2.0);
                            let right_c = Pos2::new(stage_rect.center().x + 66.0, stage_rect.center().y + 2.0);
                            let (lr, lg, lb) = if st.connected {
                                battery_studio_rgb(st.battery_l, self.dark)
                            } else {
                                battery_studio_rgb(None, self.dark)
                            };
                            let (rr, rg, rb) = if st.connected {
                                battery_studio_rgb(st.battery_r, self.dark)
                            } else {
                                battery_studio_rgb(None, self.dark)
                            };
                            let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
                            if self.dark {
                                let glow_size = Vec2::new(174.0, 156.0);
                                ui.painter().image(
                                    self.glow_tex.id(),
                                    Rect::from_center_size(left_c, glow_size),
                                    uv,
                                    Color32::from_rgba_unmultiplied(lr, lg, lb, 86),
                                );
                                ui.painter().image(
                                    self.glow_tex.id(),
                                    Rect::from_center_size(right_c, glow_size),
                                    uv,
                                    Color32::from_rgba_unmultiplied(rr, rg, rb, 86),
                                );
                            } else {
                                // On pure white cards, layer a wider diffused wash + richer inner halo
                                // so the battery color reads with the same visual clarity as dark mode.
                                for (size, alpha) in [
                                    (Vec2::new(230.0, 198.0), 140u8),
                                    (Vec2::new(194.0, 170.0), 215u8),
                                ] {
                                    ui.painter().image(
                                        self.glow_tex.id(),
                                        Rect::from_center_size(left_c, size),
                                        uv,
                                        Color32::from_rgba_unmultiplied(lr, lg, lb, alpha),
                                    );
                                    ui.painter().image(
                                        self.glow_tex.id(),
                                        Rect::from_center_size(right_c, size),
                                        uv,
                                        Color32::from_rgba_unmultiplied(rr, rg, rb, alpha),
                                    );
                                }
                            }

                            let tex_size = self.buds_tex.size_vec2();
                            let draw_w = (avail * 0.68).min(248.0);
                            let draw_h = draw_w * (tex_size.y / tex_size.x);
                            let img_rect =
                                Rect::from_center_size(stage_rect.center(), Vec2::new(draw_w, draw_h));
                            ui.painter().image(self.buds_tex.id(), img_rect, uv, Color32::WHITE);

                            ui.add_space(10.0);

                            let eta_l = st
                                .connected
                                .then(|| self.drain_l.estimate(st.battery_l, st.noise_mode))
                                .flatten();
                            let eta_r = st
                                .connected
                                .then(|| self.drain_r.estimate(st.battery_r, st.noise_mode))
                                .flatten();

                            let cols = if st.battery_case.is_some() { 3 } else { 2 };
                            ui.columns(cols, |columns| {
                                Self::draw_battery_pill(
                                    &mut columns[0],
                                    &p,
                                    self.lang,
                                    "L",
                                    st.battery_l,
                                    placement_label(self.lang, st.placement_l),
                                    st.placement_l == 1,
                                    eta_l,
                                );
                                Self::draw_battery_pill(
                                    &mut columns[1],
                                    &p,
                                    self.lang,
                                    "R",
                                    st.battery_r,
                                    placement_label(self.lang, st.placement_r),
                                    st.placement_r == 1,
                                    eta_r,
                                );
                                if cols == 3 {
                                    Self::draw_battery_pill(
                                        &mut columns[2],
                                        &p,
                                        self.lang,
                                        "C",
                                        st.battery_case,
                                        s.charging_case,
                                        false,
                                        None,
                                    );
                                }
                            });
                        });

                        // Interactive controls
                        ui.add_enabled_ui(st.connected, |ui| {
                            // 2. Noise Controls Card
                            one_ui_card(&p, ui, |ui| {
                                let mode_lbl = match st.noise_mode {
                                    NoiseMode::Anc => s.anc,
                                    NoiseMode::Off => s.off,
                                    NoiseMode::Ambient => s.ambient,
                                };
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new(s.noise_controls)
                                            .size(15.0)
                                            .color(p.ink)
                                            .strong(),
                                    );
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        ui.label(
                                            RichText::new(mode_lbl)
                                                .size(11.5)
                                                .color(p.muted)
                                                .strong(),
                                        );
                                    });
                                });
                                ui.add_space(10.0);

                                let modes = [
                                    (NoiseMode::Anc, s.anc_multiline, s.anc),
                                    (NoiseMode::Off, s.off, s.anc_off_toast),
                                    (NoiseMode::Ambient, s.ambient, s.ambient),
                                ];
                                ui.columns(3, |columns| {
                                    for (i, (mode, label, toast)) in modes.into_iter().enumerate() {
                                        let col = &mut columns[i];
                                        let active = st.noise_mode == mode;
                                        let (rect, resp) = col.allocate_exact_size(
                                            Vec2::new(col.available_width(), 96.0),
                                            Sense::click(),
                                        );
                                        if resp.hovered() && !active {
                                            col.painter().rect_filled(
                                                rect,
                                                CornerRadius::same(16),
                                                p.pill,
                                            );
                                        }
                                        let cpos = Pos2::new(rect.center().x, rect.top() + 33.0);
                                        if active {
                                            col.painter().circle_filled(cpos, 31.0, p.blue_soft);
                                        }
                                        col.painter().circle_filled(
                                            cpos,
                                            26.0,
                                            if active { p.blue } else { p.pill },
                                        );
                                        draw_nc_icon(
                                            col.painter(),
                                            cpos,
                                            mode,
                                            if active { Color32::WHITE } else { p.muted },
                                        );
                                        let text_col = if active { p.blue } else { p.muted };
                                        let lines: Vec<&str> = label.split('\n').collect();
                                        if lines.len() == 2 {
                                            col.painter().text(
                                                Pos2::new(rect.center().x, rect.top() + 72.0),
                                                Align2::CENTER_CENTER,
                                                lines[0],
                                                FontId::proportional(11.5),
                                                text_col,
                                            );
                                            col.painter().text(
                                                Pos2::new(rect.center().x, rect.top() + 86.0),
                                                Align2::CENTER_CENTER,
                                                lines[1],
                                                FontId::proportional(11.5),
                                                text_col,
                                            );
                                        } else {
                                            col.painter().text(
                                                Pos2::new(rect.center().x, rect.top() + 74.0),
                                                Align2::CENTER_CENTER,
                                                label,
                                                FontId::proportional(11.5),
                                                text_col,
                                            );
                                        }
                                        if resp.clicked() && self.controller.set_noise_mode(mode) {
                                            self.show_toast(toast);
                                        }
                                    }
                                });

                                if st.noise_mode == NoiseMode::Ambient {
                                    hairline(ui, &p);
                                    ui.label(
                                        RichText::new(s.ambient_volume)
                                            .size(12.5)
                                            .color(p.ink)
                                            .strong(),
                                    );
                                    ui.add_space(6.0);
                                    let seg_w = ui.available_width();
                                    Frame::new()
                                        .fill(p.pill)
                                        .corner_radius(CornerRadius::same(14))
                                        .inner_margin(Margin::same(4))
                                        .show(ui, |ui| {
                                            ui.set_width((seg_w - 8.0).max(100.0));
                                            ui.columns(3, |cols| {
                                                for (idx, lbl) in [
                                                    (0u8, s.vol_low),
                                                    (1, s.vol_mid),
                                                    (2, s.vol_high),
                                                ] {
                                                    let c = &mut cols[idx as usize];
                                                    let sel = st.ambient_volume == idx;
                                                    let (r, resp) = c.allocate_exact_size(
                                                        Vec2::new(c.available_width(), 30.0),
                                                        Sense::click(),
                                                    );
                                                    if sel {
                                                        c.painter().rect_filled(
                                                            r,
                                                            CornerRadius::same(10),
                                                            p.card,
                                                        );
                                                    }
                                                    c.painter().text(
                                                        r.center(),
                                                        Align2::CENTER_CENTER,
                                                        lbl,
                                                        FontId::proportional(12.5),
                                                        if sel { p.blue } else { p.muted },
                                                    );
                                                    if resp.clicked()
                                                        && self.controller.set_ambient_volume(idx)
                                                    {
                                                        self.show_toast(ambient_vol_toast(
                                                            self.lang, lbl,
                                                        ));
                                                    }
                                                }
                                            });
                                        });
                                }

                                hairline(ui, &p);
                                setting_row(
                                    ui,
                                    &p,
                                    s.one_earbud_title,
                                    s.one_earbud_desc,
                                    48.0,
                                    |ui| {
                                        if toggle_switch(ui, st.one_earbud_anc, &p) {
                                            let next = !st.one_earbud_anc;
                                            if self.controller.set_one_earbud_anc(next) {
                                                self.show_toast(if next {
                                                    s.one_earbud_on_toast
                                                } else {
                                                    s.one_earbud_off_toast
                                                });
                                            }
                                        }
                                    },
                                );
                            });

                            // 3. Touch Controls Card
                            one_ui_card(&p, ui, |ui| {
                                setting_row(ui, &p, s.touch_title, s.touch_desc, 48.0, |ui| {
                                    if toggle_switch(ui, st.touch_enabled, &p) {
                                        let next = !st.touch_enabled;
                                        if self.controller.set_touch_enabled(next) {
                                            self.show_toast(if next {
                                                s.touch_on_toast
                                            } else {
                                                s.touch_off_toast
                                            });
                                        }
                                    }
                                });
                                ui.add_space(8.0);
                                ui.horizontal_wrapped(|ui| {
                                    ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
                                    for chip in s.touch_chips {
                                        Frame::new()
                                            .fill(p.pill)
                                            .corner_radius(CornerRadius::same(12))
                                            .inner_margin(Margin::symmetric(9, 4))
                                            .show(ui, |ui| {
                                                ui.label(
                                                    RichText::new(chip)
                                                        .size(11.0)
                                                        .color(p.muted)
                                                        .strong(),
                                                );
                                            });
                                    }
                                });
                            });

                            // 4. Equalizer & Gaming Mode Card
                            one_ui_card(&p, ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new(s.equalizer)
                                            .size(15.0)
                                            .color(p.ink)
                                            .strong(),
                                    );
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        let name = s
                                            .eq_presets
                                            .get(st.eq_preset as usize)
                                            .copied()
                                            .unwrap_or(s.eq_presets[0]);
                                        ui.label(
                                            RichText::new(name)
                                                .size(11.5)
                                                .color(p.muted)
                                                .strong(),
                                        );
                                    });
                                });
                                ui.add_space(10.0);

                                for row in 0..3 {
                                    ui.columns(2, |cols| {
                                        for col in 0..2 {
                                            let c = &mut cols[col];
                                            let idx = (row * 2 + col) as u8;
                                            let active = st.eq_preset == idx;
                                            let (r, resp) = c.allocate_exact_size(
                                                Vec2::new(c.available_width(), 36.0),
                                                Sense::click(),
                                            );
                                            let fill = if active {
                                                p.blue_soft
                                            } else if resp.hovered() {
                                                p.pill_hover
                                            } else {
                                                p.pill
                                            };
                                            c.painter().rect_filled(r, CornerRadius::same(13), fill);
                                            if active {
                                                c.painter().rect_stroke(
                                                    r,
                                                    CornerRadius::same(13),
                                                    Stroke::new(1.5_f32, p.blue),
                                                    StrokeKind::Inside,
                                                );
                                            }
                                            c.painter().text(
                                                r.center(),
                                                Align2::CENTER_CENTER,
                                                s.eq_presets[idx as usize],
                                                FontId::proportional(12.5),
                                                if active { p.blue } else { p.ink },
                                            );
                                            if resp.clicked() && self.controller.set_eq_preset(idx) {
                                                self.show_toast(eq_toast(
                                                    self.lang,
                                                    s.eq_presets[idx as usize],
                                                ));
                                            }
                                        }
                                    });
                                    if row < 2 {
                                        ui.add_space(6.0);
                                    }
                                }

                                hairline(ui, &p);
                                setting_row(
                                    ui,
                                    &p,
                                    s.game_mode_title,
                                    s.game_mode_desc,
                                    48.0,
                                    |ui| {
                                        if toggle_switch(ui, st.game_mode, &p) {
                                            let next = !st.game_mode;
                                            if self.controller.set_game_mode(next) {
                                                self.show_toast(if next {
                                                    s.game_on_toast
                                                } else {
                                                    s.game_off_toast
                                                });
                                            }
                                        }
                                    },
                                );
                            });

                            // 5. Find My Earbuds Card (fixed Buds FE 166/160/161 support)
                            one_ui_card(&p, ui, |ui| {
                                let desc = if st.finding
                                    && (st.placement_l == 1 || st.placement_r == 1)
                                {
                                    s.find_wearing_hint
                                } else {
                                    s.find_desc
                                };
                                setting_row(ui, &p, s.find_title, desc, 84.0, |ui| {
                                    let label = if st.finding { s.find_stop } else { s.find_start };
                                    let fill = if st.finding { p.red } else { p.pill };
                                    let fg = if st.finding { Color32::WHITE } else { p.ink };
                                    let (r, resp) = ui.allocate_exact_size(
                                        Vec2::new(82.0, 32.0),
                                        Sense::click(),
                                    );
                                    ui.painter().rect_filled(r, CornerRadius::same(16), fill);
                                    ui.painter().text(
                                        r.center(),
                                        Align2::CENTER_CENTER,
                                        label,
                                        FontId::proportional(12.5),
                                        fg,
                                    );
                                    if resp.clicked() {
                                        let next = !st.finding;
                                        if self.controller.set_finding(next) {
                                            self.show_toast(if next {
                                                s.find_ringing_toast
                                            } else {
                                                s.find_stopped_toast
                                            });
                                        }
                                    }
                                });
                            });
                        });

                        // Bottom breathing space so floating bottom-left settings button never covers content
                        ui.add_space(56.0);
                    });
            });

        // Floating bottom-left Settings FAB (always stays pinned over scroll!)
        egui::Area::new(egui::Id::new("fab_settings"))
            .order(Order::Foreground)
            .anchor(Align2::LEFT_BOTTOM, Vec2::new(16.0, -16.0))
            .show(ctx, |ui| {
                let (rect, resp) = ui.allocate_exact_size(Vec2::splat(42.0), Sense::click());
                let fill = if self.settings_open {
                    p.blue
                } else if resp.hovered() {
                    p.pill_hover
                } else {
                    p.card
                };
                let shadow_col = Color32::from_rgba_unmultiplied(0, 0, 0, if self.dark { 110 } else { 42 });
                ui.painter().circle_filled(rect.center() + Vec2::new(0.0, 3.0), 21.0, shadow_col);
                ui.painter().circle_filled(rect.center(), 21.0, fill);
                ui.painter().circle_stroke(
                    rect.center(),
                    21.0,
                    Stroke::new(1.0_f32, if self.settings_open { p.blue } else { p.card_border }),
                );
                draw_gear_icon(
                    ui.painter(),
                    rect.center(),
                    if self.settings_open { Color32::WHITE } else { p.ink },
                );
                if resp.clicked() {
                    self.settings_open = !self.settings_open;
                }
            });

        // Floating Language Settings Popover above bottom-left FAB
        if self.settings_open {
            egui::Area::new(egui::Id::new("settings_popover"))
                .order(Order::Foreground)
                .anchor(Align2::LEFT_BOTTOM, Vec2::new(16.0, -68.0))
                .show(ctx, |ui| {
                    Frame::new()
                        .fill(p.card)
                        .stroke(Stroke::new(1.0_f32, p.card_border))
                        .corner_radius(CornerRadius::same(20))
                        .inner_margin(Margin::same(14))
                        .shadow(Shadow {
                            offset: [0, 8],
                            blur: 24,
                            spread: 0,
                            color: Color32::from_rgba_unmultiplied(0, 0, 0, 95),
                        })
                        .show(ui, |ui| {
                            ui.set_width(214.0);
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(s.settings_title)
                                        .size(14.5)
                                        .color(p.ink)
                                        .strong(),
                                );
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    ui.label(
                                        RichText::new(s.language_section)
                                            .size(11.0)
                                            .color(p.muted)
                                            .strong(),
                                    );
                                });
                            });
                            ui.add_space(8.0);
                            for lang in ALL_LANGS {
                                let active = self.lang == lang;
                                let (r, resp) = ui.allocate_exact_size(
                                    Vec2::new(ui.available_width(), 34.0),
                                    Sense::click(),
                                );
                                let fill = if active {
                                    p.blue_soft
                                } else if resp.hovered() {
                                    p.pill_hover
                                } else {
                                    Color32::TRANSPARENT
                                };
                                ui.painter().rect_filled(r, CornerRadius::same(11), fill);
                                if active {
                                    ui.painter().rect_stroke(
                                        r,
                                        CornerRadius::same(11),
                                        Stroke::new(1.2_f32, p.blue),
                                        StrokeKind::Inside,
                                    );
                                }
                                let flag_rect = Rect::from_min_size(
                                    Pos2::new(r.left() + 10.0, r.center().y - 7.5),
                                    Vec2::new(22.0, 15.0),
                                );
                                draw_flag(ui.painter(), flag_rect, lang);
                                ui.painter().text(
                                    Pos2::new(flag_rect.right() + 10.0, r.center().y),
                                    Align2::LEFT_CENTER,
                                    lang.native_name(),
                                    FontId::proportional(13.0),
                                    if active { p.blue } else { p.ink },
                                );
                                if resp.clicked() {
                                    self.lang = lang;
                                    save_lang(lang);
                                    self.settings_open = false;
                                    self.show_toast(lang.native_name());
                                }
                                ui.add_space(3.0);
                            }
                        });
                });
        }

        // Single-line auto-extending toast notification
        if let Some((msg, at)) = &self.toast {
            if at.elapsed() < Duration::from_secs(2) {
                ctx.request_repaint_after(Duration::from_millis(200));
                egui::Area::new(egui::Id::new("toast"))
                    .order(Order::Foreground)
                    .anchor(Align2::CENTER_BOTTOM, Vec2::new(0.0, -18.0))
                    .show(ctx, |ui| {
                        Frame::new()
                            .fill(Color32::from_rgb(28, 30, 38))
                            .stroke(Stroke::new(
                                1.0_f32,
                                Color32::from_rgba_unmultiplied(255, 255, 255, 28),
                            ))
                            .corner_radius(CornerRadius::same(18))
                            .inner_margin(Margin::symmetric(18, 9))
                            .show(ui, |ui| {
                                ui.add(
                                    Label::new(
                                        RichText::new(msg)
                                            .size(12.5)
                                            .color(Color32::WHITE)
                                            .strong(),
                                    )
                                    .wrap_mode(TextWrapMode::Extend),
                                );
                            });
                    });
            } else {
                self.toast = None;
            }
        }

        // itsukistudyclub.com expanding circular wave sweep over the viewport during 650ms theme transition
        if let Some((origin, ease, to_dark)) = reveal_info {
            let screen = ctx.screen_rect();
            let max_r = (origin.x.max(screen.width() - origin.x))
                .hypot(origin.y.max(screen.height() - origin.y));
            let r = max_r * ease;
            let wave_alpha = ((1.0 - ease) * 70.0).round() as u8;
            let wave_col = if to_dark {
                Color32::from_rgba_unmultiplied(20, 24, 34, wave_alpha)
            } else {
                Color32::from_rgba_unmultiplied(255, 255, 255, wave_alpha)
            };
            let ring_alpha = ((1.0 - ease) * 145.0).round() as u8;
            let ring_col = Color32::from_rgba_unmultiplied(
                p.blue.r(),
                p.blue.g(),
                p.blue.b(),
                ring_alpha,
            );
            let painter = ctx.layer_painter(egui::LayerId::new(
                Order::Tooltip,
                egui::Id::new("theme_reveal_wave"),
            ));
            painter.circle_filled(origin, r, wave_col);
            painter.circle_stroke(origin, r, Stroke::new(2.0_f32, ring_col));
        }
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.controller.stop();
    }
}

fn main() -> eframe::Result<()> {
    if std::env::args().any(|a| a == "--check-live") {
        let port = protocol::find_buds_port();
        println!("REGISTRY_PORT={port:?}");
        let ctrl = BudsController::start(Arc::new(|| {}));
        for _ in 0..20 {
            let st = ctrl.snapshot();
            if st.connected && st.battery_l.is_some() {
                println!(
                    "LIVE_OK port={:?} L={:?}% R={:?}% mode={:?} eq={}",
                    st.port, st.battery_l, st.battery_r, st.noise_mode, st.eq_preset
                );
                ctrl.stop();
                return Ok(());
            }
            std::thread::sleep(Duration::from_millis(200));
        }
        let st = ctrl.snapshot();
        ctrl.stop();
        panic!("Failed to connect live: {:?}", st.error);
    }

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Galaxy Buds FE")
            .with_inner_size([450.0, 840.0])
            .with_min_inner_size([400.0, 620.0])
            .with_icon(load_window_icon()),
        ..Default::default()
    };

    eframe::run_native(
        "Galaxy Buds FE",
        options,
        Box::new(|cc| Ok(Box::new(BudsApp::new(cc)))),
    )
}
