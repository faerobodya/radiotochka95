use eframe::egui::{self, Color32, Pos2, Rect, Stroke, Vec2};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ThemeMode {
    RadioTochka95,
    NewYear1998,
    GeoCities1997,
}

impl ThemeMode {
    pub fn label(&self) -> &'static str {
        match self {
            ThemeMode::RadioTochka95 => "Радіо-Точка 1995",
            ThemeMode::NewYear1998 => "Новорічна Гірлянда 1998",
            ThemeMode::GeoCities1997 => "GeoCities / Win95 1997",
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Palette {
    pub bg: Color32,
    pub panel: Color32,
    pub highlight: Color32,
    pub shadow: Color32,
    pub dark_shadow: Color32,
    pub title_bar: Color32,
    pub title_text: Color32,
    pub text: Color32,
    pub muted_text: Color32,
    pub lcd_bg: Color32,
    pub lcd_fg: Color32,
    pub lcd_amber: Color32,
    pub accent: Color32,
}

pub fn get_palette(mode: ThemeMode) -> Palette {
    match mode {
        ThemeMode::RadioTochka95 => Palette {
            bg: Color32::from_rgb(218, 206, 178),        // Warm bakelite ivory
            panel: Color32::from_rgb(228, 218, 194),     // Cream plastic
            highlight: Color32::from_rgb(252, 248, 236), // Top/left bevel
            shadow: Color32::from_rgb(140, 126, 100),    // Inner shadow
            dark_shadow: Color32::from_rgb(56, 42, 30),  // Dark walnut frame
            title_bar: Color32::from_rgb(92, 52, 28),    // Bakelite brown bar
            title_text: Color32::from_rgb(255, 238, 190),
            text: Color32::from_rgb(28, 20, 14),
            muted_text: Color32::from_rgb(96, 78, 58),
            lcd_bg: Color32::from_rgb(10, 24, 14),
            lcd_fg: Color32::from_rgb(65, 255, 95),
            lcd_amber: Color32::from_rgb(255, 190, 40),
            accent: Color32::from_rgb(210, 58, 24),
        },
        ThemeMode::NewYear1998 => Palette {
            bg: Color32::from_rgb(16, 24, 48),           // Midnight winter sky
            panel: Color32::from_rgb(28, 40, 74),        // Retro navy panel
            highlight: Color32::from_rgb(125, 155, 215), // Frost bevel
            shadow: Color32::from_rgb(14, 20, 38),
            dark_shadow: Color32::from_rgb(6, 10, 22),
            title_bar: Color32::from_rgb(140, 18, 36),   // Festive crimson bar
            title_text: Color32::from_rgb(255, 244, 160),
            text: Color32::from_rgb(235, 244, 255),
            muted_text: Color32::from_rgb(150, 185, 230),
            lcd_bg: Color32::from_rgb(4, 14, 22),
            lcd_fg: Color32::from_rgb(0, 255, 200),
            lcd_amber: Color32::from_rgb(255, 220, 60),
            accent: Color32::from_rgb(255, 65, 90),
        },
        ThemeMode::GeoCities1997 => Palette {
            bg: Color32::from_rgb(0, 128, 128),          // Classic Win95 Teal
            panel: Color32::from_rgb(192, 192, 192),     // Authentic Win95 Silver
            highlight: Color32::from_rgb(255, 255, 255), // Crisp white edge
            shadow: Color32::from_rgb(128, 128, 128),
            dark_shadow: Color32::from_rgb(0, 0, 0),
            title_bar: Color32::from_rgb(0, 0, 128),     // Classic Win95 Navy
            title_text: Color32::from_rgb(255, 255, 255),
            text: Color32::from_rgb(0, 0, 0),
            muted_text: Color32::from_rgb(64, 64, 64),
            lcd_bg: Color32::from_rgb(8, 8, 20),         // GeoCities starry LCD
            lcd_fg: Color32::from_rgb(57, 255, 20),
            lcd_amber: Color32::from_rgb(255, 255, 0),
            accent: Color32::from_rgb(255, 0, 128),
        },
    }
}

pub fn install_retro_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();

    // Load genuine Windows 95/98 system fonts with full Ukrainian Cyrillic support
    if let Ok(tahoma) = std::fs::read(r"C:\Windows\Fonts\tahoma.ttf") {
        fonts.font_data.insert(
            "tahoma".to_owned(),
            egui::FontData::from_owned(tahoma).into(),
        );
        fonts
            .families
            .entry(egui::FontFamily::Proportional)
            .or_default()
            .insert(0, "tahoma".to_owned());
    }

    if let Ok(lucon) = std::fs::read(r"C:\Windows\Fonts\lucon.ttf") {
        fonts.font_data.insert(
            "lucon".to_owned(),
            egui::FontData::from_owned(lucon).into(),
        );
        fonts
            .families
            .entry(egui::FontFamily::Monospace)
            .or_default()
            .insert(0, "lucon".to_owned());
    } else if let Ok(cour) = std::fs::read(r"C:\Windows\Fonts\cour.ttf") {
        fonts.font_data.insert(
            "cour".to_owned(),
            egui::FontData::from_owned(cour).into(),
        );
        fonts
            .families
            .entry(egui::FontFamily::Monospace)
            .or_default()
            .insert(0, "cour".to_owned());
    }

    ctx.set_fonts(fonts);
}

pub fn apply_win95_style(ctx: &egui::Context, mode: ThemeMode) {
    let pal = get_palette(mode);
    let mut style = (*ctx.style()).clone();
    style.visuals.window_fill = pal.panel;
    style.visuals.panel_fill = pal.panel;
    style.visuals.extreme_bg_color = pal.lcd_bg;
    style.visuals.faint_bg_color = pal.bg;
    style.visuals.override_text_color = Some(pal.text);
    style.visuals.window_corner_radius = egui::CornerRadius::ZERO;
    style.visuals.widgets.noninteractive.corner_radius = egui::CornerRadius::ZERO;
    style.visuals.widgets.inactive.corner_radius = egui::CornerRadius::ZERO;
    style.visuals.widgets.hovered.corner_radius = egui::CornerRadius::ZERO;
    style.visuals.widgets.active.corner_radius = egui::CornerRadius::ZERO;

    style.visuals.widgets.inactive.bg_fill = pal.panel;
    style.visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, pal.shadow);
    style.visuals.widgets.hovered.bg_fill = pal.highlight;
    style.visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, pal.dark_shadow);
    style.visuals.widgets.active.bg_fill = pal.shadow;
    style.visuals.selection.bg_fill = pal.title_bar;
    style.visuals.selection.stroke = Stroke::new(1.0, pal.title_text);

    ctx.set_style(style);
}

