use egui::{
    Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Margin, Pos2, Rect,
    Shadow, Shape, Stroke, Style, Visuals, epaint::Vertex, pos2,
};
use std::sync::Arc;

// Authentic Valve Steam desktop client (2023–2026) palette — flat matte dark slate
pub const CHROME_BG: Color32 = Color32::from_rgb(0x17, 0x1d, 0x25);
pub const CHROME_TOP: Color32 = Color32::from_rgb(0x17, 0x1d, 0x25);
pub const CHROME_BORDER: Color32 = Color32::from_rgb(0x0d, 0x11, 0x17);
pub const CHROME_BTN: Color32 = Color32::from_rgb(0x23, 0x2a, 0x35);
pub const CHROME_BTN_HOVER: Color32 = Color32::from_rgb(0x32, 0x3b, 0x48);

pub const BG_ABYSS: Color32 = Color32::from_rgb(0x18, 0x1d, 0x25);
pub const BG_DEEP: Color32 = Color32::from_rgb(0x1c, 0x22, 0x2b);
pub const BG_DARK: Color32 = Color32::from_rgb(0x1d, 0x23, 0x2c);
pub const BG_TOPBAR: Color32 = CHROME_BG;
pub const BG_PANEL: Color32 = Color32::from_rgb(0x20, 0x26, 0x30);
pub const BG_CARD: Color32 = Color32::from_rgb(0x22, 0x29, 0x33);
pub const BG_CARD_HOVER: Color32 = Color32::from_rgb(0x2c, 0x35, 0x42);
pub const BG_RAIL_CARD: Color32 = Color32::from_rgb(0x1e, 0x24, 0x2d);
pub const BG_INPUT: Color32 = Color32::from_rgb(0x13, 0x18, 0x1f);
pub const BG_ELEVATED: Color32 = Color32::from_rgb(0x32, 0x3a, 0x46);
pub const BG_PLAYBAR: Color32 = Color32::from_rgba_premultiplied(0x1c, 0x23, 0x2c, 238);
pub const BG_ROW_SELECTED: Color32 = Color32::from_rgb(0x31, 0x40, 0x52);
pub const BG_ROW_HOVER: Color32 = Color32::from_rgb(0x28, 0x31, 0x3e);
pub const BG_STORE_PANEL: Color32 = Color32::from_rgb(0x16, 0x20, 0x2d);
pub const BG_STORE_SPOT: Color32 = Color32::from_rgb(0x0c, 0x14, 0x1d);

pub const BORDER_SUBTLE: Color32 = Color32::from_rgb(0x2c, 0x35, 0x42);
pub const BORDER_SPECULAR: Color32 = Color32::from_rgba_premultiplied(255, 255, 255, 10);
pub const BORDER_ACCENT: Color32 = Color32::from_rgb(0x1a, 0x9f, 0xff);

pub const TEXT_PRIMARY: Color32 = Color32::from_rgb(0xdc, 0xde, 0xdf);
pub const TEXT_BRIGHT: Color32 = Color32::from_rgb(0xff, 0xff, 0xff);
pub const TEXT_SECONDARY: Color32 = Color32::from_rgb(0x8f, 0x98, 0xa0);
pub const TEXT_MUTED: Color32 = Color32::from_rgb(0x67, 0x70, 0x7b);
pub const TEXT_NAV_MICRO: Color32 = Color32::from_rgb(0x9a, 0xa2, 0xaa);
pub const TEXT_STORE_LINK: Color32 = Color32::from_rgb(0x66, 0xc0, 0xf4);

pub const ACCENT_BLUE: Color32 = Color32::from_rgb(0x1a, 0x9f, 0xff);
pub const ACCENT_BLUE_SOFT: Color32 = Color32::from_rgb(0x66, 0xc0, 0xf4);
pub const ACCENT_CYAN: Color32 = Color32::from_rgb(0x1a, 0x9f, 0xff);
pub const BLUE_BTN_TOP: Color32 = Color32::from_rgb(0x1a, 0x9f, 0xff);
pub const BLUE_BTN_BOT: Color32 = Color32::from_rgb(0x15, 0x74, 0xd4);

