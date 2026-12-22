use egui::{Color32, Painter, Pos2, Rect, Shape, Stroke, pos2, vec2};

/// Iconic Steam-inspired crank-arm gear emblem rendered purely in vector primitives.
pub fn draw_steam_logo(painter: &Painter, center: Pos2, radius: f32, color: Color32) {
    painter.circle_filled(center, radius, color);
    let dark = Color32::from_rgb(0x17, 0x1a, 0x21);
    let arm_a = pos2(center.x + radius * 0.28, center.y - radius * 0.24);
    let arm_b = pos2(center.x - radius * 0.30, center.y + radius * 0.28);
    painter.line_segment([arm_a, arm_b], Stroke::new(radius * 0.28, dark));
    painter.circle_filled(arm_a, radius * 0.34, dark);
    painter.circle_filled(arm_a, radius * 0.16, color);
    painter.circle_filled(arm_b, radius * 0.24, dark);
    painter.circle_filled(arm_b, radius * 0.11, color);
}

pub fn draw_arrow_left(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    let s = Stroke::new(1.8, color);
    painter.line_segment(
        [
            pos2(center.x + size, center.y),
            pos2(center.x - size, center.y),
        ],
        s,
    );
    painter.line_segment(
        [
            pos2(center.x - size, center.y),
            pos2(center.x - size * 0.15, center.y - size * 0.72),
        ],
        s,
    );
    painter.line_segment(
        [
            pos2(center.x - size, center.y),
            pos2(center.x - size * 0.15, center.y + size * 0.72),
        ],
        s,
    );
}

pub fn draw_arrow_right(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    let s = Stroke::new(1.8, color);
    painter.line_segment(
        [
            pos2(center.x - size, center.y),
            pos2(center.x + size, center.y),
        ],
        s,
    );
    painter.line_segment(
        [
            pos2(center.x + size, center.y),
            pos2(center.x + size * 0.15, center.y - size * 0.72),
        ],
        s,
    );
    painter.line_segment(
        [
            pos2(center.x + size, center.y),
            pos2(center.x + size * 0.15, center.y + size * 0.72),
        ],
        s,
    );
}

pub fn draw_home_grid(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    let half = size * 0.42;
    let gap = size * 0.14;
    for dy in [-1.0_f32, 1.0] {
        for dx in [-1.0_f32, 1.0] {
            let c = pos2(
                center.x + dx * (half * 0.5 + gap),
                center.y + dy * (half * 0.5 + gap),
            );
            painter.rect_filled(Rect::from_center_size(c, vec2(half, half)), 1.0, color);
        }
    }
}

pub fn draw_search(painter: &Painter, center: Pos2, r: f32, color: Color32) {
    let c = pos2(center.x - r * 0.18, center.y - r * 0.18);
    painter.circle_stroke(c, r * 0.68, Stroke::new(1.5, color));
    painter.line_segment(
        [
            pos2(c.x + r * 0.48, c.y + r * 0.48),
            pos2(center.x + r * 0.95, center.y + r * 0.95),
        ],
        Stroke::new(1.6, color),
    );
}

pub fn draw_play_triangle(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    let pts = vec![
        pos2(center.x - size * 0.62, center.y - size * 0.85),
        pos2(center.x + size * 0.92, center.y),
        pos2(center.x - size * 0.62, center.y + size * 0.85),
    ];
    painter.add(Shape::convex_polygon(pts, color, Stroke::NONE));
}

pub fn draw_download_arrow(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    let s = Stroke::new(1.7, color);
    painter.line_segment(
        [
            pos2(center.x, center.y - size * 0.85),
            pos2(center.x, center.y + size * 0.4),
        ],
        s,
    );
    painter.line_segment(
        [
            pos2(center.x - size * 0.55, center.y - size * 0.08),
            pos2(center.x, center.y + size * 0.45),
        ],
        s,
    );
    painter.line_segment(
        [
            pos2(center.x + size * 0.55, center.y - size * 0.08),
            pos2(center.x, center.y + size * 0.45),
        ],
        s,
    );
    painter.line_segment(
        [
            pos2(center.x - size * 0.72, center.y + size * 0.8),
            pos2(center.x + size * 0.72, center.y + size * 0.8),
        ],
        s,
    );
}

