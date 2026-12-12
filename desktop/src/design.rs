use eframe::egui::*;
use egui_phosphor::regular as ico;

pub const fn rgb(hex: u32) -> Color32 {
    Color32::from_rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
}
pub const BG: Color32 = rgb(0x111419);
pub const CHROME: Color32 = rgb(0x191d24);
pub const SIDE: Color32 = rgb(0x161a20);
pub const LINE: Color32 = rgb(0x2a3039);
pub const HOVER: Color32 = rgb(0x212730);
pub const TEXT: Color32 = rgb(0xe9edf5);
pub const SUB: Color32 = rgb(0xb6bfce);
pub const MUTED: Color32 = rgb(0x8e99ab);
pub const MINT: Color32 = rgb(0x59e5c0);
pub const RED: Color32 = rgb(0xff828b);
pub const GOLD: Color32 = rgb(0xf4bd73);
pub const BLUE: Color32 = rgb(0x7db6ff);
pub const LILAC: Color32 = rgb(0xb09bff);
pub const COLORS: [Color32; 8] = [
    BLUE,
    LILAC,
    MINT,
    GOLD,
    rgb(0xf293ba),
    rgb(0x80d5ef),
    rgb(0xf99d84),
    rgb(0x9bd28c),
];

pub fn setup(ctx: &Context) {
    let mut fonts = FontDefinitions::default();
    for (key, data) in [
        (
            "Inter",
            include_bytes!("../assets/Inter-400.ttf").as_slice(),
        ),
        ("Semi", include_bytes!("../assets/Inter-600.ttf").as_slice()),
    ] {
        fonts
            .font_data
            .insert(key.into(), FontData::from_static(data).into());
    }
    egui_phosphor::add_to_fonts(&mut fonts, egui_phosphor::Variant::Regular);
    let names = fonts.families.get_mut(&FontFamily::Proportional).unwrap();
    names.insert(0, "Inter".into());
    let mut bold = names.clone();
    bold.insert(0, "Semi".into());
    fonts
        .families
        .insert(FontFamily::Name("semibold".into()), bold);
    ctx.set_fonts(fonts);
    let mut style = Style {
        visuals: Visuals::dark(),
        ..Default::default()
    };
    style.visuals.window_fill = CHROME;
    style.visuals.panel_fill = BG;
    style.visuals.extreme_bg_color = BG;
    style.visuals.widgets.inactive.bg_fill = HOVER;
    style.visuals.widgets.inactive.weak_bg_fill = HOVER;
    style.visuals.selection.bg_fill = rgb(0x24514d);
    style.visuals.selection.stroke = Stroke::new(1., MINT);
    style.visuals.hyperlink_color = MINT;
    style.visuals.override_text_color = Some(TEXT);
    style.spacing.item_spacing = vec2(8., 0.);
    style.spacing.interact_size.y = 29.;
    style.spacing.scroll.floating_width = 5.;
    style
        .text_styles
        .insert(TextStyle::Body, FontId::proportional(14.));
    style
        .text_styles
        .insert(TextStyle::Button, FontId::proportional(14.));
    ctx.set_style(style);
}

pub fn bold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("semibold".into()))
}
pub fn area(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect::from_min_size(pos2(x, y), vec2(w, h))
}
pub fn row(ui: &mut Ui, h: f32) -> Rect {
    ui.allocate_exact_size(vec2(ui.available_width(), h), Sense::hover())
        .0
}
pub fn text(p: &Painter, at: Pos2, label: &str, size: f32, c: Color32) -> Rect {
    p.text(
        at,
        Align2::LEFT_CENTER,
        label,
        FontId::proportional(size),
        c,
    )
}
pub fn strong(p: &Painter, at: Pos2, label: &str, size: f32, c: Color32) -> Rect {
    p.text(at, Align2::LEFT_CENTER, label, bold(size), c)
}
pub fn icon(p: &Painter, at: Pos2, glyph: &str, size: f32, c: Color32) {
    p.text(
        at,
        Align2::CENTER_CENTER,
        glyph,
        FontId::proportional(size),
        c,
    );
}
pub fn line(p: &Painter, a: Pos2, b: Pos2) {
    p.line_segment([a, b], Stroke::new(1., LINE));
}
pub fn click(ui: &mut Ui, rect: Rect) -> Response {
    let id = ui.next_auto_id();
    ui.skip_ahead_auto_ids(1);
    ui.interact(rect, id, Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand)
}
pub fn icon_button(ui: &mut Ui, at: Pos2, glyph: &str, tip: &str, selected: bool) -> bool {
    let rect = Rect::from_center_size(at, vec2(29., 29.));
    let r = click(ui, rect).on_hover_text(tip);
    if r.hovered() || selected {
        ui.painter().rect_filled(rect, 5, HOVER);
    }
    icon(
        ui.painter(),
        at,
        glyph,
        19.,
        if selected {
            MINT
        } else if r.hovered() {
            TEXT
        } else {
            SUB
        },
    );
    r.clicked()
}
pub fn button(ui: &mut Ui, r: Rect, glyph: &str, label: &str, primary: bool) -> Response {
    let res = click(ui, r);
    let p = ui.painter();
    let (bg, fg) = if primary {
        (
            if res.hovered() { rgb(0x87f5d3) } else { MINT },
            rgb(0x0b2923),
        )
    } else {
        (if res.hovered() { LINE } else { CHROME }, TEXT)
    };
    p.rect_filled(r, 6, bg);
    if !primary {
        p.rect_stroke(r, 6, Stroke::new(1., rgb(0x373f4a)), StrokeKind::Inside);
    }
    let galley = p.layout_no_wrap(label.into(), bold(13.5), fg);
    let x = r.center().x - (galley.size().x + 26.) / 2.;
    icon(p, pos2(x + 9., r.center().y), glyph, 18., fg);
    p.galley(
        pos2(x + 26., r.center().y - galley.size().y / 2.),
        galley,
        fg,
    );
    res
}
pub fn caret(open: bool) -> &'static str {
    if open {
        ico::CARET_DOWN
    } else {
        ico::CARET_RIGHT
    }
}