pub const PLAY_GREEN: Color32 = Color32::from_rgb(0x59, 0xa4, 0x1d);
pub const PLAY_GREEN_TOP: Color32 = Color32::from_rgb(0x6d, 0xb6, 0x26);
pub const PLAY_GREEN_BOT: Color32 = Color32::from_rgb(0x49, 0x87, 0x14);
pub const PLAY_GREEN_HOVER_TOP: Color32 = Color32::from_rgb(0x82, 0xc9, 0x36);
pub const PLAY_GREEN_HOVER_BOT: Color32 = Color32::from_rgb(0x5a, 0x9e, 0x1b);

pub const ONLINE_CYAN: Color32 = Color32::from_rgb(0x57, 0xcb, 0xde);
pub const INGAME_GREEN: Color32 = Color32::from_rgb(0x90, 0xca, 0x3c);
pub const DISCOUNT_GREEN: Color32 = Color32::from_rgb(0xbe, 0xee, 0x11);
pub const DISCOUNT_BG: Color32 = Color32::from_rgb(0x4c, 0x6b, 0x22);
pub const WARN_AMBER: Color32 = Color32::from_rgb(0xf0, 0xb2, 0x43);
pub const DANGER_RED: Color32 = Color32::from_rgb(0xe0, 0x5c, 0x56);

pub fn font_regular(size: f32) -> FontId {
    FontId::proportional(size)
}

pub fn font_medium(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("medium".into()))
}

pub fn font_bold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("bold".into()))
}

pub fn font_display(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("display".into()))
}

pub fn font_mono(size: f32) -> FontId {
    FontId::monospace(size)
}

pub fn apply_theme(ctx: &egui::Context) {
    load_system_fonts(ctx);
    apply_theme_preset(ctx, crate::models::ThemePreset::SteamClassic, None);
}

pub fn preset_accent(preset: crate::models::ThemePreset) -> Color32 {
    match preset {
        crate::models::ThemePreset::SteamClassic => ACCENT_BLUE,
        crate::models::ThemePreset::OxideEmber => Color32::from_rgb(0xf2, 0x5c, 0x2a),
        crate::models::ThemePreset::MidnightViolet => Color32::from_rgb(0x9b, 0x6b, 0xff),
        crate::models::ThemePreset::EmeraldDeck => Color32::from_rgb(0x28, 0xc7, 0x6f),
        crate::models::ThemePreset::HighContrast => Color32::from_rgb(0x38, 0xd9, 0xff),
    }
}