pub fn draw_cloud_check(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    painter.circle_filled(
        pos2(center.x - size * 0.42, center.y + size * 0.15),
        size * 0.42,
        color,
    );
    painter.circle_filled(
        pos2(center.x + size * 0.40, center.y + size * 0.18),
        size * 0.36,
        color,
    );
    painter.circle_filled(
        pos2(center.x - size * 0.04, center.y - size * 0.15),
        size * 0.48,
        color,
    );
    painter.rect_filled(
        Rect::from_min_max(
            pos2(center.x - size * 0.45, center.y + size * 0.15),
            pos2(center.x + size * 0.42, center.y + size * 0.55),
        ),
        0.0,
        color,
    );
    let check = Stroke::new(1.5, Color32::from_rgb(0x18, 0x20, 0x2a));
    painter.line_segment(
        [
            pos2(center.x - size * 0.28, center.y + size * 0.12),
            pos2(center.x - size * 0.05, center.y + size * 0.34),
        ],
        check,
    );
    painter.line_segment(
        [
            pos2(center.x - size * 0.05, center.y + size * 0.34),
            pos2(center.x + size * 0.32, center.y - size * 0.08),
        ],
        check,
    );
}

pub fn draw_gear(painter: &Painter, center: Pos2, r: f32, color: Color32) {
    let s = Stroke::new(1.6, color);
    painter.circle_stroke(center, r * 0.58, s);
    for i in 0..8 {
        let a = (i as f32) * std::f32::consts::FRAC_PI_4;
        painter.line_segment(
            [
                pos2(center.x + a.cos() * r * 0.65, center.y + a.sin() * r * 0.65),
                pos2(center.x + a.cos() * r, center.y + a.sin() * r),
            ],
            Stroke::new(2.0, color),
        );
    }
}

pub fn draw_star(painter: &Painter, center: Pos2, r: f32, filled: bool, color: Color32) {
    let mut pts = Vec::with_capacity(10);
    for i in 0..10 {
        let a = -std::f32::consts::FRAC_PI_2 + (i as f32) * (std::f32::consts::PI / 5.0);
        let rad = if i % 2 == 0 { r } else { r * 0.44 };
        pts.push(pos2(center.x + a.cos() * rad, center.y + a.sin() * rad));
    }
    if filled {
        for i in 0..5 {
            let p1 = pts[i * 2];
            let p2 = pts[(i * 2 + 1) % 10];
            let p3 = pts[(i * 2 + 9) % 10];
            painter.add(Shape::convex_polygon(
                vec![center, p3, p1, p2],
                color,
                Stroke::NONE,
            ));
        }
    } else {
        pts.push(pts[0]);
        painter.add(Shape::line(pts, Stroke::new(1.3, color)));
    }
}

pub fn draw_info_circle(painter: &Painter, center: Pos2, r: f32, color: Color32) {
    painter.circle_stroke(center, r, Stroke::new(1.4, color));
    painter.circle_filled(pos2(center.x, center.y - r * 0.42), r * 0.14, color);
    painter.line_segment(
        [
            pos2(center.x, center.y - r * 0.10),
            pos2(center.x, center.y + r * 0.50),
        ],
        Stroke::new(1.5, color),
    );
}

pub fn draw_refresh(painter: &Painter, center: Pos2, r: f32, color: Color32) {
    let pts: Vec<Pos2> = (0..=16)
        .map(|i| {
            let a = -0.35 + (i as f32 / 16.0) * std::f32::consts::PI * 1.55;
            pos2(center.x + a.cos() * r, center.y + a.sin() * r)
        })
        .collect();
    painter.add(Shape::line(pts.clone(), Stroke::new(1.6, color)));
    if let Some(&tip) = pts.last() {
        painter.add(Shape::line(
            vec![tip + vec2(-3.2, -0.5), tip, tip + vec2(0.5, 3.6)],
            Stroke::new(1.6, color),
        ));
    }
}

pub fn draw_clock(painter: &Painter, center: Pos2, r: f32, color: Color32) {
    painter.circle_stroke(center, r, Stroke::new(1.4, color));
    painter.line_segment(
        [center, pos2(center.x, center.y - r * 0.55)],
        Stroke::new(1.3, color),
    );
    painter.line_segment(
        [center, pos2(center.x + r * 0.45, center.y + r * 0.15)],
        Stroke::new(1.3, color),
    );
}