/// Draw classic Win95 3D beveled border (raised or sunken)
pub fn draw_bevel(painter: &egui::Painter, rect: Rect, pal: Palette, sunken: bool, fill: Option<Color32>) {
    if let Some(bg) = fill {
        painter.rect_filled(rect, 0.0, bg);
    }
    let (tl, tl2, br, br2) = if sunken {
        (pal.shadow, pal.dark_shadow, pal.highlight, pal.panel)
    } else {
        (pal.highlight, pal.panel, pal.dark_shadow, pal.shadow)
    };
    let l = rect.left();
    let r = rect.right();
    let t = rect.top();
    let b = rect.bottom();

    // Outer bevel
    painter.line_segment([Pos2::new(l, t), Pos2::new(r, t)], Stroke::new(1.0, tl));
    painter.line_segment([Pos2::new(l, t), Pos2::new(l, b)], Stroke::new(1.0, tl));
    painter.line_segment([Pos2::new(l, b), Pos2::new(r, b)], Stroke::new(1.0, br));
    painter.line_segment([Pos2::new(r, t), Pos2::new(r, b)], Stroke::new(1.0, br));

    // Inner bevel
    if rect.width() > 4.0 && rect.height() > 4.0 {
        painter.line_segment(
            [Pos2::new(l + 1.0, t + 1.0), Pos2::new(r - 1.0, t + 1.0)],
            Stroke::new(1.0, tl2),
        );
        painter.line_segment(
            [Pos2::new(l + 1.0, t + 1.0), Pos2::new(l + 1.0, b - 1.0)],
            Stroke::new(1.0, tl2),
        );
        painter.line_segment(
            [Pos2::new(l + 1.0, b - 1.0), Pos2::new(r - 1.0, b - 1.0)],
            Stroke::new(1.0, br2),
        );
        painter.line_segment(
            [Pos2::new(r - 1.0, t + 1.0), Pos2::new(r - 1.0, b - 1.0)],
            Stroke::new(1.0, br2),
        );
    }
}