pub fn apply_theme_preset(
    ctx: &egui::Context,
    preset: crate::models::ThemePreset,
    accent_override: Option<Color32>,
) {
    let accent = accent_override.unwrap_or_else(|| preset_accent(preset));
    let (panel_fill, window_fill, border, text_color) = match preset {
        crate::models::ThemePreset::SteamClassic => {
            (BG_DEEP, BG_PANEL, BORDER_SUBTLE, TEXT_PRIMARY)
        }
        crate::models::ThemePreset::OxideEmber => (
            Color32::from_rgb(0x16, 0x13, 0x14),
            Color32::from_rgb(0x1e, 0x19, 0x1b),
            Color32::from_rgb(0x38, 0x2a, 0x2c),
            TEXT_PRIMARY,
        ),
        crate::models::ThemePreset::MidnightViolet => (
            Color32::from_rgb(0x12, 0x11, 0x1d),
            Color32::from_rgb(0x18, 0x16, 0x28),
            Color32::from_rgb(0x30, 0x2a, 0x4b),
            TEXT_PRIMARY,
        ),
        crate::models::ThemePreset::EmeraldDeck => (
            Color32::from_rgb(0x0f, 0x18, 0x16),
            Color32::from_rgb(0x14, 0x20, 0x1d),
            Color32::from_rgb(0x24, 0x39, 0x33),
            TEXT_PRIMARY,
        ),
        crate::models::ThemePreset::HighContrast => (
            Color32::from_rgb(0x08, 0x0a, 0x0e),
            Color32::from_rgb(0x0e, 0x12, 0x18),
            Color32::from_rgb(0x4f, 0x62, 0x7c),
            Color32::WHITE,
        ),
    };

    let mut style = Style::default();
    let mut visuals = Visuals::dark();

    visuals.dark_mode = true;
    visuals.panel_fill = panel_fill;
    visuals.window_fill = window_fill;
    visuals.extreme_bg_color = BG_INPUT;
    visuals.faint_bg_color = BG_CARD;
    visuals.override_text_color = Some(text_color);
    visuals.hyperlink_color = accent;

    visuals.window_corner_radius = CornerRadius::same(2);
    visuals.window_stroke = Stroke::new(1.0, Color32::from_rgb(0x32, 0x3a, 0x46));
    visuals.menu_corner_radius = CornerRadius::same(2);
    visuals.popup_shadow = Shadow {
        offset: [0, 6],
        blur: 18,
        spread: 0,
        color: Color32::from_black_alpha(190),
    };

    visuals.selection.bg_fill =
        Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 85);
    visuals.selection.stroke = Stroke::new(1.0, accent);

    visuals.widgets.noninteractive.bg_fill = window_fill;
    visuals.widgets.noninteractive.weak_bg_fill = window_fill;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, border);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, TEXT_SECONDARY);
    visuals.widgets.noninteractive.corner_radius = CornerRadius::same(2);

    visuals.widgets.inactive.bg_fill = BG_ELEVATED;
    visuals.widgets.inactive.weak_bg_fill = Color32::from_rgb(0x2a, 0x32, 0x3e);
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, Color32::from_rgb(0x23, 0x2a, 0x34));
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, text_color);
    visuals.widgets.inactive.corner_radius = CornerRadius::same(2);

    visuals.widgets.hovered.bg_fill = Color32::from_rgb(0x41, 0x4b, 0x59);
    visuals.widgets.hovered.weak_bg_fill = Color32::from_rgb(0x41, 0x4b, 0x59);
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, Color32::from_rgb(0x52, 0x5e, 0x70));
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, Color32::WHITE);
    visuals.widgets.hovered.corner_radius = CornerRadius::same(2);

    visuals.widgets.active.bg_fill = Color32::from_rgb(0x4b, 0x56, 0x67);
    visuals.widgets.active.weak_bg_fill = Color32::from_rgb(0x4b, 0x56, 0x67);
    visuals.widgets.active.bg_stroke = Stroke::new(1.0, accent);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0, Color32::WHITE);
    visuals.widgets.active.corner_radius = CornerRadius::same(2);

    visuals.widgets.open.bg_fill = Color32::from_rgb(0x3a, 0x43, 0x51);
    visuals.widgets.open.weak_bg_fill = Color32::from_rgb(0x3a, 0x43, 0x51);
    visuals.widgets.open.bg_stroke = Stroke::new(1.0, Color32::from_rgb(0x4e, 0x5a, 0x6b));
    visuals.widgets.open.fg_stroke = Stroke::new(1.0, Color32::WHITE);
    visuals.widgets.open.corner_radius = CornerRadius::same(2);

    style.visuals = visuals;
    style.spacing.item_spacing = egui::vec2(7.0, 5.0);
    style.spacing.button_padding = egui::vec2(10.0, 5.0);
    style.spacing.window_margin = Margin::same(14);
    style.spacing.scroll = egui::style::ScrollStyle::floating();
    style.spacing.combo_height = 250.0;

    ctx.set_theme(egui::Theme::Dark);
    ctx.set_style_of(egui::Theme::Dark, style);
}

pub fn protondb_color(tier: &str) -> Color32 {
    match tier.to_lowercase().as_str() {
        "native" => Color32::from_rgb(0x66, 0xc0, 0xf4),
        "platinum" => Color32::from_rgb(0xb4, 0xc7, 0xdc),
        "gold" => Color32::from_rgb(0xcf, 0xb5, 0x3b),
        "silver" => Color32::from_rgb(0xa6, 0xa6, 0xa6),
        "bronze" => Color32::from_rgb(0xcd, 0x7f, 0x32),
        "borked" => DANGER_RED,
        _ => TEXT_MUTED,
    }
}

fn try_load_font(fonts: &mut FontDefinitions, name: &str, candidates: &[&str]) -> bool {
    for path in candidates {
        if let Ok(bytes) = std::fs::read(path) {
            fonts
                .font_data
                .insert(name.to_owned(), Arc::new(FontData::from_owned(bytes)));
            return true;
        }
    }
    false
}