pub fn logo(p: &Painter, pos: Pos2) {
    let at = |x, y| pos + vec2(x, y);
    for (y, c) in [(0., rgb(0x249c89)), (-7., MINT)] {
        p.add(Shape::line(
            vec![at(-11., y), at(-3., y + 8.), at(11., y - 6.)],
            Stroke::new(4., c),
        ));
    }
}

// Isometric circuit board with stacked, offset plates. Draw in points for crisp HiDPI scaling.
pub fn artwork(p: &Painter, center: Pos2) {
    let at = |x, y| center + vec2(x, y);
    for i in -16i32..=16 {
        for j in -6i32..=6 {
            let pos = at(i as f32 * 14., j as f32 * 14.);
            let d = pos - center;
            let k = 1. - (d.x / 232.).powi(2) - (d.y / 99.).powi(2);
            if k > 0. {
                p.circle_filled(pos, 1., rgb(0x49737b).gamma_multiply(k * 0.8));
            }
        }
    }
    for i in (1..=18).rev() {
        p.add(Shape::ellipse_filled(
            center,
            vec2(138., 90.) * (i as f32 / 18.),
            Color32::from_rgba_unmultiplied(20, 207, 166, 3),
        ));
    }
    for s in [-1., 1.] {
        for (i, (x, y, w)) in [
            (144., -46., 41.),
            (119., -11., 64.),
            (148., 37., 38.),
            (93., 56., 30.),
        ]
        .into_iter()
        .enumerate()
        {
            let end = at(s * x, y + if s < 0. { 9. } else { -5. });
            let bend = end - vec2(s * w, 0.);
            let start = at(s * 35., bend.y - center.y + if i < 2 { 28. } else { -31. });
            let c = if i == 1 || i == 3 {
                rgb(0x377d78)
            } else {
                rgb(0x295255)
            };
            p.add(Shape::line(vec![start, bend, end], Stroke::new(1.2, c)));
            p.circle_filled(end, 3.4, BG);
            p.circle_stroke(end, 2.7, Stroke::new(1.4, if i == 1 { MINT } else { c }));
        }
    }
    for (x, y) in [
        (-88., -58.),
        (-129., 56.),
        (89., -49.),
        (132., 17.),
        (65., 76.),
    ] {
        let a = at(x, y);
        p.line_segment([a - vec2(3., 0.), a + vec2(3., 0.)], (1.3, MINT));
        p.line_segment([a - vec2(0., 3.), a + vec2(0., 3.)], (1.3, MINT));
    }
    for (y, edge, top, side) in [
        (19., 0x307c74, 0x193938, 0x112b2f),
        (-3., 0x47b49e, 0x1b534d, 0x133937),
        (-25., 0x6ff7d2, 0x24675c, 0x155147),
    ] {
        let a = at(-68., y);
        let b = at(0., y - 35.);
        let c = at(68., y);
        let d = at(0., y + 35.);
        let h = vec2(0., 13.);
        let stroke = Stroke::new(1.35, rgb(edge));
        for (l, r, col) in [(a, d, rgb(side)), (d, c, rgb(0x112f32))] {
            p.add(Shape::convex_polygon(vec![l, r, r + h, l + h], col, stroke));
        }
        for offset in [12., 19., 26.] {
            p.circle_filled(c + vec2(-offset, offset * 0.515 + 6.5), 1.65, rgb(edge));
        }
        p.add(Shape::convex_polygon(vec![a, b, c, d], rgb(top), stroke));
        p.add(Shape::closed_line(
            [a, b, c, d].map(|v| v.lerp(at(0., y), 0.13)).to_vec(),
            Stroke::new(1., rgb(edge).gamma_multiply(0.42)),
        ));
    }
    let white = rgb(0xacffe5);
    for s in [-1., 1.] {
        p.add(Shape::line(
            vec![at(s * 14., -33.), at(s * 28., -25.), at(s * 14., -17.)],
            Stroke::new(3.5, white),
        ));
    }
    p.line_segment([at(6., -37.), at(-6., -13.)], (3.4, white));
}