/// Retro 90s Win95 clickable push button with bevel press effect & auto-fit width (never overflows!)
pub fn retro_button(ui: &mut egui::Ui, label: &str, pal: Palette, active: bool, min_size: Vec2) -> egui::Response {
    let text_col = if active { pal.title_text } else { pal.text };
    let font = egui::FontId::proportional(12.0);
    let galley = ui.painter().layout_no_wrap(label.to_string(), font, text_col);
    let alloc_size = Vec2::new(
        min_size.x.max(galley.size().x + 14.0),
        min_size.y.max(galley.size().y + 6.0),
    );
    let (rect, resp) = ui.allocate_at_least(alloc_size, egui::Sense::click());
    let pressed = resp.is_pointer_button_down_on() || active;
    let fill = if active {
        pal.title_bar
    } else if resp.hovered() {
        Color32::from_rgb(
            pal.panel.r().saturating_add(16),
            pal.panel.g().saturating_add(16),
            pal.panel.b().saturating_add(16),
        )
    } else {
        pal.panel
    };
    draw_bevel(ui.painter(), rect, pal, pressed, Some(fill));

    let offset = if pressed { Vec2::new(1.0, 1.0) } else { Vec2::ZERO };
    let text_pos = rect.center() - galley.size() * 0.5 + offset;
    ui.painter()
        .with_clip_rect(rect.shrink(2.0))
        .galley(text_pos, galley, text_col);
    resp
}

/// Authentic GeoCities 1997 rainbow horizontal bar
pub fn draw_rainbow_hr(ui: &mut egui::Ui) {
    let w = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 4.0), egui::Sense::hover());
    let colors = [
        Color32::from_rgb(255, 0, 0),
        Color32::from_rgb(255, 165, 0),
        Color32::from_rgb(255, 255, 0),
        Color32::from_rgb(0, 220, 60),
        Color32::from_rgb(0, 190, 255),
        Color32::from_rgb(210, 60, 255),
    ];
    let seg_w = rect.width() / colors.len() as f32;
    for (i, c) in colors.iter().enumerate() {
        let r = Rect::from_min_max(
            Pos2::new(rect.left() + i as f32 * seg_w, rect.top()),
            Pos2::new(rect.left() + (i + 1) as f32 * seg_w, rect.bottom()),
        );
        ui.painter().rect_filled(r, 0.0, *c);
    }
}