fn load_system_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();

    let has_reg = try_load_font(
        &mut fonts,
        "ui_regular",
        &[
            "/usr/share/fonts/noto/NotoSans-Regular.ttf",
            "/usr/share/fonts/Adwaita/AdwaitaSans-Regular.ttf",
            "/usr/share/fonts/liberation/LiberationSans-Regular.ttf",
            "/usr/share/fonts/TTF/DejaVuSans.ttf",
        ],
    );
    let has_med = try_load_font(
        &mut fonts,
        "ui_medium",
        &[
            "/usr/share/fonts/noto/NotoSans-Medium.ttf",
            "/usr/share/fonts/noto/NotoSans-Bold.ttf",
            "/usr/share/fonts/liberation/LiberationSans-Bold.ttf",
        ],
    );
    let has_bold = try_load_font(
        &mut fonts,
        "ui_bold",
        &[
            "/usr/share/fonts/noto/NotoSans-Bold.ttf",
            "/usr/share/fonts/liberation/LiberationSans-Bold.ttf",
            "/usr/share/fonts/TTF/DejaVuSans-Bold.ttf",
        ],
    );
    let has_black = try_load_font(
        &mut fonts,
        "ui_black",
        &[
            "/usr/share/fonts/noto/NotoSans-Black.ttf",
            "/usr/share/fonts/noto/NotoSans-Bold.ttf",
            "/usr/share/fonts/liberation/LiberationSans-Bold.ttf",
        ],
    );
    let has_mono = try_load_font(
        &mut fonts,
        "ui_mono",
        &[
            "/usr/share/fonts/Adwaita/AdwaitaMono-Regular.ttf",
            "/usr/share/fonts/liberation/LiberationMono-Regular.ttf",
            "/usr/share/fonts/TTF/DejaVuSansMono.ttf",
        ],
    );

    if has_reg {
        fonts
            .families
            .entry(FontFamily::Proportional)
            .or_default()
            .insert(0, "ui_regular".to_owned());
    }
    if has_mono {
        fonts
            .families
            .entry(FontFamily::Monospace)
            .or_default()
            .insert(0, "ui_mono".to_owned());
    }

    let fallback_prop = fonts
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();

    let mut med_stack = Vec::new();
    if has_med {
        med_stack.push("ui_medium".to_owned());
    }
    med_stack.extend(fallback_prop.clone());
    fonts
        .families
        .insert(FontFamily::Name("medium".into()), med_stack);

    let mut bold_stack = Vec::new();
    if has_bold {
        bold_stack.push("ui_bold".to_owned());
    }
    bold_stack.extend(fallback_prop.clone());
    fonts
        .families
        .insert(FontFamily::Name("bold".into()), bold_stack);

    let mut black_stack = Vec::new();
    if has_black {
        black_stack.push("ui_black".to_owned());
    }
    black_stack.extend(fallback_prop);
    fonts
        .families
        .insert(FontFamily::Name("display".into()), black_stack);

    ctx.set_fonts(fonts);
}

/// Smooth vertical linear gradient across `rect`.
pub fn paint_v_gradient(painter: &egui::Painter, rect: Rect, top: Color32, bottom: Color32) {
    let mut mesh = egui::Mesh::default();
    let uv = Pos2::ZERO;
    mesh.vertices.push(Vertex {
        pos: rect.left_top(),
        uv,
        color: top,
    });
    mesh.vertices.push(Vertex {
        pos: rect.right_top(),
        uv,
        color: top,
    });
    mesh.vertices.push(Vertex {
        pos: rect.right_bottom(),
        uv,
        color: bottom,
    });
    mesh.vertices.push(Vertex {
        pos: rect.left_bottom(),
        uv,
        color: bottom,
    });
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    painter.add(Shape::mesh(mesh));
}

/// Smooth horizontal linear gradient across `rect`.
pub fn paint_h_gradient(painter: &egui::Painter, rect: Rect, left: Color32, right: Color32) {
    let mut mesh = egui::Mesh::default();
    let uv = Pos2::ZERO;
    mesh.vertices.push(Vertex {
        pos: rect.left_top(),
        uv,
        color: left,
    });
    mesh.vertices.push(Vertex {
        pos: rect.right_top(),
        uv,
        color: right,
    });
    mesh.vertices.push(Vertex {
        pos: rect.right_bottom(),
        uv,
        color: right,
    });
    mesh.vertices.push(Vertex {
        pos: rect.left_bottom(),
        uv,
        color: left,
    });
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    painter.add(Shape::mesh(mesh));
}

