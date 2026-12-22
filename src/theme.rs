use egui::{
    Color32, CornerRadius, FontData, FontDefinitions, FontFamily, Margin, Rect, Stroke, Style,
    Visuals, epaint::Vertex,
};
use std::sync::Arc;

// Exact official Steam Desktop Client (2023–2026) color palette
pub const CHROME_BG: Color32 = Color32::from_rgb(0x17, 0x1a, 0x21); // top/bottom bars
pub const CHROME_BORDER: Color32 = Color32::from_rgb(0x23, 0x28, 0x31);
pub const CHROME_BTN: Color32 = Color32::from_rgb(0x24, 0x2a, 0x35);
pub const CHROME_BTN_HOVER: Color32 = Color32::from_rgb(0x31, 0x39, 0x47);

pub const BG_DEEP: Color32 = Color32::from_rgb(0x1b, 0x28, 0x38); // classic Steam blue-slate canvas
pub const BG_DARK: Color32 = Color32::from_rgb(0x17, 0x1d, 0x25); // library sidebar & right rail
pub const BG_TOPBAR: Color32 = CHROME_BG;
pub const BG_PANEL: Color32 = Color32::from_rgb(0x1c, 0x24, 0x2f);
pub const BG_CARD: Color32 = Color32::from_rgb(0x22, 0x2a, 0x35); // activity feed card
pub const BG_CARD_HOVER: Color32 = Color32::from_rgb(0x2b, 0x35, 0x44);
pub const BG_INPUT: Color32 = Color32::from_rgb(0x10, 0x16, 0x1d); // recessed search field
pub const BG_ELEVATED: Color32 = Color32::from_rgb(0x2b, 0x34, 0x41);
pub const BG_PLAYBAR: Color32 = Color32::from_rgba_premultiplied(0x18, 0x20, 0x2a, 224);
pub const BG_ROW_SELECTED: Color32 = Color32::from_rgb(0x34, 0x44, 0x57);
pub const BG_ROW_HOVER: Color32 = Color32::from_rgb(0x27, 0x32, 0x41);
pub const BG_STORE_PANEL: Color32 = Color32::from_rgb(0x16, 0x20, 0x2d);
pub const BG_STORE_SPOT: Color32 = Color32::from_rgb(0x0d, 0x15, 0x1e);

pub const BORDER_SUBTLE: Color32 = Color32::from_rgb(0x2e, 0x38, 0x46);
pub const BORDER_ACCENT: Color32 = Color32::from_rgb(0x3c, 0x6f, 0x99);

pub const TEXT_PRIMARY: Color32 = Color32::from_rgb(0xdc, 0xde, 0xdf);
pub const TEXT_BRIGHT: Color32 = Color32::from_rgb(0xff, 0xff, 0xff);
pub const TEXT_SECONDARY: Color32 = Color32::from_rgb(0x9a, 0xa5, 0xb1);
pub const TEXT_MUTED: Color32 = Color32::from_rgb(0x6d, 0x78, 0x85);
pub const TEXT_NAV_MICRO: Color32 = Color32::from_rgb(0xb8, 0xbc, 0xbf);
pub const TEXT_STORE_LINK: Color32 = Color32::from_rgb(0x66, 0xc0, 0xf4);

pub const ACCENT_BLUE: Color32 = Color32::from_rgb(0x1a, 0x9f, 0xff);
pub const ACCENT_BLUE_SOFT: Color32 = Color32::from_rgb(0x66, 0xc0, 0xf4);
pub const BLUE_BTN_TOP: Color32 = Color32::from_rgb(0x00, 0xb4, 0xff);
pub const BLUE_BTN_BOT: Color32 = Color32::from_rgb(0x1b, 0x74, 0xe4);