/// Authentic Ukrainian "Радіо-точка" perforated speaker grille
pub fn draw_speaker_grille(ui: &mut egui::Ui, pal: Palette, pulse: f32, size: Vec2) {
    let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
    let grille_bg = Color32::from_rgb(66, 48, 34);
    draw_bevel(ui.painter(), rect, pal, true, Some(grille_bg));

    let inner = rect.shrink(6.0);
    let step = 7.0f32;
    let cols = (inner.width() / step) as i32;
    let rows = (inner.height() / step) as i32;
    let center = inner.center();

    for r in 0..rows {
        for c in 0..cols {
            let x = inner.left() + 3.5 + c as f32 * step;
            let y = inner.top() + 3.5 + r as f32 * step;
            let dist = Pos2::new(x, y).distance(center) / (inner.width() * 0.5).max(1.0);
            let cone_vib = ((1.0 - dist).max(0.0) * pulse * 0.7).clamp(0.0, 0.8);
            let radius = 1.7 + cone_vib;
            let hole_col = if dist < 0.55 && pulse > 0.05 {
                Color32::from_rgb(28, 18, 12)
            } else {
                Color32::from_rgb(18, 12, 8)
            };
            ui.painter().circle_filled(Pos2::new(x, y), radius, hole_col);
        }
    }

    // Center vintage metallic emblem on speaker grille
    let badge = Rect::from_center_size(center, Vec2::new(58.0, 18.0));
    draw_bevel(
        ui.painter(),
        badge,
        pal,
        false,
        Some(Color32::from_rgb(198, 178, 138)),
    );
    ui.painter().text(
        badge.center(),
        egui::Align2::CENTER_CENTER,
        "ДРТ-95",
        egui::FontId::monospace(10.5),
        Color32::from_rgb(42, 26, 16),
    );
}

/// Interactive analog bakelite rotary volume knob
pub fn draw_rotary_knob(ui: &mut egui::Ui, value: &mut f32, pal: Palette, label: &str) -> bool {
    let mut changed = false;
    ui.vertical_centered(|ui| {
        let size = Vec2::new(66.0, 66.0);
        let (rect, resp) = ui.allocate_at_least(size, egui::Sense::click_and_drag());

        if resp.dragged() {
            let delta = -resp.drag_delta().y + resp.drag_delta().x * 0.5;
            *value = (*value + delta * 0.006).clamp(0.0, 1.0);
            changed = true;
        }
        if resp.hovered() {
            let scroll = ui.input(|i| i.raw_scroll_delta.y);
            if scroll.abs() > 0.1 {
                *value = (*value + scroll * 0.0012).clamp(0.0, 1.0);
                changed = true;
            }
        }

        let center = rect.center();
        let p = ui.painter();

        // Scale tick marks (-135 deg to +135 deg)
        for i in 0..=10 {
            let t = i as f32 / 10.0;
            let ang = (-135.0 + t * 270.0).to_radians() - std::f32::consts::FRAC_PI_2;
            let r1 = 26.0;
            let r2 = if i % 5 == 0 { 31.0 } else { 29.0 };
            let tick_col = if t <= *value { pal.accent } else { pal.muted_text };
            p.line_segment(
                [
                    center + Vec2::new(ang.cos() * r1, ang.sin() * r1),
                    center + Vec2::new(ang.cos() * r2, ang.sin() * r2),
                ],
                Stroke::new(1.5, tick_col),
            );
        }

        // Knob shadow + bakelite body + ridged rim
        p.circle_filled(center + Vec2::new(2.0, 2.0), 22.0, pal.dark_shadow);
        p.circle_filled(center, 22.0, Color32::from_rgb(48, 44, 40));
        p.circle_stroke(center, 22.0, Stroke::new(1.5, pal.highlight));
        p.circle_filled(center, 16.0, Color32::from_rgb(72, 66, 60));

        // Pointer notch
        let cur_ang = (-135.0 + (*value) * 270.0).to_radians() - std::f32::consts::FRAC_PI_2;
        p.line_segment(
            [
                center + Vec2::new(cur_ang.cos() * 4.0, cur_ang.sin() * 4.0),
                center + Vec2::new(cur_ang.cos() * 19.0, cur_ang.sin() * 19.0),
            ],
            Stroke::new(3.0, Color32::from_rgb(255, 232, 175)),
        );

        ui.label(
            egui::RichText::new(format!("{label}: {}%", (*value * 100.0).round() as i32))
                .size(10.5)
                .color(pal.text),
        );
    });
    changed
}