/// Ambient radial glow (triangle fan mesh) for atmospheric depth behind heroes & canvases.
pub fn paint_radial_glow(
    painter: &egui::Painter,
    center: Pos2,
    radius: f32,
    inner: Color32,
    outer: Color32,
) {
    let segs = 36usize;
    let mut mesh = egui::Mesh::default();
    mesh.vertices.push(Vertex {
        pos: center,
        uv: Pos2::ZERO,
        color: inner,
    });
    for i in 0..=segs {
        let a = (i as f32 / segs as f32) * std::f32::consts::TAU;
        mesh.vertices.push(Vertex {
            pos: pos2(center.x + a.cos() * radius, center.y + a.sin() * radius),
            uv: Pos2::ZERO,
            color: outer,
        });
    }
    for i in 1..=segs as u32 {
        mesh.add_triangle(0, i, i + 1);
    }
    painter.add(Shape::mesh(mesh));
}

/// Authentic Steam flat matte slate canvas backdrop used across Library and utility views.
pub fn paint_ambient_backdrop(painter: &egui::Painter, rect: Rect) {
    paint_v_gradient(
        painter,
        rect,
        Color32::from_rgb(0x20, 0x26, 0x30),
        Color32::from_rgb(0x17, 0x1c, 0x24),
    );
}

/// Classic Valve Steam Store navy backdrop (`#1b2838` -> `#171a21`).
pub fn paint_store_backdrop(painter: &egui::Painter, rect: Rect) {
    paint_v_gradient(
        painter,
        rect,
        Color32::from_rgb(0x1b, 0x28, 0x38),
        Color32::from_rgb(0x17, 0x1a, 0x21),
    );
}

/// Soft Gaussian-like drop shadow rendered behind rounded cards and elevated controls.
pub fn paint_soft_shadow(
    painter: &egui::Painter,
    rect: Rect,
    rounding: CornerRadius,
    blur: u8,
    alpha: u8,
    offset_y: i8,
) {
    let shadow = Shadow {
        offset: [0, offset_y],
        blur,
        spread: 0,
        color: Color32::from_black_alpha(alpha),
    };
    painter.add(shadow.as_shape(rect, rounding));
}

/// Colored ambient glow shadow (e.g., behind PLAY button or hovered card).
pub fn paint_colored_glow(
    painter: &egui::Painter,
    rect: Rect,
    rounding: CornerRadius,
    color: Color32,
    blur: u8,
    alpha: u8,
    offset_y: i8,
) {
    let shadow = Shadow {
        offset: [0, offset_y],
        blur,
        spread: 1,
        color: Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), alpha),
    };
    painter.add(shadow.as_shape(rect, rounding));
}

/// Crisp 1px top-edge specular sheen on elevated dark cards.
pub fn paint_specular_top(painter: &egui::Painter, rect: Rect, inset: f32, alpha: u8) {
    painter.line_segment(
        [
            pos2(rect.left() + inset, rect.top() + 0.5),
            pos2(rect.right() - inset, rect.top() + 0.5),
        ],
        Stroke::new(1.0, Color32::from_white_alpha(alpha)),
    );
}

/// Dramatic hero banner vignette: deep bottom blend + left-edge darkening for logo contrast.
pub fn paint_hero_vignette(painter: &egui::Painter, rect: Rect, target_bg: Color32) {
    let clear = Color32::from_rgba_unmultiplied(target_bg.r(), target_bg.g(), target_bg.b(), 0);
    let mid = Color32::from_rgba_unmultiplied(target_bg.r(), target_bg.g(), target_bg.b(), 145);
    let bot = Color32::from_rgba_unmultiplied(target_bg.r(), target_bg.g(), target_bg.b(), 250);

    let r_top = Rect::from_min_max(
        pos2(rect.left(), rect.top() + rect.height() * 0.36),
        pos2(rect.right(), rect.top() + rect.height() * 0.78),
    );
    let r_bot = Rect::from_min_max(
        pos2(rect.left(), rect.top() + rect.height() * 0.78),
        rect.max,
    );
    paint_v_gradient(painter, r_top, clear, mid);
    paint_v_gradient(painter, r_bot, mid, bot);

    // Subtle left edge scrim so floating game logos remain razor-legible even on light art
    let r_left = Rect::from_min_max(
        rect.min,
        pos2(rect.left() + rect.width() * 0.42, rect.bottom()),
    );
    paint_h_gradient(
        painter,
        r_left,
        Color32::from_rgba_unmultiplied(0x09, 0x0e, 0x15, 165),
        Color32::TRANSPARENT,
    );
}