// Signature Steam PLAY green gradient (#75b022 -> #588a1b / hover brighter)
pub const PLAY_GREEN: Color32 = Color32::from_rgb(0x5c, 0x7e, 0x10);
pub const PLAY_GREEN_TOP: Color32 = Color32::from_rgb(0x6f, 0xb4, 0x1f);
pub const PLAY_GREEN_BOT: Color32 = Color32::from_rgb(0x4b, 0x86, 0x14);
pub const PLAY_GREEN_HOVER_TOP: Color32 = Color32::from_rgb(0x88, 0xd1, 0x2a);
pub const PLAY_GREEN_HOVER_BOT: Color32 = Color32::from_rgb(0x5d, 0xa3, 0x1b);

pub const ONLINE_CYAN: Color32 = Color32::from_rgb(0x57, 0xcb, 0xde);
pub const INGAME_GREEN: Color32 = Color32::from_rgb(0x90, 0xba, 0x3c);
pub const DISCOUNT_GREEN: Color32 = Color32::from_rgb(0xbe, 0xee, 0x11);
pub const DISCOUNT_BG: Color32 = Color32::from_rgb(0x4c, 0x6b, 0x22);
pub const WARN_AMBER: Color32 = Color32::from_rgb(0xe5, 0xa9, 0x3c);
pub const DANGER_RED: Color32 = Color32::from_rgb(0xd9, 0x53, 0x4f);

pub fn apply_theme(ctx: &egui::Context) {
    load_system_fonts(ctx);

    let mut style = Style::default();
    let mut visuals = Visuals::dark();

    visuals.dark_mode = true;
    visuals.panel_fill = BG_DEEP;
    visuals.window_fill = BG_PANEL;
    visuals.extreme_bg_color = BG_INPUT;
    visuals.faint_bg_color = BG_CARD;
    visuals.override_text_color = Some(TEXT_PRIMARY);
    visuals.hyperlink_color = ACCENT_BLUE_SOFT;

    visuals.window_corner_radius = CornerRadius::same(4);
    visuals.window_stroke = Stroke::new(1.0, BORDER_SUBTLE);
    visuals.menu_corner_radius = CornerRadius::same(3);
    visuals.popup_shadow = egui::Shadow {
        offset: [0, 4],
        blur: 14,
        spread: 0,
        color: Color32::from_black_alpha(150),
    };

    visuals.selection.bg_fill = Color32::from_rgba_unmultiplied(0x1a, 0x9f, 0xff, 80);
    visuals.selection.stroke = Stroke::new(1.0, ACCENT_BLUE);

    visuals.widgets.noninteractive.bg_fill = BG_PANEL;
    visuals.widgets.noninteractive.weak_bg_fill = BG_PANEL;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, BORDER_SUBTLE);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, TEXT_SECONDARY);
    visuals.widgets.noninteractive.corner_radius = CornerRadius::same(2);

    visuals.widgets.inactive.bg_fill = BG_ELEVATED;
    visuals.widgets.inactive.weak_bg_fill = Color32::from_rgb(0x28, 0x31, 0x3c);
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, Color32::from_rgb(0x3a, 0x45, 0x54));
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, TEXT_PRIMARY);
    visuals.widgets.inactive.corner_radius = CornerRadius::same(2);

    visuals.widgets.hovered.bg_fill = Color32::from_rgb(0x38, 0x45, 0x56);
    visuals.widgets.hovered.weak_bg_fill = Color32::from_rgb(0x38, 0x45, 0x56);
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, Color32::from_rgb(0x52, 0x65, 0x7c));
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, Color32::WHITE);
    visuals.widgets.hovered.corner_radius = CornerRadius::same(2);

    visuals.widgets.active.bg_fill = ACCENT_BLUE;
    visuals.widgets.active.weak_bg_fill = ACCENT_BLUE;
    visuals.widgets.active.bg_stroke = Stroke::new(1.0, ACCENT_BLUE_SOFT);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0, Color32::WHITE);
    visuals.widgets.active.corner_radius = CornerRadius::same(2);

    visuals.widgets.open.bg_fill = Color32::from_rgb(0x34, 0x3f, 0x4e);
    visuals.widgets.open.weak_bg_fill = Color32::from_rgb(0x34, 0x3f, 0x4e);
    visuals.widgets.open.bg_stroke = Stroke::new(1.0, Color32::from_rgb(0x4c, 0x5c, 0x72));
    visuals.widgets.open.fg_stroke = Stroke::new(1.0, Color32::WHITE);
    visuals.widgets.open.corner_radius = CornerRadius::same(2);

    style.visuals = visuals;
    style.spacing.item_spacing = egui::vec2(6.0, 5.0);
    style.spacing.button_padding = egui::vec2(10.0, 4.0);
    style.spacing.window_margin = Margin::same(12);
    style.spacing.scroll = egui::style::ScrollStyle::floating();
    style.spacing.combo_height = 240.0;

    ctx.set_theme(egui::Theme::Dark);
    ctx.set_style_of(egui::Theme::Dark, style);
}