/// Winamp-style 20-band LED spectrum analyzer
pub fn draw_vfd_spectrum(ui: &mut egui::Ui, spectrum: &[f32; 20], peaks: &[f32; 20], pal: Palette, size: Vec2) {
    let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
    draw_bevel(ui.painter(), rect, pal, true, Some(pal.lcd_bg));

    let inner = rect.shrink(5.0);
    let bars = 20;
    let gap = 2.0;
    let bar_w = ((inner.width() - gap * (bars - 1) as f32) / bars as f32).max(2.0);
    let segs = 12;
    let seg_h = (inner.height() / segs as f32).max(2.0);

    for i in 0..bars {
        let x0 = inner.left() + i as f32 * (bar_w + gap);
        let level = spectrum[i].clamp(0.0, 1.0);
        let lit_segs = (level * segs as f32).round() as usize;

        for s in 0..segs {
            let y1 = inner.bottom() - s as f32 * seg_h;
            let y0 = y1 - seg_h + 1.5;
            let seg_rect = Rect::from_min_max(Pos2::new(x0, y0), Pos2::new(x0 + bar_w, y1));
            let col = if s < lit_segs {
                if s >= 10 {
                    Color32::from_rgb(255, 45, 45)
                } else if s >= 7 {
                    Color32::from_rgb(255, 220, 30)
                } else {
                    pal.lcd_fg
                }
            } else {
                Color32::from_rgba_unmultiplied(pal.lcd_fg.r(), pal.lcd_fg.g(), pal.lcd_fg.b(), 18)
            };
            ui.painter().rect_filled(seg_rect, 0.0, col);
        }

        // Falling peak dot
        let peak_y = inner.bottom() - peaks[i].clamp(0.0, 1.0) * (inner.height() - 2.0);
        ui.painter().rect_filled(
            Rect::from_min_max(Pos2::new(x0, peak_y - 2.0), Pos2::new(x0 + bar_w, peak_y)),
            0.0,
            Color32::WHITE,
        );
    }
}

/// Classic 90s dual analog needle VU meter
pub fn draw_analog_vu(ui: &mut egui::Ui, vu_l: f32, vu_r: f32, pal: Palette, size: Vec2) {
    let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
    let warm_bg = Color32::from_rgb(250, 222, 154);
    draw_bevel(ui.painter(), rect, pal, true, Some(warm_bg));

    let half_w = rect.width() / 2.0;
    for (idx, (ch_name, val)) in [("L", vu_l), ("R", vu_r)].iter().enumerate() {
        let sub = Rect::from_min_max(
            Pos2::new(rect.left() + idx as f32 * half_w + 3.0, rect.top() + 3.0),
            Pos2::new(rect.left() + (idx + 1) as f32 * half_w - 3.0, rect.bottom() - 3.0),
        );
        let pivot = Pos2::new(sub.center().x, sub.bottom() + 6.0);
        let radius = sub.height() * 0.92;

        // Scale arc ticks (-42 deg to +42 deg)
        for s in 0..=8 {
            let t = s as f32 / 8.0;
            let a = (-42.0 + t * 84.0).to_radians() - std::f32::consts::FRAC_PI_2;
            let c = if s >= 6 {
                Color32::from_rgb(210, 25, 25)
            } else {
                Color32::from_rgb(35, 28, 18)
            };
            ui.painter().line_segment(
                [
                    pivot + Vec2::new(a.cos() * (radius - 5.0), a.sin() * (radius - 5.0)),
                    pivot + Vec2::new(a.cos() * radius, a.sin() * radius),
                ],
                Stroke::new(1.5, c),
            );
        }

        // Needle
        let ang = (-42.0 + val.clamp(0.0, 1.0) * 84.0).to_radians() - std::f32::consts::FRAC_PI_2;
        ui.painter().line_segment(
            [
                pivot,
                pivot + Vec2::new(ang.cos() * (radius - 1.0), ang.sin() * (radius - 1.0)),
            ],
            Stroke::new(1.8, Color32::from_rgb(190, 25, 20)),
        );
        ui.painter().text(
            Pos2::new(sub.left() + 6.0, sub.top() + 3.0),
            egui::Align2::LEFT_TOP,
            format!("VU {ch_name}"),
            egui::FontId::monospace(9.5),
            Color32::from_rgb(45, 32, 18),
        );
    }
}