/// Authentic flat Steam matte card frame (`2px` corner radius, subtle edge).
pub fn card_frame() -> egui::Frame {
    egui::Frame::new()
        .fill(BG_CARD)
        .stroke(Stroke::new(
            1.0,
            Color32::from_rgba_unmultiplied(0x0a, 0x0e, 0x14, 140),
        ))
        .corner_radius(CornerRadius::same(2))
        .inner_margin(Margin::same(14))
}

/// Authentic Valve Steam PLAY / DOWNLOAD / INSTALL button (`2px` flat matte gradient).
pub fn steam_play_button(
    ui: &mut egui::Ui,
    label: &str,
    is_blue: bool,
    size: egui::Vec2,
) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(size, egui::Sense::click());
    let hover_t = ui.ctx().animate_bool_responsive(resp.id, resp.hovered());
    let cr = CornerRadius::same(2);

    let (top, bot) = if is_blue {
        (
            lerp_color(BLUE_BTN_TOP, Color32::from_rgb(0x3a, 0xb8, 0xff), hover_t),
            lerp_color(BLUE_BTN_BOT, Color32::from_rgb(0x1f, 0x86, 0xe8), hover_t),
        )
    } else {
        (
            lerp_color(PLAY_GREEN_TOP, PLAY_GREEN_HOVER_TOP, hover_t),
            lerp_color(PLAY_GREEN_BOT, PLAY_GREEN_HOVER_BOT, hover_t),
        )
    };

    ui.painter().rect_filled(rect, cr, bot);
    paint_v_gradient(ui.painter(), rect, top, bot);
    ui.painter().rect_stroke(
        rect,
        cr,
        Stroke::new(1.0, Color32::from_black_alpha(65)),
        egui::StrokeKind::Inside,
    );
    paint_specular_top(ui.painter(), rect, 1.0, (28.0 + hover_t * 25.0) as u8);

    let center = rect.center();
    let font = font_bold(if is_blue { 13.0 } else { 15.0 });
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_string(), font, Color32::WHITE);
    let icon_w = if is_blue { 13.0 } else { 12.0 };
    let gap = 7.0;
    let total_w = icon_w + gap + galley.size().x;
    let start_x = center.x - total_w * 0.5;
    if is_blue {
        crate::ui::icons::draw_download_arrow(
            ui.painter(),
            pos2(start_x + icon_w * 0.5, center.y),
            6.0,
            Color32::WHITE,
        );
    } else {
        crate::ui::icons::draw_play_triangle(
            ui.painter(),
            pos2(start_x + icon_w * 0.5, center.y),
            6.0,
            Color32::WHITE,
        );
    }
    ui.painter().galley(
        pos2(start_x + icon_w + gap, center.y - galley.size().y * 0.5),
        galley,
        Color32::WHITE,
    );
    resp
}

pub fn primary_button(
    ui: &mut egui::Ui,
    label: &str,
    fill: Color32,
    min_size: egui::Vec2,
) -> egui::Response {
    let btn = egui::Button::new(
        egui::RichText::new(label)
            .font(font_medium(12.0))
            .color(Color32::WHITE),
    )
    .fill(fill)
    .stroke(Stroke::NONE)
    .corner_radius(CornerRadius::same(2))
    .min_size(min_size);
    ui.add(btn)
}

pub fn secondary_button(ui: &mut egui::Ui, label: &str) -> egui::Response {
    let btn = egui::Button::new(
        egui::RichText::new(label)
            .font(font_medium(11.5))
            .color(TEXT_PRIMARY),
    )
    .fill(BG_ELEVATED)
    .stroke(Stroke::NONE)
    .corner_radius(CornerRadius::same(2));
    ui.add(btn)
}