fn load_system_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();

    let candidates = [
        "/usr/share/fonts/Adwaita/AdwaitaSans-Regular.ttf",
        "/usr/share/fonts/liberation/LiberationSans-Regular.ttf",
        "/usr/share/fonts/TTF/DejaVuSans.ttf",
    ];
    for path in candidates {
        if let Ok(bytes) = std::fs::read(path) {
            fonts.font_data.insert(
                "system_sans".to_owned(),
                Arc::new(FontData::from_owned(bytes)),
            );
            fonts
                .families
                .entry(FontFamily::Proportional)
                .or_default()
                .insert(0, "system_sans".to_owned());
            break;
        }
    }

    let mono_candidates = [
        "/usr/share/fonts/Adwaita/AdwaitaMono-Regular.ttf",
        "/usr/share/fonts/liberation/LiberationMono-Regular.ttf",
        "/usr/share/fonts/TTF/DejaVuSansMono.ttf",
    ];
    for path in mono_candidates {
        if let Ok(bytes) = std::fs::read(path) {
            fonts.font_data.insert(
                "system_mono".to_owned(),
                Arc::new(FontData::from_owned(bytes)),
            );
            fonts
                .families
                .entry(FontFamily::Monospace)
                .or_default()
                .insert(0, "system_mono".to_owned());
            break;
        }
    }

    ctx.set_fonts(fonts);
}

/// Paints a smooth vertical linear gradient across `rect`.
pub fn paint_v_gradient(painter: &egui::Painter, rect: Rect, top: Color32, bottom: Color32) {
    let mut mesh = egui::Mesh::default();
    let uv = egui::Pos2::ZERO;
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
    painter.add(egui::Shape::mesh(mesh));
}

/// Paints a smooth horizontal linear gradient across `rect`.
pub fn paint_h_gradient(painter: &egui::Painter, rect: Rect, left: Color32, right: Color32) {
    let mut mesh = egui::Mesh::default();
    let uv = egui::Pos2::ZERO;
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
    painter.add(egui::Shape::mesh(mesh));
}

/// Paints the classic Steam bottom-fade gradient vignette over hero banners.
pub fn paint_hero_vignette(painter: &egui::Painter, rect: Rect, target_bg: Color32) {
    let top_clear = Color32::from_rgba_unmultiplied(target_bg.r(), target_bg.g(), target_bg.b(), 0);
    let mid = Color32::from_rgba_unmultiplied(target_bg.r(), target_bg.g(), target_bg.b(), 155);
    let bot = Color32::from_rgba_unmultiplied(target_bg.r(), target_bg.g(), target_bg.b(), 245);
    let r_top = Rect::from_min_max(
        egui::pos2(rect.left(), rect.top() + rect.height() * 0.42),
        egui::pos2(rect.right(), rect.top() + rect.height() * 0.78),
    );
    let r_bot = Rect::from_min_max(
        egui::pos2(rect.left(), rect.top() + rect.height() * 0.78),
        rect.max,
    );
    paint_v_gradient(painter, r_top, top_clear, mid);
    paint_v_gradient(painter, r_bot, mid, bot);
}

pub fn card_frame() -> egui::Frame {
    egui::Frame::new()
        .fill(BG_CARD)
        .stroke(Stroke::new(1.0, BORDER_SUBTLE))
        .corner_radius(CornerRadius::same(3))
        .inner_margin(Margin::same(14))
}