/// Retro 90s New Year neon bulb garland draped across the top bar
pub fn draw_neon_garland(ui: &mut egui::Ui, time_sec: f64, pattern: usize) {
    let w = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 28.0), egui::Sense::hover());
    let p = ui.painter();

    // Scalloped dark pine cord
    let cord_col = Color32::from_rgb(22, 92, 38);
    let mut prev: Option<Pos2> = None;
    let steps = (w / 10.0).max(8.0) as i32;
    for i in 0..=steps {
        let x = rect.left() + (i as f32 / steps as f32) * rect.width();
        let sag = ((x * 0.045).sin().abs()) * 9.0;
        let pt = Pos2::new(x, rect.top() + 3.0 + sag);
        if let Some(p0) = prev {
            p.line_segment([p0, pt], Stroke::new(2.2, cord_col));
        }
        prev = Some(pt);
    }

    let colors = [
        Color32::from_rgb(255, 45, 55),   // Neon Red
        Color32::from_rgb(255, 220, 35),  // Warm Gold
        Color32::from_rgb(45, 255, 110),  // Emerald
        Color32::from_rgb(35, 215, 255),  // Electric Cyan
        Color32::from_rgb(255, 65, 235),  // Neon Magenta
    ];

    let tick = (time_sec * 2.8) as usize;
    let spacing = 26.0;
    let count = (rect.width() / spacing) as usize;

    for i in 0..count {
        let x = rect.left() + 14.0 + i as f32 * spacing;
        let sag = ((x * 0.045).sin().abs()) * 9.0;
        let y = rect.top() + 4.0 + sag;

        // Socket cap
        p.rect_filled(
            Rect::from_center_size(Pos2::new(x, y + 2.0), Vec2::new(5.0, 4.0)),
            0.0,
            Color32::from_rgb(48, 52, 56),
        );

        let base = colors[i % colors.len()];
        let lit = match pattern % 3 {
            0 => (i + tick) % 2 == 0,
            1 => (i + tick) % 3 != 0,
            _ => ((time_sec * 3.5 + i as f64 * 0.7).sin()) > -0.2,
        };

        let bulb_center = Pos2::new(x, y + 9.0);
        if lit {
            // Soft neon halo layers
            p.circle_filled(
                bulb_center,
                11.0,
                Color32::from_rgba_unmultiplied(base.r(), base.g(), base.b(), 34),
            );
            p.circle_filled(
                bulb_center,
                7.0,
                Color32::from_rgba_unmultiplied(base.r(), base.g(), base.b(), 85),
            );
            p.circle_filled(bulb_center, 4.2, base);
            p.circle_filled(bulb_center + Vec2::new(-1.2, -1.2), 1.3, Color32::WHITE);
        } else {
            p.circle_filled(
                bulb_center,
                4.0,
                Color32::from_rgb(base.r() / 4, base.g() / 4, base.b() / 4),
            );
        }
    }
}

/// Retro pixel snowfall across the viewport
pub fn draw_pixel_snow(painter: &egui::Painter, rect: Rect, time_sec: f64) {
    let count = 42;
    for i in 0..count {
        let seed = i as f64 * 17.371;
        let speed = 22.0 + (i % 5) as f64 * 9.0;
        let x_norm = ((seed * 0.618).fract() + (time_sec * 0.03 + seed).sin() * 0.025).rem_euclid(1.0);
        let y_norm = ((seed * 0.317) + (time_sec * speed) / rect.height().max(200.0) as f64).rem_euclid(1.0);

        let x = rect.left() + (x_norm as f32 * rect.width()).round();
        let y = rect.top() + (y_norm as f32 * rect.height()).round();
        let sz = if i % 4 == 0 { 3.0 } else { 2.0 };
        painter.rect_filled(
            Rect::from_min_size(Pos2::new(x, y), Vec2::splat(sz)),
            0.0,
            Color32::from_rgba_unmultiplied(235, 248, 255, 190),
        );
    }
}