/// Steam-style flat sub-tab button with bottom accent underline when active.
pub fn steam_tab_button(
    ui: &mut egui::Ui,
    label: &str,
    active: bool,
    accent: Color32,
) -> egui::Response {
    let resp = ui.add(
        egui::Button::new(
            egui::RichText::new(label)
                .font(if active {
                    font_bold(12.0)
                } else {
                    font_medium(12.0)
                })
                .color(if active {
                    Color32::WHITE
                } else {
                    TEXT_SECONDARY
                }),
        )
        .fill(if active {
            Color32::from_rgb(0x2f, 0x38, 0x45)
        } else {
            Color32::from_rgb(0x20, 0x26, 0x30)
        })
        .stroke(Stroke::NONE)
        .corner_radius(CornerRadius::same(2)),
    );
    if active {
        let ul = Rect::from_min_max(
            pos2(resp.rect.left(), resp.rect.bottom() - 2.0),
            resp.rect.max,
        );
        ui.painter().rect_filled(ul, 0.0, accent);
    }
    resp
}

/// Steam-style flat `2px` toggle button (`Enabled` / `Enable`) with no loud border.
pub fn steam_toggle_button(
    ui: &mut egui::Ui,
    label: &str,
    enabled: bool,
    min_size: egui::Vec2,
) -> egui::Response {
    let fill = if enabled {
        Color32::from_rgb(0x4c, 0x86, 0x18)
    } else {
        BG_ELEVATED
    };
    let text_col = if enabled {
        Color32::WHITE
    } else {
        TEXT_PRIMARY
    };
    ui.add(
        egui::Button::new(
            egui::RichText::new(label)
                .font(font_medium(11.5))
                .color(text_col),
        )
        .fill(fill)
        .stroke(Stroke::NONE)
        .min_size(min_size)
        .corner_radius(CornerRadius::same(2)),
    )
}

pub fn status_badge(ui: &mut egui::Ui, text: &str, color: Color32) {
    let bg = Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 28);
    egui::Frame::new()
        .fill(bg)
        .stroke(Stroke::NONE)
        .corner_radius(CornerRadius::same(2))
        .inner_margin(Margin::symmetric(6, 2))
        .show(ui, |ui| {
            ui.label(egui::RichText::new(text).font(font_bold(10.0)).color(color));
        });
}

/// Classic Valve Steam Store tag chip (`#2b3440` fill, `#a8b4c0` text, `2px` radius).
pub fn store_tag_chip(ui: &mut egui::Ui, text: &str) {
    egui::Frame::new()
        .fill(Color32::from_rgb(0x2b, 0x34, 0x40))
        .stroke(Stroke::NONE)
        .corner_radius(CornerRadius::same(2))
        .inner_margin(Margin::symmetric(7, 2))
        .show(ui, |ui| {
            ui.label(
                egui::RichText::new(text)
                    .font(font_regular(10.5))
                    .color(Color32::from_rgb(0xb8, 0xc4, 0xd0)),
            );
        });
}

pub fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let inv = 1.0 - t;
    Color32::from_rgba_unmultiplied(
        (a.r() as f32 * inv + b.r() as f32 * t) as u8,
        (a.g() as f32 * inv + b.g() as f32 * t) as u8,
        (a.b() as f32 * inv + b.b() as f32 * t) as u8,
        (a.a() as f32 * inv + b.a() as f32 * t) as u8,
    )
}

pub fn persona_color(status: crate::models::PersonaStatus, in_game: bool) -> Color32 {
    if in_game {
        INGAME_GREEN
    } else {
        match status {
            crate::models::PersonaStatus::Offline | crate::models::PersonaStatus::Invisible => {
                Color32::from_rgb(0x7c, 0x86, 0x94)
            }
            crate::models::PersonaStatus::Away | crate::models::PersonaStatus::Snooze => WARN_AMBER,
            crate::models::PersonaStatus::Busy => DANGER_RED,
            crate::models::PersonaStatus::Online
            | crate::models::PersonaStatus::LookingToTrade
            | crate::models::PersonaStatus::LookingToPlay => ONLINE_CYAN,
        }
    }
}