pub fn steam_play_button(
    ui: &mut egui::Ui,
    label: &str,
    is_blue: bool,
    size: egui::Vec2,
) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(size, egui::Sense::click());
    let (top, bot) = if is_blue {
        if resp.hovered() {
            (
                Color32::from_rgb(0x2d, 0xc9, 0xff),
                Color32::from_rgb(0x28, 0x89, 0xf2),
            )
        } else {
            (BLUE_BTN_TOP, BLUE_BTN_BOT)
        }
    } else if resp.hovered() {
        (PLAY_GREEN_HOVER_TOP, PLAY_GREEN_HOVER_BOT)
    } else {
        (PLAY_GREEN_TOP, PLAY_GREEN_BOT)
    };
    let cr = CornerRadius::same(3);
    paint_v_gradient(ui.painter(), rect, top, bot);
    ui.painter().rect_stroke(
        rect,
        cr,
        Stroke::new(
            1.0,
            Color32::from_white_alpha(if resp.hovered() { 70 } else { 32 }),
        ),
        egui::StrokeKind::Inside,
    );

    let center = rect.center();
    let font_size = if is_blue { 13.5 } else { 15.5 };
    let galley = ui.painter().layout_no_wrap(
        label.to_string(),
        egui::FontId::proportional(font_size),
        Color32::WHITE,
    );
    let icon_w = if is_blue { 14.0 } else { 13.0 };
    let gap = 8.0;
    let total_w = icon_w + gap + galley.size().x;
    let start_x = center.x - total_w * 0.5;
    if is_blue {
        crate::ui::icons::draw_download_arrow(
            ui.painter(),
            egui::pos2(start_x + icon_w * 0.5, center.y),
            6.5,
            Color32::WHITE,
        );
    } else {
        crate::ui::icons::draw_play_triangle(
            ui.painter(),
            egui::pos2(start_x + icon_w * 0.5, center.y),
            6.5,
            Color32::WHITE,
        );
    }
    ui.painter().galley(
        egui::pos2(start_x + icon_w + gap, center.y - galley.size().y * 0.5),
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
            .size(13.5)
            .strong()
            .color(Color32::WHITE),
    )
    .fill(fill)
    .stroke(Stroke::NONE)
    .corner_radius(CornerRadius::same(2))
    .min_size(min_size);
    ui.add(btn)
}

pub fn secondary_button(ui: &mut egui::Ui, label: &str) -> egui::Response {
    let btn = egui::Button::new(egui::RichText::new(label).size(12.0).color(TEXT_PRIMARY))
        .fill(Color32::from_rgb(0x2a, 0x33, 0x3f))
        .stroke(Stroke::new(1.0, Color32::from_rgb(0x3b, 0x46, 0x56)))
        .corner_radius(CornerRadius::same(2));
    ui.add(btn)
}

pub fn status_badge(ui: &mut egui::Ui, text: &str, color: Color32) {
    let bg = Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 34);
    let border = Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 100);
    egui::Frame::new()
        .fill(bg)
        .stroke(Stroke::new(1.0, border))
        .corner_radius(CornerRadius::same(2))
        .inner_margin(Margin::symmetric(6, 2))
        .show(ui, |ui| {
            ui.label(egui::RichText::new(text).size(10.5).strong().color(color));
        });
}

pub fn persona_color(status: crate::models::PersonaStatus, in_game: bool) -> Color32 {
    if in_game {
        INGAME_GREEN
    } else {
        match status {
            crate::models::PersonaStatus::Offline | crate::models::PersonaStatus::Invisible => {
                Color32::from_rgb(0x7c, 0x82, 0x8a)
            }
            crate::models::PersonaStatus::Away | crate::models::PersonaStatus::Snooze => WARN_AMBER,
            crate::models::PersonaStatus::Busy => DANGER_RED,
            crate::models::PersonaStatus::Online
            | crate::models::PersonaStatus::LookingToTrade
            | crate::models::PersonaStatus::LookingToPlay => ONLINE_CYAN,
        }
    }
}