/// Retro VFD digital countdown to New Year
pub fn draw_new_year_countdown(ui: &mut egui::Ui, pal: Palette, time_sec: f64, is_ru: bool) {
    use chrono::{Datelike, Local, NaiveDate, TimeZone};
    let now = Local::now();
    let target_year = now.year() + 1;
    let target_naive = NaiveDate::from_ymd_opt(target_year, 1, 1)
        .unwrap()
        .and_hms_opt(0, 0, 0)
        .unwrap();
    let target = Local
        .from_local_datetime(&target_naive)
        .single()
        .unwrap_or_else(|| now);
    let secs = (target.signed_duration_since(now).num_seconds()).max(0);
    let days = secs / 86400;
    let hours = (secs % 86400) / 3600;
    let mins = (secs % 3600) / 60;
    let rem_s = secs % 60;

    let sep = if ((time_sec * 2.0) as i32) % 2 == 0 {
        ":"
    } else {
        " "
    };
    let txt = if is_ru {
        format!(
            "🎄 ДО НОВОГО {target_year} ГОДА:  {days} дн.  {hours:02}{sep}{mins:02}{sep}{rem_s:02}  ★"
        )
    } else {
        format!(
            "🎄 ДО НОВОГО {target_year} РОКУ:  {days} дн.  {hours:02}{sep}{mins:02}{sep}{rem_s:02}  ★"
        )
    };

    let w = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 24.0), egui::Sense::hover());
    draw_bevel(ui.painter(), rect, pal, true, Some(pal.lcd_bg));
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        txt,
        egui::FontId::monospace(12.5),
        pal.lcd_amber,
    );
}