pub fn draw_plus_square(painter: &Painter, center: Pos2, r: f32, color: Color32) {
    painter.rect_stroke(
        Rect::from_center_size(center, vec2(r * 2.0, r * 2.0)),
        2.0,
        Stroke::new(1.4, color),
        egui::StrokeKind::Inside,
    );
    let arm = r * 0.55;
    painter.line_segment(
        [
            pos2(center.x - arm, center.y),
            pos2(center.x + arm, center.y),
        ],
        Stroke::new(1.5, color),
    );
    painter.line_segment(
        [
            pos2(center.x, center.y - arm),
            pos2(center.x, center.y + arm),
        ],
        Stroke::new(1.5, color),
    );
}

pub fn draw_friends_icon(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    // Two clean silhouettes matching Steam's Friends & Chat bottom-right icon
    let h1 = pos2(center.x - size * 0.25, center.y - size * 0.28);
    let h2 = pos2(center.x + size * 0.30, center.y - size * 0.18);
    painter.circle_filled(h1, size * 0.26, color);
    painter.rect_filled(
        Rect::from_center_size(
            pos2(h1.x, center.y + size * 0.30),
            vec2(size * 0.68, size * 0.44),
        ),
        3.0,
        color,
    );
    let dim = Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 180);
    painter.circle_filled(h2, size * 0.20, dim);
    painter.rect_filled(
        Rect::from_center_size(
            pos2(h2.x, center.y + size * 0.32),
            vec2(size * 0.48, size * 0.36),
        ),
        2.5,
        dim,
    );
}

pub fn draw_bell(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    let pts = vec![
        pos2(center.x - size * 0.58, center.y + size * 0.42),
        pos2(center.x - size * 0.38, center.y - size * 0.38),
        pos2(center.x, center.y - size * 0.62),
        pos2(center.x + size * 0.38, center.y - size * 0.38),
        pos2(center.x + size * 0.58, center.y + size * 0.42),
    ];
    painter.add(Shape::convex_polygon(pts, color, Stroke::NONE));
    painter.circle_filled(pos2(center.x, center.y + size * 0.62), size * 0.17, color);
}

pub fn draw_megaphone(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    let pts = vec![
        pos2(center.x - size * 0.65, center.y - size * 0.18),
        pos2(center.x + size * 0.58, center.y - size * 0.62),
        pos2(center.x + size * 0.58, center.y + size * 0.52),
        pos2(center.x - size * 0.65, center.y + size * 0.14),
    ];
    painter.add(Shape::convex_polygon(pts, color, Stroke::NONE));
    painter.line_segment(
        [
            pos2(center.x - size * 0.36, center.y + size * 0.18),
            pos2(center.x - size * 0.22, center.y + size * 0.68),
        ],
        Stroke::new(1.8, color),
    );
}

pub fn draw_chevron_down(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    painter.add(Shape::line(
        vec![
            pos2(center.x - size, center.y - size * 0.4),
            pos2(center.x, center.y + size * 0.45),
            pos2(center.x + size, center.y - size * 0.4),
        ],
        Stroke::new(1.5, color),
    ));
}

pub fn draw_chevron_right(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    painter.add(Shape::line(
        vec![
            pos2(center.x - size * 0.4, center.y - size),
            pos2(center.x + size * 0.45, center.y),
            pos2(center.x - size * 0.4, center.y + size),
        ],
        Stroke::new(1.5, color),
    ));
}

pub fn draw_close_x(painter: &Painter, center: Pos2, r: f32, color: Color32) {
    let s = Stroke::new(1.6, color);
    painter.line_segment(
        [
            pos2(center.x - r, center.y - r),
            pos2(center.x + r, center.y + r),
        ],
        s,
    );
    painter.line_segment(
        [
            pos2(center.x + r, center.y - r),
            pos2(center.x - r, center.y + r),
        ],
        s,
    );
}

pub fn draw_sliders(painter: &Painter, center: Pos2, r: f32, color: Color32) {
    let s = Stroke::new(1.4, color);
    for (dy, knob_x) in [
        (-r * 0.52, -r * 0.25),
        (0.0, r * 0.35),
        (r * 0.52, -r * 0.10),
    ] {
        painter.line_segment(
            [
                pos2(center.x - r * 0.85, center.y + dy),
                pos2(center.x + r * 0.85, center.y + dy),
            ],
            s,
        );
        painter.circle_filled(pos2(center.x + knob_x, center.y + dy), 2.1, color);
    }
}