/// Playful animated 2000s Nokia-style button-phone widget with vibration & flying notes
pub fn draw_pixel_phone_animation(
    ui: &mut egui::Ui,
    pal: Palette,
    time_sec: f64,
    ringing: bool,
    lcd_status: &str,
) {
    let size = Vec2::new(150.0, 210.0);
    let (outer, _) = ui.allocate_exact_size(size, egui::Sense::hover());
    draw_bevel(ui.painter(), outer, pal, true, Some(Color32::from_rgb(18, 22, 34)));

    let shake_x = if ringing {
        ((time_sec * 42.0).sin() * 3.0) as f32
    } else {
        0.0
    };
    let shake_y = if ringing {
        ((time_sec * 31.0).cos() * 1.5) as f32
    } else {
        0.0
    };
    let offset = Vec2::new(shake_x, shake_y);

    let p = ui.painter();
    let body = Rect::from_center_size(outer.center() + Vec2::new(0.0, 6.0) + offset, Vec2::new(82.0, 162.0));

    // Stubby Nokia antenna
    let ant = Rect::from_min_size(
        Pos2::new(body.right() - 18.0, body.top() - 18.0),
        Vec2::new(10.0, 20.0),
    );
    p.rect_filled(ant, 0.0, Color32::from_rgb(40, 44, 52));

    // Radio waves / flying notes when ringing or exporting
    if ringing {
        let wave_phase = ((time_sec * 4.0) as i32) % 3;
        for i in 0..=wave_phase {
            let r = 8.0 + i as f32 * 6.0;
            p.circle_stroke(
                Pos2::new(ant.center().x, ant.top() + 2.0),
                r,
                Stroke::new(1.5_f32, Color32::from_rgb(0, 255, 220)),
            );
        }
        let ny = (time_sec * 38.0).sin() as f32 * 10.0;
        p.text(
            Pos2::new(body.left() - 18.0, body.top() + 36.0 + ny),
            egui::Align2::CENTER_CENTER,
            "♪",
            egui::FontId::proportional(18.0),
            Color32::from_rgb(255, 220, 40),
        );
        p.text(
            Pos2::new(body.right() + 18.0, body.top() + 56.0 - ny),
            egui::Align2::CENTER_CENTER,
            "♫",
            egui::FontId::proportional(18.0),
            Color32::from_rgb(65, 255, 110),
        );
    }

    // Classic dark-blue plastic phone chassis + silver rim
    p.rect_filled(body, 6.0, Color32::from_rgb(44, 56, 86));
    p.rect_stroke(
        body,
        6.0,
        Stroke::new(2.0_f32, Color32::from_rgb(175, 185, 205)),
        egui::StrokeKind::Inside,
    );

    // Earpiece slot
    p.rect_filled(
        Rect::from_center_size(Pos2::new(body.center().x, body.top() + 10.0), Vec2::new(24.0, 4.0)),
        0.0,
        Color32::from_rgb(20, 24, 34),
    );

    // Monochrome green Nokia 3310 LCD screen
    let lcd = Rect::from_min_size(
        Pos2::new(body.left() + 9.0, body.top() + 20.0),
        Vec2::new(body.width() - 18.0, 52.0),
    );
    p.rect_filled(lcd, 2.0, Color32::from_rgb(139, 172, 15));
    p.rect_stroke(
        lcd,
        2.0,
        Stroke::new(2.0_f32, Color32::from_rgb(15, 56, 15)),
        egui::StrokeKind::Inside,
    );

    // Signal bars & battery inside LCD
    for b in 0..4 {
        let bh = 3.0 + b as f32 * 2.5;
        p.rect_filled(
            Rect::from_min_size(
                Pos2::new(lcd.left() + 4.0 + b as f32 * 4.0, lcd.top() + 12.0 - bh),
                Vec2::new(2.5, bh),
            ),
            0.0,
            Color32::from_rgb(15, 56, 15),
        );
    }
    p.text(
        Pos2::new(lcd.right() - 4.0, lcd.top() + 4.0),
        egui::Align2::RIGHT_TOP,
        "NOKLA",
        egui::FontId::monospace(8.5),
        Color32::from_rgb(15, 56, 15),
    );

    // Dancing equalizer or bell on phone LCD
    let icon = if ringing {
        if ((time_sec * 5.0) as i32) % 2 == 0 {
            "((🔔)) ЗВОНИТЬ!"
        } else {
            "♫ РІАЛТОН OK!"
        }
    } else {
        "♪ ГОТОВИЙ ♪"
    };
    p.text(
        Pos2::new(lcd.center().x, lcd.center().y + 2.0),
        egui::Align2::CENTER_CENTER,
        icon,
        egui::FontId::monospace(9.5),
        Color32::from_rgb(15, 56, 15),
    );
    p.text(
        Pos2::new(lcd.center().x, lcd.bottom() - 4.0),
        egui::Align2::CENTER_BOTTOM,
        lcd_status,
        egui::FontId::monospace(8.5),
        Color32::from_rgb(15, 56, 15),
    );

    // Classic 3x4 keypad buttons
    let keys = [
        ["1", "2", "3"],
        ["4", "5", "6"],
        ["7", "8", "9"],
        ["*", "0", "#"],
    ];
    for (r_i, row) in keys.iter().enumerate() {
        for (c_i, k) in row.iter().enumerate() {
            let kr = Rect::from_min_size(
                Pos2::new(body.left() + 11.0 + c_i as f32 * 21.0, lcd.bottom() + 14.0 + r_i as f32 * 18.0),
                Vec2::new(18.0, 13.0),
            );
            let lit = ringing && (((time_sec * 6.0) as usize + r_i + c_i) % 5 == 0);
            let k_fill = if lit {
                Color32::from_rgb(120, 235, 160)
            } else {
                Color32::from_rgb(190, 200, 215)
            };
            p.rect_filled(kr, 2.0, k_fill);
            p.text(
                kr.center(),
                egui::Align2::CENTER_CENTER,
                *k,
                egui::FontId::monospace(9.0),
                Color32::from_rgb(20, 24, 34),
            );
        }
    }
}
