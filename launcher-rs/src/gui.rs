// Native glass-morphism desktop UI for the Unicorn Overlord Europe launcher.
// Built with eframe/egui; no web view and no local HTTP server.

use crate::app::{self, App};
use crate::extract;
use crate::json::Json;
use eframe::egui::{
    self, Align, Align2, Color32, CornerRadius, CursorIcon, FontFamily, FontId, Layout, Margin, Pos2,
    Rect, RichText, Sense, Stroke, StrokeKind, TextureHandle, TextureOptions, Ui, UiBuilder, Vec2,
};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;
use std::time::{Duration, Instant};

const LAUNCHER_VERSION: &str = "0.3.1";

// Brand palette
const GOLD: Color32 = Color32::from_rgb(240, 202, 122);
const GOLD_BRIGHT: Color32 = Color32::from_rgb(255, 236, 186);
const GOLD_DEEP: Color32 = Color32::from_rgb(184, 134, 58);
const INK: Color32 = Color32::from_rgb(247, 243, 234);
const MUTED: Color32 = Color32::from_rgb(198, 208, 226);
const FAINT: Color32 = Color32::from_rgb(146, 162, 190);
const OK_GREEN: Color32 = Color32::from_rgb(120, 232, 178);
const DANGER: Color32 = Color32::from_rgb(255, 150, 140);
const GOLD_BTN_TOP: Color32 = Color32::from_rgb(255, 224, 150);
const GOLD_BTN_BOT: Color32 = Color32::from_rgb(203, 142, 48);
const CRIMSON_TOP: Color32 = Color32::from_rgb(226, 78, 68);
const CRIMSON_BOT: Color32 = Color32::from_rgb(130, 30, 36);
const GLASS_STROKE: Color32 = Color32::from_rgba_premultiplied(136, 158, 196, 40);

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Play,
    Setup,
    Settings,
    Controls,
    Logs,
    About,
}

impl Page {
    pub fn from_arg(s: &str) -> Option<Page> {
        match s.trim().to_ascii_lowercase().as_str() {
            "play" | "home" | "main" => Some(Page::Play),
            "setup" | "extract" | "pkg" | "install" => Some(Page::Setup),
            "settings" | "config" => Some(Page::Settings),
            "controls" | "input" => Some(Page::Controls),
            "logs" | "log" => Some(Page::Logs),
            "about" | "credits" => Some(Page::About),
            _ => None,
        }
    }
    fn label(self) -> &'static str {
        match self {
            Page::Play => "Play",
            Page::Setup => "Extract PKGs",
            Page::Settings => "Settings",
            Page::Controls => "Controls",
            Page::Logs => "Logs",
            Page::About => "About & Credits",
        }
    }
    fn sublabel(self) -> &'static str {
        match self {
            Page::Play => "Launch and status",
            Page::Setup => "Install from base + update",
            Page::Settings => "Graphics, input, advanced",
            Page::Controls => "Keyboard, mouse, gamepads",
            Page::Logs => "Live runtime output",
            Page::About => "Project and legal",
        }
    }
}

pub struct UiOptions {
    pub page: Page,
    pub screenshot: Option<PathBuf>,
    pub scroll: f32,
}

struct Tex {
    handle: TextureHandle,
    size: Vec2,
}

struct Textures {
    bg: Tex,
    logo: Tex,
    hero_castle: Tex,
    characters: Tex,
    story: Tex,
    world: Tex,
    battle: Tex,
}

#[derive(Clone, Default)]
struct IdentityView {
    ok: bool,
    title_id: String,
    region: String,
    app_ver: String,
    content_id: String,
    sfo_version: String,
    eboot_bytes: u64,
    eboot_sha256: String,
    lines: Vec<String>,
}

impl IdentityView {
    fn from_json(j: &Json) -> Self {
        let s = |k: &str| j.get(k).and_then(|v| v.as_str()).map(|v| v.to_string()).unwrap_or_default();
        let mut lines = Vec::new();
        if let Some(Json::Arr(a)) = j.get("lines") {
            for l in a {
                if let Some(t) = l.as_str() {
                    lines.push(t.to_string());
                }
            }
        }
        IdentityView {
            ok: matches!(j.get("ok"), Some(Json::Bool(true))),
            title_id: s("title_id"),
            region: s("region"),
            app_ver: s("app_ver"),
            content_id: s("content_id"),
            sfo_version: s("sfo_version"),
            eboot_bytes: match j.get("eboot_bytes") {
                Some(Json::Num(n)) => *n as u64,
                _ => 0,
            },
            eboot_sha256: s("eboot_sha256"),
            lines,
        }
    }
}

struct Toast {
    text: String,
    ok: bool,
    created: Instant,
}

fn json_str(j: &Json, key: &str) -> String {
    j.get(key).and_then(|v| v.as_str()).map(|v| v.to_string()).unwrap_or_default()
}

fn json_bool(j: &Json, key: &str) -> bool {
    matches!(j.get(key), Some(Json::Bool(true)))
}

fn f_display(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("display".into()))
}
fn f_display_regular(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("display_regular".into()))
}
fn f_body(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("body".into()))
}
fn f_medium(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("body_medium".into()))
}
fn f_semi(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("body_semibold".into()))
}
fn f_bold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("body_bold".into()))
}
fn f_mono(size: f32) -> FontId {
    FontId::new(size, FontFamily::Monospace)
}

fn configure_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    let mut add = |name: &str, bytes: &'static [u8]| {
        fonts.font_data.insert(name.to_string(), Arc::new(egui::FontData::from_static(bytes)));
    };
    add("Cinzel-Bold", include_bytes!("../assets/fonts/CinzelDecorative-Bold.ttf"));
    add("Cinzel-Regular", include_bytes!("../assets/fonts/CinzelDecorative-Regular.ttf"));
    add("Barlow-Regular", include_bytes!("../assets/fonts/Barlow-Regular.ttf"));
    add("Barlow-Medium", include_bytes!("../assets/fonts/Barlow-Medium.ttf"));
    add("Barlow-SemiBold", include_bytes!("../assets/fonts/Barlow-SemiBold.ttf"));
    add("Barlow-Bold", include_bytes!("../assets/fonts/Barlow-Bold.ttf"));

    // Keep egui's bundled default fonts as glyph fallbacks where available.
    let fallback: Vec<String> = fonts.font_data.keys().filter(|k| !k.starts_with("Cinzel") && !k.starts_with("Barlow")).cloned().collect();
    let mut family = |name: &str, primary: &[&str]| {
        let mut chain: Vec<String> = primary.iter().map(|s| s.to_string()).collect();
        chain.extend(fallback.iter().cloned());
        fonts.families.insert(FontFamily::Name(name.into()), chain);
    };
    family("display", &["Cinzel-Bold", "Barlow-Bold"]);
    family("display_regular", &["Cinzel-Regular", "Barlow-Medium"]);
    family("body", &["Barlow-Regular"]);
    family("body_medium", &["Barlow-Medium"]);
    family("body_semibold", &["Barlow-SemiBold"]);
    family("body_bold", &["Barlow-Bold"]);
    if let Some(p) = fonts.families.get_mut(&FontFamily::Proportional) {
        p.insert(0, "Barlow-Medium".into());
        p.insert(1, "Barlow-Regular".into());
    }
    ctx.set_fonts(fonts);
}

fn configure_style(ctx: &egui::Context) {
    let mut visuals = egui::Visuals::dark();
    visuals.panel_fill = Color32::TRANSPARENT;
    visuals.window_fill = Color32::from_rgba_premultiplied(16, 24, 40, 235);
    visuals.window_stroke = Stroke::new(1.0, GLASS_STROKE);
    visuals.extreme_bg_color = Color32::from_rgb(8, 13, 23);
    visuals.faint_bg_color = Color32::from_rgba_premultiplied(30, 42, 64, 120);
    visuals.override_text_color = Some(INK);
    visuals.selection.bg_fill = Color32::from_rgba_premultiplied(120, 92, 38, 180);
    visuals.selection.stroke = Stroke::new(1.0, GOLD_BRIGHT);
    visuals.widgets.inactive.bg_fill = Color32::from_rgba_premultiplied(22, 32, 52, 160);
    visuals.widgets.hovered.bg_fill = Color32::from_rgba_premultiplied(36, 50, 78, 200);
    visuals.widgets.active.bg_fill = Color32::from_rgba_premultiplied(55, 72, 104, 220);
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, GLASS_STROKE);
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, Color32::from_rgba_premultiplied(226, 190, 112, 130));
    visuals.widgets.active.bg_stroke = Stroke::new(1.0, GOLD);
    ctx.set_visuals(visuals);
    ctx.all_styles_mut(|s| {
        s.spacing.item_spacing = Vec2::new(10.0, 10.0);
        s.spacing.button_padding = Vec2::new(14.0, 8.0);
        s.spacing.scroll.bar_width = 8.0;
        s.spacing.scroll.floating = true;
        s.spacing.interact_size = Vec2::new(36.0, 34.0);
    });
}

fn load_tex(ctx: &egui::Context, name: &str, bytes: &[u8]) -> Tex {
    let img = image::load_from_memory(bytes)
        .unwrap_or_else(|e| panic!("failed to decode embedded image {name}: {e}"))
        .to_rgba8();
    let size = [img.width() as usize, img.height() as usize];
    let color_image = egui::ColorImage::from_rgba_unmultiplied(size, img.as_raw());
    let handle = ctx.load_texture(name.to_string(), color_image, TextureOptions::LINEAR);
    Tex { handle, size: Vec2::new(size[0] as f32, size[1] as f32) }
}

fn load_textures(ctx: &egui::Context) -> Textures {
    Textures {
        bg: load_tex(ctx, "bg_ambient", include_bytes!("../assets/img/bg_ambient.jpg")),
        logo: load_tex(ctx, "logo", include_bytes!("../assets/img/logo.png")),
        hero_castle: load_tex(ctx, "hero_castle", include_bytes!("../assets/img/hero_castle.jpg")),
        characters: load_tex(ctx, "characters", include_bytes!("../assets/img/characters.png")),
        story: load_tex(ctx, "story", include_bytes!("../assets/img/story.jpg")),
        world: load_tex(ctx, "world", include_bytes!("../assets/img/world.jpg")),
        battle: load_tex(ctx, "battle", include_bytes!("../assets/img/battle.jpg")),
    }
}

fn paint_cover(painter: &egui::Painter, tex: &Tex, rect: Rect, tint: Color32) {
    let (tw, th) = (tex.size.x.max(1.0), tex.size.y.max(1.0));
    let scale = (rect.width() / tw).max(rect.height() / th);
    let (vw, vh) = (tw * scale, th * scale);
    let uv_w = rect.width() / vw;
    let uv_h = rect.height() / vh;
    let uv_x = (1.0 - uv_w) * 0.5;
    let uv_y = (1.0 - uv_h) * 0.48;
    painter.image(
        tex.handle.id(),
        rect,
        Rect::from_min_max(Pos2::new(uv_x, uv_y), Pos2::new(uv_x + uv_w, uv_y + uv_h)),
        tint,
    );
}

fn paint_hgradient(painter: &egui::Painter, rect: Rect, left: Color32, right: Color32, _steps: usize) {
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(rect.left_top(), left);
    mesh.colored_vertex(rect.right_top(), right);
    mesh.colored_vertex(rect.right_bottom(), right);
    mesh.colored_vertex(rect.left_bottom(), left);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    painter.add(egui::Shape::mesh(mesh));
}

fn paint_vgradient(painter: &egui::Painter, rect: Rect, top: Color32, bottom: Color32, _steps: usize) {
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(rect.left_top(), top);
    mesh.colored_vertex(rect.right_top(), top);
    mesh.colored_vertex(rect.right_bottom(), bottom);
    mesh.colored_vertex(rect.left_bottom(), bottom);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    painter.add(egui::Shape::mesh(mesh));
}

fn paint_scrim(painter: &egui::Painter, rect: Rect) {
    // Deep left-to-right scrim keeps the sidebar and text legible over the ambient art.
    paint_hgradient(painter, rect, Color32::from_rgba_unmultiplied(4, 8, 16, 190), Color32::from_rgba_unmultiplied(4, 8, 16, 46), 48);
    paint_vgradient(painter, Rect::from_min_max(rect.left_top(), Pos2::new(rect.right(), rect.top() + 110.0)), Color32::from_rgba_unmultiplied(4, 8, 16, 120), Color32::from_rgba_unmultiplied(4, 8, 16, 0), 24);
    paint_vgradient(painter, Rect::from_min_max(Pos2::new(rect.left(), rect.bottom() - 130.0), rect.right_bottom()), Color32::from_rgba_unmultiplied(4, 8, 16, 0), Color32::from_rgba_unmultiplied(4, 8, 16, 140), 24);
}

fn glass_frame() -> egui::Frame {
    egui::Frame::new()
        .fill(Color32::from_rgba_unmultiplied(15, 24, 40, 170))
        .corner_radius(CornerRadius::same(18))
        .stroke(Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 34)))
        .inner_margin(Margin::same(20))
        .shadow(egui::epaint::Shadow { offset: [0, 12], blur: 28, spread: 0, color: Color32::from_black_alpha(80) })
}

fn glass_frame_tight() -> egui::Frame {
    glass_frame().inner_margin(Margin::symmetric(16, 14))
}

fn glass_card(ui: &mut Ui, add: impl FnOnce(&mut Ui)) {
    let r = glass_frame().show(ui, add);
    let rect = r.response.rect;
    // Fine inner highlight for the glass edge.
    ui.painter().rect_stroke(rect.shrink(1.0), CornerRadius::same(17), Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 16)), StrokeKind::Inside);
}

fn pill(ui: &mut Ui, text: &str, color: Color32, fill: Color32) {
    let font = f_semi(11.0);
    let galley = ui.painter().layout_no_wrap(text.to_string(), font.clone(), color);
    let size = Vec2::new(galley.size().x + 22.0, 24.0);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    ui.painter().rect_filled(rect, CornerRadius::same(12), fill);
    ui.painter().rect_stroke(rect, CornerRadius::same(12), Stroke::new(1.0, Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 110)), StrokeKind::Inside);
    ui.painter().galley(Pos2::new(rect.left() + 11.0, rect.center().y - galley.size().y * 0.5), galley, color);
}

fn status_dot(painter: &egui::Painter, center: Pos2, color: Color32, glow: bool) {
    if glow {
        painter.circle_filled(center, 8.0, Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 38));
    }
    painter.circle_filled(center, 4.0, color);
}

#[derive(Clone, Copy, PartialEq)]
enum BtnKind {
    Gold,
    Crimson,
    Glass,
    Danger,
    Ghost,
}

fn glow_button(ui: &mut Ui, id: &str, label: &str, sub: Option<&str>, width: f32, height: f32, kind: BtnKind, enabled: bool, play_icon: bool) -> bool {
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, height), sense);
    let resp = if enabled { resp.on_hover_cursor(CursorIcon::PointingHand) } else { resp };
    let ctx = ui.ctx().clone();
    let hover_t = ctx.animate_bool(ui.scope_id().with(("btn_hover", id)), enabled && resp.hovered());
    let press_t = if enabled && resp.is_pointer_button_down_on() { 1.0 } else { 0.0 };
    let draw_rect = rect.translate(Vec2::new(0.0, press_t * 1.5));
    let r = CornerRadius::same((height * 0.26).clamp(12.0, 22.0) as u8);
    let painter = ui.painter().clone();

    let (top, bot, txt, sub_txt, glow_col, border_col) = match kind {
        BtnKind::Gold => (
            lerp_col(GOLD_BTN_TOP, Color32::from_rgb(255, 243, 205), hover_t),
            lerp_col(GOLD_BTN_BOT, Color32::from_rgb(228, 172, 70), hover_t),
            Color32::from_rgb(38, 25, 8),
            Color32::from_rgb(74, 48, 12),
            Color32::from_rgb(255, 190, 84),
            Color32::from_rgb(255, 239, 198),
        ),
        BtnKind::Crimson => (
            lerp_col(CRIMSON_TOP, Color32::from_rgb(245, 100, 82), hover_t),
            lerp_col(CRIMSON_BOT, Color32::from_rgb(158, 42, 42), hover_t),
            Color32::from_rgb(255, 241, 224),
            Color32::from_rgb(255, 210, 190),
            Color32::from_rgb(255, 96, 78),
            Color32::from_rgb(255, 196, 170),
        ),
        BtnKind::Glass => (
            Color32::from_rgba_unmultiplied(66, 86, 122, 160),
            Color32::from_rgba_unmultiplied(24, 34, 56, 190),
            INK,
            MUTED,
            Color32::from_rgb(130, 170, 255),
            Color32::from_rgba_unmultiplied(220, 230, 250, 78),
        ),
        BtnKind::Danger => (
            Color32::from_rgba_unmultiplied(96, 30, 38, 195),
            Color32::from_rgba_unmultiplied(52, 18, 28, 210),
            Color32::from_rgb(255, 214, 206),
            Color32::from_rgb(255, 170, 158),
            Color32::from_rgb(255, 90, 94),
            Color32::from_rgba_unmultiplied(255, 140, 128, 130),
        ),
        BtnKind::Ghost => (
            Color32::from_rgba_unmultiplied(255, 255, 255, 16),
            Color32::from_rgba_unmultiplied(255, 255, 255, 6),
            MUTED,
            FAINT,
            Color32::from_rgb(255, 210, 130),
            Color32::from_rgba_unmultiplied(255, 255, 255, 40),
        ),
    };

    if enabled {
        let glow_alpha = match kind {
            BtnKind::Gold | BtnKind::Crimson => 38.0 + hover_t * 80.0,
            BtnKind::Danger => 16.0 + hover_t * 46.0,
            BtnKind::Glass | BtnKind::Ghost => hover_t * 38.0,
        };
        for i in 0..3 {
            let e = 2.0 + i as f32 * 2.2 + hover_t * 2.6;
            painter.rect_filled(draw_rect.expand(e), CornerRadius::same((r.nw as f32 + e) as u8), Color32::from_rgba_unmultiplied(glow_col.r(), glow_col.g(), glow_col.b(), (glow_alpha / (1.0 + i as f32 * 1.2)) as u8));
        }
    }
    let alpha = if enabled { 255 } else { 120 };
    let top_c = Color32::from_rgba_unmultiplied(top.r(), top.g(), top.b(), (top.a() as f32 * alpha as f32 / 255.0) as u8);
    let bot_c = Color32::from_rgba_unmultiplied(bot.r(), bot.g(), bot.b(), (bot.a() as f32 * alpha as f32 / 255.0) as u8);
    painter.rect_filled(draw_rect, r, bot_c);
    let mid_c = lerp_col(top_c, bot_c, 0.48);
    let upper = Rect::from_min_max(draw_rect.min, Pos2::new(draw_rect.right(), draw_rect.top() + draw_rect.height() * 0.66));
    painter.rect_filled(upper, CornerRadius { nw: r.nw, ne: r.ne, sw: 10.min(r.sw), se: 10.min(r.se) }, mid_c);
    let crown = Rect::from_min_max(draw_rect.min, Pos2::new(draw_rect.right(), draw_rect.top() + draw_rect.height() * 0.34));
    painter.rect_filled(crown, CornerRadius { nw: r.nw, ne: r.ne, sw: 8.min(r.sw), se: 8.min(r.se) }, top_c);
    // Thin glossy highlight near the top edge (kept clear of the label).
    let sheen = Rect::from_min_size(Pos2::new(draw_rect.left() + 12.0, draw_rect.top() + 3.0), Vec2::new((draw_rect.width() - 24.0).max(1.0), (draw_rect.height() * 0.15).max(2.0)));
    painter.rect_filled(sheen, CornerRadius::same(r.nw.min(8)), Color32::from_rgba_unmultiplied(255, 255, 255, (18.0 + hover_t * 16.0) as u8));
    painter.rect_stroke(draw_rect, r, Stroke::new(1.4, Color32::from_rgba_unmultiplied(border_col.r(), border_col.g(), border_col.b(), ((border_col.a() as f32) * 0.65 + hover_t * 55.0).min(255.0) as u8)), StrokeKind::Inside);

    let icon_w = if play_icon { height * 0.62 } else { 0.0 };
    let mut text_rect = draw_rect;
    if play_icon {
        let c = Pos2::new(draw_rect.left() + 34.0, draw_rect.center().y);
        let cr = (height * 0.24).min(22.0);
        painter.circle_filled(c, cr, if kind == BtnKind::Gold { Color32::from_rgba_unmultiplied(45, 28, 8, 44) } else { Color32::from_rgba_unmultiplied(255, 255, 255, 34) });
        painter.circle_stroke(c, cr, Stroke::new(1.2, Color32::from_rgba_unmultiplied(txt.r(), txt.g(), txt.b(), 150)));
        let tri = vec![
            Pos2::new(c.x - cr * 0.28, c.y - cr * 0.46),
            Pos2::new(c.x + cr * 0.50, c.y),
            Pos2::new(c.x - cr * 0.28, c.y + cr * 0.46),
        ];
        painter.add(egui::Shape::convex_polygon(tri, txt, Stroke::NONE));
        text_rect.min.x += icon_w;
    }
    let main_size = if sub.is_some() { (height * 0.255).clamp(16.0, 22.0) } else { (height * 0.32).clamp(14.0, 20.0) };
    let main_col = Color32::from_rgba_unmultiplied(txt.r(), txt.g(), txt.b(), alpha);
    if let Some(sub_text) = sub {
        let sub_col = Color32::from_rgba_unmultiplied(sub_txt.r(), sub_txt.g(), sub_txt.b(), if enabled { 225 } else { 110 });
        let center = text_rect.center();
        painter.text(Pos2::new(center.x, center.y - 10.5), Align2::CENTER_CENTER, label, f_bold(main_size), main_col);
        painter.text(Pos2::new(center.x, center.y + 11.5), Align2::CENTER_CENTER, sub_text, f_medium(11.0), sub_col);
    } else {
        // Optical vertical centering: cap-height labels in Barlow sit ~2 px low on the galley center.
        painter.text(text_rect.center() + Vec2::new(0.0, -2.0), Align2::CENTER_CENTER, label, f_bold(main_size), main_col);
    }
    if enabled && resp.hovered() { ctx.request_repaint(); }
    enabled && resp.clicked()
}

fn lerp_col(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    Color32::from_rgba_unmultiplied(
        (a.r() as f32 * (1.0 - t) + b.r() as f32 * t) as u8,
        (a.g() as f32 * (1.0 - t) + b.g() as f32 * t) as u8,
        (a.b() as f32 * (1.0 - t) + b.b() as f32 * t) as u8,
        (a.a() as f32 * (1.0 - t) + b.a() as f32 * t) as u8,
    )
}

fn glass_button(ui: &mut Ui, label: &str, width: f32, height: f32, enabled: bool) -> bool {
    glow_button(ui, label, label, None, width, height, BtnKind::Glass, enabled, false)
}

fn chip(ui: &mut Ui, label: &str, selected: bool, enabled: bool) -> bool {
    let font = f_semi(12.5);
    let galley = ui.painter().layout_no_wrap(label.to_string(), font, if selected { Color32::from_rgb(34, 23, 8) } else { INK });
    let size = Vec2::new(galley.size().x + 26.0, 34.0);
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, resp) = ui.allocate_exact_size(size, sense);
    let resp = if enabled { resp.on_hover_cursor(CursorIcon::PointingHand) } else { resp };
    let hover = ui.ctx().animate_bool(ui.scope_id().with(("chip", label)), enabled && resp.hovered());
    let painter = ui.painter();
    let alpha = if enabled { 255.0 } else { 120.0 };
    if selected {
        let top = Color32::from_rgba_unmultiplied(255, 228, 160, alpha as u8);
        let bot = Color32::from_rgba_unmultiplied(212, 154, 62, alpha as u8);
        painter.rect_filled(rect, CornerRadius::same(12), bot);
        painter.rect_filled(Rect::from_min_max(rect.min, Pos2::new(rect.right(), rect.top() + rect.height() * 0.55)), CornerRadius::same(12), top);
        painter.rect_stroke(rect, CornerRadius::same(12), Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 246, 214, 200)), StrokeKind::Inside);
    } else {
        let base = Color32::from_rgba_unmultiplied(24, 36, 58, (150.0 + 35.0 * hover) as u8);
        painter.rect_filled(rect, CornerRadius::same(12), base);
        painter.rect_stroke(rect, CornerRadius::same(12), Stroke::new(1.0, Color32::from_rgba_unmultiplied(220, 230, 250, (42.0 + 70.0 * hover) as u8)), StrokeKind::Inside);
    }
    let col = if selected { Color32::from_rgba_unmultiplied(34, 23, 8, alpha as u8) } else { Color32::from_rgba_unmultiplied(INK.r(), INK.g(), INK.b(), alpha as u8) };
    let g = ui.painter().layout_no_wrap(label.to_string(), f_semi(12.5), col);
    ui.painter().galley(Pos2::new(rect.left() + 13.0, rect.center().y - g.size().y * 0.5), g, col);
    if enabled && resp.hovered() { ctx_repaint(ui); }
    enabled && resp.clicked()
}

fn ctx_repaint(ui: &Ui) {
    ui.ctx().request_repaint();
}

fn toggle_switch(ui: &mut Ui, on: &mut bool) -> bool {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(56.0, 28.0), Sense::click());
    let resp = resp.on_hover_cursor(CursorIcon::PointingHand);
    let t = ui.ctx().animate_bool(resp.id.with("knob"), *on);
    let painter = ui.painter();
    let track = Color32::from_rgba_unmultiplied(
        (30.0 * (1.0 - t) + GOLD.r() as f32 * t) as u8,
        (42.0 * (1.0 - t) + GOLD.g() as f32 * t) as u8,
        (66.0 * (1.0 - t) + GOLD.b() as f32 * t) as u8,
        210,
    );
    if *on {
        painter.rect_filled(rect.expand(3.0), CornerRadius::same(17), Color32::from_rgba_unmultiplied(255, 200, 96, 34));
    }
    painter.rect_filled(rect, CornerRadius::same(14), track);
    painter.rect_stroke(rect, CornerRadius::same(14), Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 72)), StrokeKind::Inside);
    let kx = rect.left() + 14.0 + (rect.width() - 28.0) * t;
    let kc = Pos2::new(kx, rect.center().y);
    painter.circle_filled(kc + Vec2::new(0.0, 1.5), 10.0, Color32::from_black_alpha(70));
    painter.circle_filled(kc, 10.0, if *on { Color32::from_rgb(36, 25, 9) } else { Color32::from_rgb(226, 234, 248) });
    if resp.clicked() {
        *on = !*on;
        return true;
    }
    false
}

fn gold_slider(ui: &mut Ui, value: &mut i32, min: i32, max: i32, step: i32, unit: &str) -> bool {
    let avail = ui.available_width().min(360.0).max(190.0);
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(avail, 30.0), Sense::click_and_drag());
    let resp = resp.on_hover_cursor(CursorIcon::PointingHand);
    let value_w = 54.0;
    let track_rect = Rect::from_min_max(Pos2::new(rect.left(), rect.center().y - 4.0), Pos2::new(rect.right() - value_w - 8.0, rect.center().y + 4.0));
    let mut val = *value;
    if resp.clicked() || resp.dragged() {
        if let Some(pos) = resp.interact_pointer_pos() {
            let t = ((pos.x - track_rect.left()) / track_rect.width().max(1.0)).clamp(0.0, 1.0);
            let raw = min as f32 + t * (max - min) as f32;
            let stepped = ((raw / step.max(1) as f32).round() * step as f32) as i32;
            val = stepped.clamp(min, max);
        }
    }
    let changed = val != *value;
    *value = val;
    let t = ((val - min) as f32 / (max - min).max(1) as f32).clamp(0.0, 1.0);
    let p = ui.painter();
    p.rect_filled(track_rect, CornerRadius::same(4), Color32::from_rgba_unmultiplied(8, 13, 24, 210));
    let fill_rect = Rect::from_min_max(track_rect.min, Pos2::new(track_rect.left() + track_rect.width() * t, track_rect.bottom()));
    if t > 0.01 {
        p.rect_filled(fill_rect, CornerRadius::same(4), GOLD);
    }
    let knob = Pos2::new(track_rect.left() + track_rect.width() * t, track_rect.center().y);
    p.circle_filled(knob + Vec2::new(0.0, 1.5), 9.0, Color32::from_black_alpha(80));
    p.circle_filled(knob, 8.5, Color32::from_rgb(255, 235, 190));
    p.circle_stroke(knob, 8.5, Stroke::new(1.2, GOLD_DEEP));
    let txt = format!("{}{}", val, unit);
    ui.painter().text(Pos2::new(rect.right() - 2.0, rect.center().y), Align2::RIGHT_CENTER, txt, f_mono(13.0), GOLD_BRIGHT);
    changed
}

fn text_input(ui: &mut Ui, value: &mut String, hint: &str, width: f32) -> bool {
    let frame = egui::Frame::new()
        .fill(Color32::from_rgba_unmultiplied(7, 12, 22, 190))
        .corner_radius(CornerRadius::same(11))
        .stroke(Stroke::new(1.0, Color32::from_rgba_unmultiplied(220, 230, 250, 40)));
    ui.add(
        egui::TextEdit::singleline(value)
            .hint_text(RichText::new(hint).font(f_body(13.5)).color(FAINT))
            .font(f_medium(13.5))
            .text_color(INK)
            .desired_width(width)
            .margin(Margin::symmetric(12, 9))
            .frame(frame),
    )
    .changed()
}

fn hline(ui: &mut Ui, alpha: u8, pad: f32) {
    ui.add_space(pad);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 1.0), Sense::hover());
    ui.painter().rect_filled(rect, 0, Color32::from_rgba_unmultiplied(230, 205, 150, alpha));
    ui.add_space(pad);
}

fn section_label(ui: &mut Ui, text: &str, color: Color32) {
    ui.label(RichText::new(text.to_ascii_uppercase()).font(f_semi(10.5)).color(color));
}

fn big_title(ui: &mut Ui, kicker: &str, title: &str) {
    section_label(ui, kicker, GOLD);
    ui.add_space(1.0);
    ui.label(RichText::new(title).font(f_display(33.0)).color(GOLD_BRIGHT));
}

fn open_folder(path: &Path) {
    let _ = Command::new("explorer.exe").arg(path).spawn();
}

// ---------------------------------------------------------------------------------------------
// Native file/folder dialogs (real Windows common dialogs via a hidden PowerShell STA helper)
// ---------------------------------------------------------------------------------------------

fn ps_quote(s: &str) -> String {
    s.replace(['\r', '\n'], " ").replace('\'', "''")
}

fn windows_exe(rel: &str, fallback: &str) -> PathBuf {
    let base = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into());
    let p = PathBuf::from(base).join(rel);
    if p.is_file() { p } else { PathBuf::from(fallback) }
}

fn run_dialog(script: &str) -> Option<String> {
    let mut cmd = Command::new(windows_exe(r"System32\WindowsPowerShell\v1.0\powershell.exe", "powershell.exe"));
    cmd.args(["-NoProfile", "-STA", "-Command", script]);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000);
    }
    match cmd.output() {
        Ok(o) if o.status.success() => {
            let s = String::from_utf8_lossy(&o.stdout).trim().to_string();
            if s.is_empty() { None } else { Some(s) }
        }
        _ => None,
    }
}

fn pick_pkg_dialog(initial: &str, update: bool) -> Option<String> {
    let title = if update { "Select Unicorn Overlord Europe update PKG (CUSA35792 v01.05)" } else { "Select Unicorn Overlord Europe base game PKG (CUSA35792 v1.00)" };
    let initial_dir = {
        let p = PathBuf::from(initial.trim().trim_matches('"'));
        if p.is_file() { p.parent().map(|x| x.to_string_lossy().to_string()).unwrap_or_default() }
        else if p.is_dir() { p.to_string_lossy().to_string() }
        else { String::new() }
    };
    let script = format!(
        "Add-Type -AssemblyName System.Windows.Forms; $d = New-Object System.Windows.Forms.OpenFileDialog; $d.Title = '{}'; $d.Filter = 'PS4 packages (*.pkg)|*.pkg|All files (*.*)|*.*'; $d.CheckFileExists = $true; $d.Multiselect = $false; if (Test-Path -LiteralPath '{}' -PathType Container) {{ $d.InitialDirectory = '{}' }}; $r = $d.ShowDialog(); if ($r -eq [System.Windows.Forms.DialogResult]::OK) {{ [Console]::Out.Write($d.FileName) }}",
        ps_quote(title), ps_quote(&initial_dir), ps_quote(&initial_dir));
    run_dialog(&script)
}

fn pick_folder_dialog(initial: &str, title: &str) -> Option<String> {
    let initial_dir = {
        let p = PathBuf::from(initial.trim().trim_matches('"'));
        if p.is_file() { p.parent().map(|x| x.to_string_lossy().to_string()).unwrap_or_default() }
        else if p.is_dir() { p.to_string_lossy().to_string() }
        else { String::new() }
    };
    let script = format!(
        "Add-Type -AssemblyName System.Windows.Forms; $d = New-Object System.Windows.Forms.FolderBrowserDialog; $d.Description = '{}'; $d.ShowNewFolderButton = $true; if (Test-Path -LiteralPath '{}' -PathType Container) {{ $d.SelectedPath = '{}' }}; $r = $d.ShowDialog(); if ($r -eq [System.Windows.Forms.DialogResult]::OK) {{ [Console]::Out.Write($d.SelectedPath) }}",
        ps_quote(title), ps_quote(&initial_dir), ps_quote(&initial_dir));
    run_dialog(&script)
}

// ---------------------------------------------------------------------------------------------
// Application
// ---------------------------------------------------------------------------------------------

pub struct LauncherApp {
    app: Arc<App>,
    tex: Textures,
    opts: UiOptions,
    page: Page,

    game_dir_input: String,
    identity: Option<IdentityView>,
    dump_msg: Option<(String, bool)>,

    settings_saved: BTreeMap<String, String>,
    settings_edit: BTreeMap<String, String>,
    settings_msg: Option<(String, bool)>,

    base_pkg_input: String,
    update_pkg_input: String,
    output_input: String,
    output_initialized: bool,

    extract_snap: extract::ExtractState,
    extract_running: bool,
    extract_seen_state: String,
    extract_local_error: Option<String>,
    orbis_path: Option<PathBuf>,

    probe_found: bool,
    probe_label: String,
    probe_path: String,

    running: bool,
    last_exit_code: Option<i32>,

    log_source: Option<String>,
    log_lines: Vec<String>,

    toast: Option<Toast>,
    last_poll: Instant,
    last_log: Instant,
    frame_count: u32,
    screenshot_requested: bool,
    initial_scroll_applied: bool,
}

impl LauncherApp {
    pub fn new(cc: &eframe::CreationContext<'_>, app: Arc<App>, opts: UiOptions) -> Self {
        configure_fonts(&cc.egui_ctx);
        configure_style(&cc.egui_ctx);
        let tex = load_textures(&cc.egui_ctx);
        let game_dir = app.game_dir.lock().map(|g| g.clone()).unwrap_or_default();
        let identity = if game_dir.trim().is_empty() { None } else { Some(IdentityView::from_json(&app.validate_game_cached(&game_dir, true))) };
        let saved = app.settings();
        let probe = app.probe_info();
        let snap = app.extract.snapshot();
        let orbis = extract::find_orbis(&app.root);
        let log = app.current_log();
        let page = opts.page;
        LauncherApp {
            app,
            tex,
            opts,
            page,
            game_dir_input: game_dir,
            identity,
            dump_msg: None,
            settings_edit: saved.clone(),
            settings_saved: saved,
            settings_msg: None,
            base_pkg_input: String::new(),
            update_pkg_input: String::new(),
            output_input: String::new(),
            output_initialized: false,
            extract_seen_state: snap.state.clone(),
            extract_running: app_is_extracting(&snap),
            extract_snap: snap,
            extract_local_error: None,
            orbis_path: orbis,
            probe_found: json_bool(&probe, "found"),
            probe_label: json_str(&probe, "label"),
            probe_path: json_str(&probe, "path"),
            running: false,
            last_exit_code: None,
            log_source: log.0,
            log_lines: log.1,
            toast: None,
            last_poll: Instant::now() - Duration::from_secs(10),
            last_log: Instant::now() - Duration::from_secs(10),
            frame_count: 0,
            screenshot_requested: false,
            initial_scroll_applied: false,
        }
    }

    fn set_toast(&mut self, text: impl Into<String>, ok: bool) {
        self.toast = Some(Toast { text: text.into(), ok, created: Instant::now() });
    }

    fn refresh_probe(&mut self) {
        let p = self.app.probe_info();
        self.probe_found = json_bool(&p, "found");
        self.probe_label = json_str(&p, "label");
        self.probe_path = json_str(&p, "path");
    }

    fn reload_game_state(&mut self, force: bool) {
        let g = self.app.game_dir.lock().map(|g| g.clone()).unwrap_or_default();
        self.game_dir_input = g;
        self.refresh_identity(force);
        self.refresh_probe();
    }

    fn refresh_identity(&mut self, force: bool) {
        if self.game_dir_input.trim().is_empty() {
            self.identity = None;
            return;
        }
        let j = self.app.validate_game_cached(&self.game_dir_input, force);
        self.identity = Some(IdentityView::from_json(&j));
    }

    fn refresh_log(&mut self) {
        let (src, lines) = self.app.current_log();
        self.log_source = src;
        self.log_lines = lines;
    }

    fn apply_setting(&mut self, key: &str, value: &str) -> bool {
        let mut update = BTreeMap::new();
        update.insert(key.to_string(), value.to_string());
        let res = self.app.save_settings(&update);
        if json_bool(&res, "ok") {
            let cur = self.app.settings();
            self.settings_saved = cur.clone();
            self.settings_edit = cur;
            self.refresh_probe();
            self.set_toast("Setting saved.", true);
            true
        } else {
            self.set_toast("Could not save that setting.", false);
            false
        }
    }

    fn reload_settings(&mut self) {
        let cur = self.app.settings();
        self.settings_saved = cur.clone();
        self.settings_edit = cur;
        self.settings_msg = None;
    }

    fn settings_dirty(&self) -> bool {
        self.settings_edit != self.settings_saved
    }

    fn poll_backend(&mut self, ctx: &egui::Context) {
        if self.last_poll.elapsed() >= Duration::from_millis(160) {
            self.last_poll = Instant::now();
            let running = self.app.is_running();
            if running != self.running {
                self.running = running;
                if !running {
                    self.last_exit_code = *self.app.exit_code.lock().unwrap();
                    self.refresh_log();
                }
            }
            let snap = self.app.extract.snapshot();
            let ext_running = self.app.extract.is_running();
            if snap.state != self.extract_seen_state {
                self.extract_seen_state = snap.state.clone();
                if snap.state == "running" { self.extract_local_error = None; }
                match snap.state.as_str() {
                    "succeeded" => {
                        self.reload_game_state(true);
                        self.set_toast("Europe v01.05 dump extracted, merged and validated — ready to play.", true);
                    }
                    "failed" => self.set_toast(format!("Extraction failed: {}", snap.message), false),
                    "cancelled" => self.set_toast("Extraction cancelled; partial files were removed.", false),
                    _ => {}
                }
            }
            self.extract_snap = snap;
            self.extract_running = ext_running || app_is_extracting(&self.extract_snap);
            self.orbis_path = extract::find_orbis(&self.app.root);
            if !self.output_initialized && self.output_input.trim().is_empty() {
                self.output_input = extract::suggest_output_dir(&self.app.state_dir).to_string_lossy().to_string();
                self.output_initialized = true;
            }
        }
        if self.last_log.elapsed() >= Duration::from_millis(700) {
            self.last_log = Instant::now();
            if self.running || self.page == Page::Logs {
                self.refresh_log();
            }
        }
        if self.running || self.extract_running || self.toast.is_some() {
            ctx.request_repaint_after(Duration::from_millis(100));
        } else {
            ctx.request_repaint_after(Duration::from_millis(650));
        }
    }

    fn draw_sidebar(&mut self, ui: &mut Ui, rect: Rect) {
        let painter = ui.painter_at(rect);
        painter.rect_filled(rect, 0, Color32::from_rgba_unmultiplied(6, 10, 19, 185));
        // vertical warm/cool light bleed inside the glass sidebar
        paint_vgradient(&painter, Rect::from_min_max(rect.left_top(), Pos2::new(rect.right(), rect.top() + 260.0)), Color32::from_rgba_unmultiplied(88, 62, 28, 46), Color32::from_rgba_unmultiplied(88, 62, 28, 0), 20);
        painter.line_segment([Pos2::new(rect.right() - 0.5, rect.top()), Pos2::new(rect.right() - 0.5, rect.bottom())], Stroke::new(1.0, Color32::from_rgba_unmultiplied(240, 202, 122, 76)));
        painter.rect_filled(Rect::from_min_max(rect.right_top(), Pos2::new(rect.right() + 2.0, rect.bottom())), 0, Color32::from_rgba_unmultiplied(0, 0, 0, 55));

        let inner = rect.shrink2(Vec2::new(20.0, 18.0));
        ui.scope_builder(UiBuilder::new().max_rect(inner).layout(Layout::top_down(Align::Center)), |ui| {
            // Official logo
            let target_w = (inner.width() - 4.0).min(204.0);
            let target_h = target_w * self.tex.logo.size.y / self.tex.logo.size.x;
            let (lrect, _) = ui.allocate_exact_size(Vec2::new(inner.width(), target_h + 2.0), Sense::hover());
            let dst = Rect::from_center_size(lrect.center(), Vec2::new(target_w, target_h));
            egui::Image::new(&self.tex.logo.handle).fit_to_exact_size(dst.size()).paint_at(ui, dst);
            ui.add_space(0.0);
            ui.label(RichText::new("EUROPE  ·  PC PORT").font(f_semi(11.0)).color(GOLD));
            ui.label(RichText::new("CUSA35792  ·  v01.05").font(f_body(11.5)).color(FAINT));
            ui.add_space(16.0);

            ui.with_layout(Layout::top_down(Align::Min), |ui| {
                for page in [Page::Play, Page::Setup, Page::Settings, Page::Controls, Page::Logs, Page::About] {
                    let selected = self.page == page;
                    if nav_button(ui, page, selected) {
                        self.page = page;
                        if page == Page::Logs { self.last_log = Instant::now() - Duration::from_secs(5); }
                    }
                    ui.add_space(5.0);
                }
            });

            // Bottom status card
            let remaining = ui.available_height();
            if remaining > 100.0 {
                ui.add_space((remaining - 118.0).max(6.0));
            }
            ui.with_layout(Layout::top_down(Align::Min), |ui| {
                let frame = glass_frame_tight().fill(Color32::from_rgba_unmultiplied(12, 20, 35, 160)).inner_margin(Margin::symmetric(13, 11));
                frame.show(ui, |ui| {
                    ui.set_width(inner.width() - 28.0);
                    let (r_resp, p) = ui.allocate_painter(Vec2::new(ui.available_width(), 22.0), Sense::hover());
                    let r = r_resp.rect;
                    let dot_col = if self.extract_running { GOLD_BRIGHT } else if self.running { OK_GREEN } else if self.probe_found { OK_GREEN } else { DANGER };
                    status_dot(&p, Pos2::new(r.left() + 6.0, r.center().y), dot_col, true);
                    p.text(Pos2::new(r.left() + 18.0, r.center().y), Align2::LEFT_CENTER, if self.extract_running { "Extracting PKGs…" } else if self.running { "Game running" } else { "Ready to launch" }, f_semi(12.0), INK);
                    let mode = if self.settings_edit.get("renderer").map(|s| s == "shadps4").unwrap_or(false) { "shadPS4 fallback · white-dome fix" } else { "Native EU runtime · verified hooks" };
                    ui.label(RichText::new(mode).font(f_body(11.0)).color(MUTED));
                    ui.label(RichText::new(format!("Launcher v{}", LAUNCHER_VERSION)).font(f_mono(10.5)).color(FAINT));
                });
                ui.add_space(6.0);
                ui.label(RichText::new("Unofficial fan project · no game data included").font(f_body(10.5)).color(FAINT));
            });
        });
    }

    fn draw_page(&mut self, ui: &mut Ui) {
        // Only apply the CLI --scroll offset once on the first frame. Passing a scroll offset to
        // ScrollArea on every frame pins the view to that offset and swallows mouse-wheel scrolling.
        let mut area = egui::ScrollArea::vertical()
            .id_salt(("page_scroll", self.page as u8))
            .auto_shrink([false, false]);
        if !self.initial_scroll_applied {
            self.initial_scroll_applied = true;
            if self.opts.scroll > 0.0 {
                area = area.vertical_scroll_offset(self.opts.scroll);
            }
        }
        area.show(ui, |ui| {
            ui.add_space(18.0);
            ui.horizontal(|ui| {
                ui.add_space(24.0);
                ui.vertical(|ui| {
                    ui.set_width((ui.available_width() - 24.0).max(120.0));
                    match self.page {
                        Page::Play => self.page_play(ui),
                        Page::Setup => self.page_setup(ui),
                        Page::Settings => self.page_settings(ui),
                        Page::Controls => self.page_controls(ui),
                        Page::Logs => self.page_logs(ui),
                        Page::About => self.page_about(ui),
                    }
                });
            });
            ui.add_space(26.0);
        });
    }

    // =========================================================================================
    // PLAY PAGE
    // =========================================================================================
    fn page_play(&mut self, ui: &mut Ui) {
        let running = self.running;
        let extracting = self.extract_running;
        let identity_ok = self.identity.as_ref().map(|i| i.ok).unwrap_or(false);
        let renderer_shad = self.settings_edit.get("renderer").map(|s| s == "shadps4").unwrap_or(false);

        // Header
        ui.horizontal(|ui| {
            ui.vertical(|ui| big_title(ui, "CUSA35792  ·  EUROPE", "Command Center"));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if extracting {
                    pill(ui, "EXTRACTING PKGS", GOLD_BRIGHT, Color32::from_rgba_unmultiplied(80, 58, 18, 170));
                } else if running {
                    pill(ui, "GAME RUNNING", OK_GREEN, Color32::from_rgba_unmultiplied(20, 62, 44, 180));
                } else if identity_ok {
                    pill(ui, "READY TO LAUNCH", OK_GREEN, Color32::from_rgba_unmultiplied(20, 62, 44, 180));
                } else {
                    pill(ui, "DUMP NEEDED", GOLD, Color32::from_rgba_unmultiplied(64, 46, 16, 180));
                }
            });
        });
        ui.add_space(12.0);

        // Hero card with game art and the big launch button
        let avail = ui.available_width();
        let hero_h = 238.0;
        let (hero_rect, _) = ui.allocate_exact_size(Vec2::new(avail, hero_h), Sense::hover());
        let p = ui.painter_at(hero_rect);
        p.rect_filled(hero_rect, CornerRadius::same(22), Color32::from_rgba_unmultiplied(12, 19, 34, 220));
        // Right-hand official key art inside the rounded card
        let art_w = (avail * 0.50).clamp(300.0, 640.0);
        let art_rect = Rect::from_min_max(Pos2::new(hero_rect.right() - art_w, hero_rect.top() + 5.0), Pos2::new(hero_rect.right() - 5.0, hero_rect.bottom() - 5.0));
        egui::Image::new(&self.tex.hero_castle.handle)
            .fit_to_exact_size(art_rect.size())
            .corner_radius(CornerRadius::same(18))
            .tint(Color32::from_rgba_unmultiplied(255, 255, 255, 235))
            .paint_at(ui, art_rect);
        // Blend the art into the dark left panel
        let blend = Rect::from_min_max(Pos2::new(art_rect.left(), art_rect.top() + 16.0), Pos2::new(art_rect.left() + 150.0, art_rect.bottom() - 16.0));
        paint_hgradient(&p, blend, Color32::from_rgba_unmultiplied(12, 19, 34, 245), Color32::from_rgba_unmultiplied(12, 19, 34, 0), 26);
        p.rect_stroke(hero_rect, CornerRadius::same(22), Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 44)), StrokeKind::Inside);
        p.rect_stroke(hero_rect.shrink(1.0), CornerRadius::same(21), Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 14)), StrokeKind::Inside);

        let left_rect = Rect::from_min_max(Pos2::new(hero_rect.left() + 26.0, hero_rect.top() + 20.0), Pos2::new(art_rect.left() - 16.0, hero_rect.bottom() - 18.0));
        let mut launch_clicked = false;
        let mut stop_clicked = false;
        let mut go_setup = false;
        ui.scope_builder(UiBuilder::new().max_rect(left_rect).layout(Layout::top_down(Align::Min)), |ui| {
            section_label(ui, "A tactical fantasy epic  ·  VanillaWare", GOLD);
            ui.label(RichText::new("Unicorn Overlord").font(f_display(36.0)).color(GOLD_BRIGHT));
            ui.label(RichText::new("Europe edition  ·  CUSA35792  ·  v01.05  ·  Native PC port").font(f_medium(13.0)).color(MUTED));
            ui.add_space(8.0);
            if let Some(id) = &self.identity {
                if id.ok {
                    ui.horizontal(|ui| {
                        let (r_resp, p) = ui.allocate_painter(Vec2::new(14.0, 16.0), Sense::hover());
                        let r = r_resp.rect;
                        status_dot(&p, r.center(), OK_GREEN, true);
                        ui.label(RichText::new("Verified Europe dump loaded").font(f_semi(12.5)).color(OK_GREEN));
                    });
                } else {
                    ui.label(RichText::new("The selected folder is not the verified Europe v01.05 dump.").font(f_semi(12.5)).color(DANGER));
                }
            } else {
                ui.label(RichText::new("Choose or extract your Europe dump to enable launching.").font(f_medium(12.5)).color(GOLD));
            }
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                let launch_enabled = identity_ok && !running && !extracting;
                let label = if running { "GAME IS RUNNING" } else if extracting { "EXTRACTING PKGS…" } else { "LAUNCH GAME" };
                if glow_button(ui, "launch", label, Some(if renderer_shad { "shadPS4 fallback · white-dome fix" } else { "Native EU runtime · verified hooks" }), 286.0, 72.0, BtnKind::Gold, launch_enabled, true) {
                    launch_clicked = true;
                }
                if glow_button(ui, "stop", "STOP", None, 112.0, 72.0, BtnKind::Danger, running, false) {
                    stop_clicked = true;
                }
                if !identity_ok && !extracting {
                    if glow_button(ui, "hero_setup", "EXTRACT FROM PKG", None, 176.0, 72.0, BtnKind::Glass, true, false) {
                        go_setup = true;
                    }
                }
            });
        });
        if launch_clicked { self.do_launch(); }
        if stop_clicked { self.do_stop(); }
        if go_setup { self.page = Page::Setup; }

        ui.add_space(16.0);

        // Game build + quick runtime settings
        let gap = 16.0;
        let col_w = ((avail - gap) * 0.5).max(200.0);
        ui.horizontal_top(|ui| {
            ui.allocate_ui_with_layout(Vec2::new(col_w, 0.0), Layout::top_down(Align::Min), |ui| {
                self.play_build_card(ui);
            });
            ui.add_space(gap);
            ui.allocate_ui_with_layout(Vec2::new((avail - col_w - gap).max(200.0), 0.0), Layout::top_down(Align::Min), |ui| {
                self.play_runtime_card(ui);
            });
        });

        ui.add_space(16.0);
        // Gallery strip with official screenshots
        glass_card(ui, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    section_label(ui, "The continent of Fevrith", GOLD);
                    ui.label(RichText::new("A world worth liberating").font(f_display_regular(22.0)).color(INK));
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(RichText::new("Official art · ATLUS / VanillaWare").font(f_body(11.0)).color(FAINT));
                });
            });
            ui.add_space(10.0);
            let inner_w = ui.available_width();
            let tile_gap = 12.0;
            let tile_w = ((inner_w - tile_gap * 2.0) / 3.0).max(120.0);
            let tile_h = (tile_w * 9.0 / 16.0).clamp(110.0, 190.0);
            let tiles: [(&Tex, &str, &str); 3] = [
                (&self.tex.story, "Story & alliances", "Every choice shapes the rebellion"),
                (&self.tex.world, "Explore the world", "Travel a hand-painted continent"),
                (&self.tex.battle, "Tactical battles", "Command your army in real time"),
            ];
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = tile_gap;
                for (tex, title, sub) in tiles {
                    ui.vertical(|ui| {
                        ui.set_width(tile_w);
                        let (rect, _) = ui.allocate_exact_size(Vec2::new(tile_w, tile_h), Sense::hover());
                        egui::Image::new(&tex.handle).fit_to_exact_size(rect.size()).corner_radius(CornerRadius::same(14)).paint_at(ui, rect);
                        ui.painter().rect_stroke(rect, CornerRadius::same(14), Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 44)), StrokeKind::Inside);
                        ui.add_space(3.0);
                        ui.label(RichText::new(title).font(f_semi(13.0)).color(INK));
                        ui.label(RichText::new(sub).font(f_body(11.5)).color(FAINT));
                    });
                }
            });
        });
    }

    fn play_build_card(&mut self, ui: &mut Ui) {
        let mut validate_clicked = false;
        let mut use_clicked = false;
        let mut browse_clicked = false;
        glass_card(ui, |ui| {
            section_label(ui, "STEP 1  ·  GAME BUILD", GOLD);
            ui.label(RichText::new("Your Europe dump").font(f_display_regular(22.0)).color(INK));
            ui.add_space(2.0);
            ui.label(RichText::new("Point to an extracted, merged CUSA35792 v01.05 folder, or install from your PKG files.").font(f_body(12.0)).color(FAINT));
            ui.add_space(6.0);
            let avail = ui.available_width();
            let w_browse = 88.0;
            ui.horizontal(|ui| {
                let field_w = (avail - w_browse - 24.0).max(100.0);
                text_input(ui, &mut self.game_dir_input, "Folder containing eboot.bin, sce_mod…", field_w);
                if glass_button(ui, "Browse…", w_browse, 36.0, true) {
                    browse_clicked = true;
                }
            });
            ui.add_space(2.0);
            ui.horizontal(|ui| {
                if glass_button(ui, "VALIDATE FOLDER", 156.0, 38.0, true) { validate_clicked = true; }
                if glow_button(ui, "use_folder", "USE THIS FOLDER", None, 176.0, 38.0, BtnKind::Glass, true, false) { use_clicked = true; }
            });
            if let Some((msg, ok)) = &self.dump_msg {
                ui.add_space(4.0);
                ui.label(RichText::new(msg).font(f_medium(12.0)).color(if *ok { OK_GREEN } else { DANGER }));
            }
            if let Some(id) = self.identity.clone() {
                ui.add_space(4.0);
                hline(ui, 26, 6.0);
                if id.ok {
                    ui.horizontal(|ui| {
                        let (r_resp, p) = ui.allocate_painter(Vec2::new(14.0, 16.0), Sense::hover());
                        let r = r_resp.rect;
                        status_dot(&p, r.center(), OK_GREEN, true);
                        ui.label(RichText::new("Verified Europe build").font(f_semi(12.5)).color(OK_GREEN));
                        ui.label(RichText::new(format!("· {} v{}", id.title_id, if id.app_ver.is_empty() { "?".into() } else { id.app_ver.clone() })).font(f_medium(12.0)).color(MUTED));
                    });
                    ui.add_space(2.0);
                    let mut meta = Vec::new();
                    meta.push(("Region", if id.region.is_empty() { "—".into() } else { id.region.clone() }));
                    meta.push(("Content ID", id.content_id.clone()));
                    meta.push(("SFO version", id.sfo_version.clone()));
                    if id.eboot_bytes > 0 { meta.push(("eboot.bin", format!("{} bytes", id.eboot_bytes))); }
                    for (k, v) in meta {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(k).font(f_body(11.0)).color(FAINT));
                            ui.label(RichText::new(v).font(f_mono(10.8)).color(MUTED));
                        });
                    }
                    if !id.eboot_sha256.is_empty() {
                        ui.label(RichText::new(format!("SHA-256  {}", id.eboot_sha256)).font(f_mono(10.2)).color(FAINT));
                    }
                } else {
                    ui.label(RichText::new("This folder cannot be used:").font(f_semi(12.0)).color(DANGER));
                    for l in id.lines.iter().take(3) {
                        ui.label(RichText::new(l).font(f_body(11.5)).color(Color32::from_rgb(255, 192, 182)));
                    }
                }
            }
        });
        if browse_clicked {
            if let Some(p) = pick_folder_dialog(&self.game_dir_input, "Select Unicorn Overlord Europe (CUSA35792 v01.05) dump folder") {
                self.game_dir_input = p;
                self.dump_msg = None;
            }
        }
        if validate_clicked {
            self.refresh_identity(true);
            let ok = self.identity.as_ref().map(|i| i.ok).unwrap_or(false);
            self.dump_msg = Some((if ok { "Folder matches the verified Europe CUSA35792 v01.05 build.".into() } else { "Folder is not the verified Europe CUSA35792 v01.05 build.".into() }, ok));
        }
        if use_clicked {
            let ident = self.app.set_game_dir(&self.game_dir_input);
            self.identity = Some(IdentityView::from_json(&ident));
            let ok = self.identity.as_ref().map(|i| i.ok).unwrap_or(false);
            self.dump_msg = Some((if ok { "Dump saved. You can launch the game now.".into() } else { "Folder saved, but validation failed.".into() }, ok));
            if ok { self.set_toast("Game folder saved and verified.", true); }
        }
    }

    fn play_runtime_card(&mut self, ui: &mut Ui) {
        let mut change: Option<(&str, String)> = None;
        glass_card(ui, |ui| {
            section_label(ui, "RUNTIME  ·  QUICK SETTINGS", GOLD);
            ui.label(RichText::new("Rendering & performance").font(f_display_regular(22.0)).color(INK));
            ui.add_space(4.0);
            ui.label(RichText::new("Renderer").font(f_medium(12.0)).color(FAINT));
            ui.horizontal_wrapped(|ui| {
                let cur = self.settings_edit.get("renderer").cloned().unwrap_or_else(|| "native".into());
                if chip(ui, "Native EU", cur == "native", true) { change = Some(("renderer", "native".into())); }
                if chip(ui, "shadPS4 fallback", cur == "shadps4", true) { change = Some(("renderer", "shadps4".into())); }
            });
            ui.add_space(4.0);
            let is_shad = self.settings_edit.get("renderer").map(|s| s == "shadps4").unwrap_or(false);
            if is_shad {
                ui.label(RichText::new("Window size").font(f_medium(12.0)).color(FAINT));
                ui.horizontal_wrapped(|ui| {
                    let cur = self.settings_edit.get("window_size").cloned().unwrap_or_else(|| "auto".into());
                    for (val, label) in [("auto", "Fit screen"), ("720p", "720p"), ("900p", "900p"), ("1080p", "1080p"), ("1440p", "1440p"), ("4K", "4K")] {
                        if chip(ui, label, cur == val, true) { change = Some(("window_size", val.to_string())); }
                    }
                });
            } else {
                ui.label(RichText::new("Render resolution").font(f_medium(12.0)).color(FAINT));
                ui.horizontal_wrapped(|ui| {
                    let cur = self.settings_edit.get("render_resolution").cloned().unwrap_or_else(|| "720p".into());
                    for (val, label) in [("native", "1080p Native"), ("720p", "720p"), ("900p", "900p"), ("1800p", "1800p"), ("4K", "4K")] {
                        if chip(ui, label, cur == val, true) { change = Some(("render_resolution", val.to_string())); }
                    }
                });
            }
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                // FSR1 toggle
                let mut fsr = self.settings_edit.get("fsr1").map(|v| v == "1").unwrap_or(false);
                ui.label(RichText::new("FSR 1").font(f_medium(12.5)).color(MUTED));
                if toggle_switch(ui, &mut fsr) { change = Some(("fsr1", if fsr { "1".into() } else { "0".into() })); }
                ui.add_space(8.0);
                let mut rcas = self.settings_edit.get("rcas").map(|v| v == "1").unwrap_or(true);
                ui.label(RichText::new("RCAS sharpen").font(f_medium(12.5)).color(MUTED));
                if toggle_switch(ui, &mut rcas) { change = Some(("rcas", if rcas { "1".into() } else { "0".into() })); }
            });
            ui.add_space(4.0);
            let probe_ok = self.probe_found;
            ui.horizontal(|ui| {
                let (r_resp, p) = ui.allocate_painter(Vec2::new(14.0, 16.0), Sense::hover());
                let r = r_resp.rect;
                status_dot(&p, r.center(), if probe_ok { OK_GREEN } else { DANGER }, probe_ok);
                ui.label(RichText::new(if probe_ok { "Runtime executable detected" } else { "Runtime executable missing" }).font(f_semi(12.0)).color(if probe_ok { OK_GREEN } else { DANGER }));
            });
            ui.label(RichText::new(shorten_middle(&self.probe_path, 64)).font(f_mono(10.4)).color(FAINT)).on_hover_text(&self.probe_path);
            ui.add_space(2.0);
            ui.horizontal(|ui| {
                if glow_button(ui, "open_settings", "ALL SETTINGS", None, 144.0, 36.0, BtnKind::Ghost, true, false) {
                    self.page = Page::Settings;
                }
                if glow_button(ui, "open_setup", "EXTRACT PKGs", None, 144.0, 36.0, BtnKind::Ghost, true, false) {
                    self.page = Page::Setup;
                }
            });
        });
        if let Some((k, v)) = change {
            if self.apply_setting(k, &v) {
                // Renderer changes affect the probe label immediately.
                if k == "renderer" { self.refresh_probe(); }
            }
        }
    }

    // =========================================================================================
    // SETUP / PKG EXTRACTION PAGE
    // =========================================================================================
    fn page_setup(&mut self, ui: &mut Ui) {
        let extracting = self.extract_running;
        let state = self.extract_snap.state.clone();

        ui.horizontal(|ui| {
            ui.vertical(|ui| big_title(ui, "INSTALL  ·  FROM YOUR OWN PACKAGES", "Build the Europe dump"));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if !self.orbis_path.is_some() {
                    pill(ui, "ORBIS CLI MISSING", DANGER, Color32::from_rgba_unmultiplied(70, 20, 24, 180));
                } else {
                    pill(ui, "ABOUT 9 GB FREE NEEDED", GOLD, Color32::from_rgba_unmultiplied(64, 46, 16, 180));
                }
            });
        });
        ui.add_space(6.0);
        ui.label(RichText::new("Choose your own original Unicorn Overlord Europe base game v1.00 PKG and update v1.05 PKG. The bundled Orbis CLI extracts the base, merges the update into one folder, validates it against the verified CUSA35792 v01.05 build, and selects it automatically.").font(f_body(13.5)).color(MUTED));
        ui.add_space(14.0);

        // Base + update package cards
        let avail = ui.available_width();
        let gap = 16.0;
        let col_w = ((avail - gap) * 0.5).max(200.0);
        let mut browse_base = false;
        let mut browse_update = false;
        let mut clear_base = false;
        let mut clear_update = false;
        ui.horizontal_top(|ui| {
            ui.allocate_ui_with_layout(Vec2::new(col_w, 0.0), Layout::top_down(Align::Min), |ui| {
                glass_card(ui, |ui| {
                    section_label(ui, "01  ·  BASE GAME PKG  ·  v1.00", GOLD);
                    ui.label(RichText::new("Unicorn Overlord — Europe").font(f_display_regular(21.0)).color(INK));
                    ui.add_space(4.0);
                    if self.base_pkg_input.trim().is_empty() {
                        ui.label(RichText::new("No base package selected yet.").font(f_medium(12.5)).color(FAINT));
                    } else {
                        let p = PathBuf::from(&self.base_pkg_input);
                        let name = p.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| self.base_pkg_input.clone());
                        let size = std::fs::metadata(&p).map(|m| format!("{:.2} GB", m.len() as f64 / 1_073_741_824.0)).unwrap_or_default();
                        ui.label(RichText::new(name).font(f_semi(14.0)).color(GOLD_BRIGHT));
                        ui.label(RichText::new(format!("{}  ·  {}", shorten_middle(&self.base_pkg_input, 56), size)).font(f_body(11.0)).color(FAINT)).on_hover_text(&self.base_pkg_input);
                    }
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if glow_button(ui, "browse_base", if self.base_pkg_input.is_empty() { "BROWSE BASE PKG" } else { "CHANGE BASE PKG" }, None, 210.0, 46.0, BtnKind::Gold, !extracting, false) { browse_base = true; }
                        if !self.base_pkg_input.is_empty() && glow_button(ui, "clear_base", "CLEAR", None, 86.0, 46.0, BtnKind::Ghost, !extracting, false) { clear_base = true; }
                    });
                });
            });
            ui.add_space(gap);
            ui.allocate_ui_with_layout(Vec2::new((avail - col_w - gap).max(200.0), 0.0), Layout::top_down(Align::Min), |ui| {
                glass_card(ui, |ui| {
                    section_label(ui, "02  ·  UPDATE PKG  ·  v1.05", GOLD);
                    ui.label(RichText::new("Matching Europe update").font(f_display_regular(21.0)).color(INK));
                    ui.add_space(4.0);
                    if self.update_pkg_input.trim().is_empty() {
                        ui.label(RichText::new("No update package selected yet.").font(f_medium(12.5)).color(FAINT));
                    } else {
                        let p = PathBuf::from(&self.update_pkg_input);
                        let name = p.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| self.update_pkg_input.clone());
                        let size = std::fs::metadata(&p).map(|m| format!("{:.2} GB", m.len() as f64 / 1_073_741_824.0)).unwrap_or_default();
                        ui.label(RichText::new(name).font(f_semi(14.0)).color(GOLD_BRIGHT));
                        ui.label(RichText::new(format!("{}  ·  {}", shorten_middle(&self.update_pkg_input, 56), size)).font(f_body(11.0)).color(FAINT)).on_hover_text(&self.update_pkg_input);
                    }
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if glow_button(ui, "browse_update", if self.update_pkg_input.is_empty() { "BROWSE UPDATE PKG" } else { "CHANGE UPDATE PKG" }, None, 210.0, 46.0, BtnKind::Gold, !extracting, false) { browse_update = true; }
                        if !self.update_pkg_input.is_empty() && glow_button(ui, "clear_update", "CLEAR", None, 86.0, 46.0, BtnKind::Ghost, !extracting, false) { clear_update = true; }
                    });
                });
            });
        });
        if browse_base {
            if let Some(p) = pick_pkg_dialog(&self.base_pkg_input, false) { self.base_pkg_input = p; self.extract_local_error = None; }
        }
        if browse_update {
            if let Some(p) = pick_pkg_dialog(&self.update_pkg_input, true) { self.update_pkg_input = p; self.extract_local_error = None; }
        }
        if clear_base { self.base_pkg_input.clear(); self.extract_local_error = None; }
        if clear_update { self.update_pkg_input.clear(); self.extract_local_error = None; }
        ui.add_space(14.0);

        // Output folder + action
        let mut browse_output = false;
        let mut extract_clicked = false;
        let mut cancel_clicked = false;
        let mut go_play = false;
        glass_card(ui, |ui| {
            section_label(ui, "03  ·  OUTPUT DUMP FOLDER", GOLD);
            ui.add_space(4.0);
            let avail = ui.available_width();
            let btn_w = 100.0;
            ui.horizontal(|ui| {
                text_input(ui, &mut self.output_input, "Folder where the merged Europe dump will be written", (avail - btn_w - 24.0).max(120.0));
                if glass_button(ui, "Browse…", btn_w, 36.0, !extracting) { browse_output = true; }
            });
            ui.label(RichText::new("Default: <launcher data>\\game\\CUSA35792-base. The folder must be new or empty. The base is extracted first (~7 GB), then the update is merged in place and verified.").font(f_body(11.5)).color(FAINT));
            ui.add_space(8.0);

            let orbis_found = self.orbis_path.is_some();
            let can_extract = !extracting && orbis_found;
            ui.horizontal(|ui| {
                if glow_button(ui, "extract", if extracting { "EXTRACTING…" } else { "EXTRACT & MERGE PKGs" }, Some(if extracting { "Orbis is working — see the live log below" } else { "Base v1.00 + update v1.05 → validated v01.05 dump" }), 350.0, 70.0, BtnKind::Crimson, can_extract && !self.base_pkg_input.trim().is_empty() && !self.update_pkg_input.trim().is_empty(), false) {
                    extract_clicked = true;
                }
                if glow_button(ui, "cancel_extract", "CANCEL", None, 118.0, 70.0, BtnKind::Danger, extracting, false) {
                    cancel_clicked = true;
                }
                ui.add_space(8.0);
                ui.vertical(|ui| {
                    ui.add_space(6.0);
                    section_label(ui, if extracting { "WORKING" } else if state == "succeeded" { "READY" } else if state == "failed" { "FAILED" } else if state == "cancelled" { "CANCELLED" } else { "STATUS" }, if state == "succeeded" { OK_GREEN } else if state == "failed" { DANGER } else { GOLD });
                    let status = if extracting {
                        format!("{} — {}", if self.extract_snap.phase.is_empty() { "Preparing" } else { &self.extract_snap.phase }, self.extract_snap.message)
                    } else if state == "succeeded" {
                        "Extracted, merged and validated. The dump is selected as your game folder.".into()
                    } else if state == "failed" {
                        self.extract_snap.message.clone()
                    } else if state == "cancelled" {
                        "Extraction cancelled. Partial output was removed.".into()
                    } else if let Some(err) = &self.extract_local_error {
                        err.clone()
                    } else if !orbis_found {
                        "Orbis CLI not found (expected third_party\\orbis\\orbis.exe or tools\\orbis\\orbis.exe).".into()
                    } else if self.base_pkg_input.is_empty() || self.update_pkg_input.is_empty() {
                        "Choose both PKG files to enable extraction.".into()
                    } else {
                        "Ready to extract. This can take a few minutes.".into()
                    };
                    ui.label(RichText::new(status).font(f_medium(13.0)).color(if state == "failed" || (state != "running" && self.extract_local_error.is_some()) { DANGER } else if state == "succeeded" { OK_GREEN } else { MUTED }));
                });
            });

            if extracting || state == "succeeded" || state == "failed" {
                ui.add_space(10.0);
                let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 8.0), Sense::hover());
                let p = ui.painter();
                p.rect_filled(rect, CornerRadius::same(4), Color32::from_rgba_unmultiplied(6, 10, 18, 200));
                if extracting {
                    let t = (ui.input(|i| i.time) as f32 * 0.45) % 1.0;
                    let seg_w = rect.width() * 0.32;
                    let x0 = rect.left() + (rect.width() + seg_w) * t - seg_w;
                    let x1 = (x0 + seg_w).min(rect.right());
                    let x0c = x0.max(rect.left());
                    if x1 > x0c {
                        let fill = Rect::from_min_max(Pos2::new(x0c, rect.top()), Pos2::new(x1, rect.bottom()));
                        paint_hgradient(p, fill, Color32::from_rgb(150, 96, 32), Color32::from_rgb(255, 232, 170), 24);
                    }
                } else {
                    let frac = if state == "succeeded" { 1.0 } else { 0.0 };
                    if frac > 0.0 { p.rect_filled(rect, CornerRadius::same(4), OK_GREEN); }
                }
            }
            if state == "succeeded" && !extracting {
                ui.add_space(10.0);
                if glow_button(ui, "go_play", "GO TO PLAY", None, 200.0, 48.0, BtnKind::Gold, true, true) { go_play = true; }
            }

            ui.add_space(10.0);
            ui.horizontal(|ui| {
                section_label(ui, "LIVE EXTRACTION LOG", GOLD);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if !self.extract_snap.log_path.is_empty() {
                        let p = PathBuf::from(&self.extract_snap.log_path);
                        if glass_button(ui, "Open log folder", 142.0, 30.0, true) {
                            if let Some(dir) = p.parent() { open_folder(dir); }
                        }
                        ui.label(RichText::new(shorten_middle(&self.extract_snap.log_path, 46)).font(f_mono(10.0)).color(FAINT));
                    }
                });
            });
            let log_h = 178.0;
            egui::Frame::new().fill(Color32::from_rgba_unmultiplied(5, 9, 17, 200)).corner_radius(CornerRadius::same(12)).stroke(Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 24))).inner_margin(Margin::symmetric(12, 10)).show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.set_min_height(log_h);
                egui::ScrollArea::vertical().id_salt("extract_log_scroll").stick_to_bottom(true).max_height(log_h).show(ui, |ui| {
                    if self.extract_snap.log_lines.is_empty() {
                        ui.label(RichText::new("Orbis output will appear here while extracting and merging.").font(f_body(12.0)).color(FAINT));
                    } else {
                        for line in &self.extract_snap.log_lines {
                            ui.label(RichText::new(line).font(f_mono(11.0)).color(Color32::from_rgb(204, 216, 236)));
                        }
                    }
                });
            });
        });
        if browse_output {
            if let Some(p) = pick_folder_dialog(&self.output_input, "Select output folder for the extracted Europe dump") {
                self.output_input = p;
                self.output_initialized = true;
            }
        }
        if extract_clicked {
            match self.app.begin_extract(&self.base_pkg_input, &self.update_pkg_input, &self.output_input) {
                res if json_bool(&res, "ok") => {
                    self.extract_seen_state = "running".into();
                    self.extract_running = true;
                    self.extract_local_error = None;
                    self.output_initialized = true;
                    if let Some(path) = res.get("extract").and_then(|e| e.get("output_dir")).and_then(|v| v.as_str()) {
                        self.output_input = path.to_string();
                    }
                    self.set_toast("Extraction started. Orbis is reading your packages…", true);
                    self.last_poll = Instant::now() - Duration::from_secs(5);
                }
                res => {
                    let msg = json_str(&res, "error");
                    let shown = if msg.is_empty() { "Extraction could not start.".to_string() } else { msg };
                    self.extract_local_error = Some(shown.clone());
                    self.set_toast(shown, false);
                }
            }
        }
        if cancel_clicked {
            let res = self.app.cancel_extract();
            if json_bool(&res, "ok") {
                self.set_toast("Cancelling extraction…", true);
            } else {
                self.set_toast(json_str(&res, "error"), false);
            }
        }
        if go_play { self.page = Page::Play; }
    }

    // =========================================================================================
    // SETTINGS PAGE
    // =========================================================================================
    fn page_settings(&mut self, ui: &mut Ui) {
        let mut save_clicked = false;
        let mut reset_clicked = false;
        let dirty = self.settings_dirty();
        ui.horizontal(|ui| {
            ui.vertical(|ui| big_title(ui, "RUNTIME  ·  VW.INI", "Settings"));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if glow_button(ui, "save_settings", "SAVE SETTINGS", None, 178.0, 48.0, BtnKind::Gold, dirty, false) { save_clicked = true; }
                if glow_button(ui, "reset_settings", "RESET DEFAULTS", None, 170.0, 48.0, BtnKind::Glass, true, false) { reset_clicked = true; }
            });
        });
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new("Live options apply on the next frame; restart options are read at the next launch.").font(f_body(12.5)).color(FAINT));
            if dirty { pill(ui, "UNSAVED CHANGES", GOLD_BRIGHT, Color32::from_rgba_unmultiplied(80, 58, 18, 170)); }
        });
        if let Some((msg, ok)) = &self.settings_msg {
            ui.label(RichText::new(msg).font(f_medium(12.5)).color(if *ok { OK_GREEN } else { DANGER }));
        }
        ui.add_space(10.0);

        let schema = app::schema();
        let groups: [(&str, &str); 4] = [("display", "Display"), ("upscaling", "Upscaling"), ("controls", "Controls"), ("advanced", "Advanced")];
        let avail = ui.available_width();
        let gap = 16.0;
        let col_w = ((avail - gap) * 0.5).max(220.0);
        let left_groups = ["display", "upscaling"];
        let right_groups = ["controls", "advanced"];
        ui.horizontal_top(|ui| {
            ui.allocate_ui_with_layout(Vec2::new(col_w, 0.0), Layout::top_down(Align::Min), |ui| {
                for (g, title) in groups.iter().take(2) {
                    self.settings_group(ui, &schema, g, title, &left_groups);
                    ui.add_space(14.0);
                }
            });
            ui.add_space(gap);
            ui.allocate_ui_with_layout(Vec2::new((avail - col_w - gap).max(220.0), 0.0), Layout::top_down(Align::Min), |ui| {
                for (g, title) in groups.iter().skip(2) {
                    self.settings_group(ui, &schema, g, title, &right_groups);
                    ui.add_space(14.0);
                }
            });
        });

        if save_clicked {
            if !self.settings_dirty() {
                self.settings_msg = Some(("No changes to save.".into(), true));
            } else {
                let mut updates = BTreeMap::new();
                for (k, v) in &self.settings_edit {
                    if self.settings_saved.get(k) != Some(v) {
                        updates.insert(k.clone(), v.clone());
                    }
                }
                let res = self.app.save_settings(&updates);
                if json_bool(&res, "ok") {
                    self.reload_settings();
                    self.refresh_probe();
                    self.settings_msg = Some(("Saved to vw.ini. Live settings apply now; restart options at next launch.".into(), true));
                    self.set_toast("Settings saved to vw.ini.", true);
                } else {
                    let mut details = Vec::new();
                    if let Some(Json::Obj(errs)) = res.get("errors") {
                        for (k, v) in errs {
                            if let Some(s) = v.as_str() { details.push(format!("{}: {}", k, s)); }
                        }
                    }
                    self.settings_msg = Some((format!("Could not save: {}", if details.is_empty() { "unknown error".into() } else { details.join("; ") }), false));
                }
            }
        }
        if reset_clicked {
            let res = self.app.reset_settings();
            if json_bool(&res, "ok") {
                self.reload_settings();
                self.refresh_probe();
                self.settings_msg = Some(("Settings reset to defaults and saved to vw.ini.".into(), true));
                self.set_toast("Settings reset to defaults.", true);
            } else {
                self.settings_msg = Some(("Could not reset settings.".into(), false));
            }
        }
    }

    fn settings_group(&mut self, ui: &mut Ui, schema: &[app::Setting], group: &str, title: &str, _groups: &[&str]) {
        let items: Vec<&app::Setting> = schema.iter().filter(|s| s.group == group).collect();
        if items.is_empty() { return; }
        glass_card(ui, |ui| {
            ui.horizontal(|ui| {
                let (r_resp, p) = ui.allocate_painter(Vec2::new(12.0, 20.0), Sense::hover());
                let r = r_resp.rect;
                p.add(egui::Shape::convex_polygon(vec![
                    Pos2::new(r.center().x, r.center().y - 5.0),
                    Pos2::new(r.center().x + 5.0, r.center().y),
                    Pos2::new(r.center().x, r.center().y + 5.0),
                    Pos2::new(r.center().x - 5.0, r.center().y),
                ], GOLD, Stroke::NONE));
                ui.label(RichText::new(title).font(f_display_regular(21.0)).color(GOLD_BRIGHT));
            });
            ui.add_space(2.0);
            for (idx, s) in items.iter().enumerate() {
                if idx > 0 { hline(ui, 20, 7.0); }
                let mut val = self.settings_edit.get(s.key).cloned().unwrap_or_else(|| s.default.to_string());
                let mut changed = false;
                ui.horizontal(|ui| {
                    ui.label(RichText::new(s.label).font(f_semi(13.5)).color(INK));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        pill(ui, if s.live { "LIVE" } else { "RESTART" }, if s.live { OK_GREEN } else { GOLD }, Color32::from_rgba_unmultiplied(18, 28, 44, 170));
                    });
                });
                ui.label(RichText::new(s.help).font(f_body(11.6)).color(FAINT));
                ui.add_space(4.0);
                match s.kind {
                    "bool" => {
                        let mut on = val == "1";
                        if toggle_switch(ui, &mut on) {
                            val = if on { "1".into() } else { "0".into() };
                            changed = true;
                        }
                    }
                    "range" => {
                        let mut n = val.parse::<i32>().unwrap_or(s.min);
                        let old = n;
                        gold_slider(ui, &mut n, s.min, s.max, 1, s.unit);
                        if n != old { val = n.to_string(); changed = true; }
                    }
                    "choice" => {
                        ui.horizontal_wrapped(|ui| {
                            for (opt_v, opt_label) in s.options {
                                let selected = val == *opt_v;
                                if chip(ui, opt_label, selected, true) {
                                    if val != *opt_v { val = (*opt_v).to_string(); changed = true; }
                                }
                            }
                        });
                    }
                    _ => {}
                }
                if changed {
                    self.settings_edit.insert(s.key.to_string(), val);
                }
            }
        });
    }

    // =========================================================================================
    // CONTROLS PAGE
    // =========================================================================================
    fn page_controls(&mut self, ui: &mut Ui) {
        big_title(ui, "INPUT  ·  KEYBOARD, MOUSE & GAMEPADS", "Controls");
        ui.add_space(4.0);
        ui.label(RichText::new("Play with keyboard and mouse, an Xbox controller, or a DualShock 4. Prompts follow the last active device; press F1 in game for the keyboard legend, or Insert / R3+L2 for the runtime overlay.").font(f_body(13.0)).color(MUTED));
        ui.add_space(12.0);
        let avail = ui.available_width();
        let gap = 16.0;
        let col_w = ((avail - gap) * 0.5).max(220.0);
        ui.horizontal_top(|ui| {
            ui.allocate_ui_with_layout(Vec2::new(col_w, 0.0), Layout::top_down(Align::Min), |ui| {
                glass_card(ui, |ui| {
                    section_label(ui, "KEYBOARD & MOUSE DEFAULTS", GOLD);
                    ui.label(RichText::new("PC controls").font(f_display_regular(22.0)).color(INK));
                    ui.add_space(6.0);
                    for (action, keys) in app::KEYBOARD_DEFAULTS {
                        control_row(ui, action, keys);
                    }
                });
            });
            ui.add_space(gap);
            ui.allocate_ui_with_layout(Vec2::new((avail - col_w - gap).max(220.0), 0.0), Layout::top_down(Align::Min), |ui| {
                glass_card(ui, |ui| {
                    section_label(ui, "GAMEPAD DEFAULTS  ·  SDL3", GOLD);
                    ui.label(RichText::new("Xbox & DualShock 4").font(f_display_regular(22.0)).color(INK));
                    ui.add_space(6.0);
                    for (action, keys) in app::GAMEPAD_DEFAULTS {
                        control_row(ui, action, keys);
                    }
                    hline(ui, 22, 8.0);
                    ui.label(RichText::new("Physical Xbox / DualShock 4 hardware and audible audio quality remain unverified on the build machine. Keyboard, mouse and scripted-pad input were exercised.").font(f_body(12.0)).color(FAINT));
                });
            });
        });
        ui.add_space(14.0);
        glass_card(ui, |ui| {
            section_label(ui, "HOW MOUSE INPUT WORKS", GOLD);
            ui.label(RichText::new("Battle map vs. menus").font(f_display_regular(20.0)).color(INK));
            ui.add_space(4.0);
            ui.label(RichText::new("Battle map: the game's own glove cursor follows the mouse directly, and the window captures the pointer in relative mode so the cursor never stops at a screen edge. Left click selects or targets; arrow keys move the camera.").font(f_body(12.5)).color(MUTED));
            ui.label(RichText::new("Menus: mouse travel pushes a virtual left stick for a proportional hold, so longer movement scrolls through the list like holding a thumbstick (equal reverse travel returns to the same item). Left click confirms, right click cancels, the wheel scrolls one item per notch.").font(f_body(12.5)).color(MUTED));
            ui.label(RichText::new("Keyboard icons in game: an on-screen keycap prompt bar follows the active keys while keyboard/mouse is in use (F2 toggles it). F1 draws the full keycap legend, and the keycap bar can be switched in Settings > Controls.").font(f_body(12.5)).color(MUTED));
        });
    }

    // =========================================================================================
    // LOGS PAGE
    // =========================================================================================
    fn page_logs(&mut self, ui: &mut Ui) {
        let mut refresh_clicked = false;
        let mut open_clicked = false;
        let mut copy_clicked = false;
        ui.horizontal(|ui| {
            ui.vertical(|ui| big_title(ui, "DIAGNOSTICS  ·  LIVE OUTPUT", "Run log"));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if glow_button(ui, "log_refresh", "REFRESH", None, 104.0, 40.0, BtnKind::Glass, true, false) { refresh_clicked = true; }
                if glow_button(ui, "log_open", "OPEN LOG FOLDER", None, 164.0, 40.0, BtnKind::Glass, true, false) { open_clicked = true; }
                if glow_button(ui, "log_copy", "COPY", None, 86.0, 40.0, BtnKind::Glass, !self.log_lines.is_empty(), false) { copy_clicked = true; }
            });
        });
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if self.running {
                pill(ui, "GAME RUNNING", OK_GREEN, Color32::from_rgba_unmultiplied(20, 62, 44, 180));
            } else {
                pill(ui, "IDLE", FAINT, Color32::from_rgba_unmultiplied(30, 40, 58, 170));
            }
            let src = self.log_source.clone().unwrap_or_else(|| "No run log yet".into());
            ui.label(RichText::new(shorten_middle(&src, 96)).font(f_mono(10.5)).color(FAINT)).on_hover_text(src.clone());
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(RichText::new(format!("{} lines", self.log_lines.len())).font(f_mono(10.5)).color(FAINT));
            });
        });
        ui.add_space(10.0);
        let h = (ui.available_height() - 20.0).max(320.0);
        glass_card(ui, |ui| {
            egui::Frame::new().fill(Color32::from_rgba_unmultiplied(4, 8, 15, 205)).corner_radius(CornerRadius::same(12)).inner_margin(Margin::symmetric(12, 10)).show(ui, |ui| {
                ui.set_min_height(h - 34.0);
                egui::ScrollArea::vertical().id_salt("log_scroll").stick_to_bottom(true).auto_shrink([false, false]).show(ui, |ui| {
                    if self.log_lines.is_empty() {
                        ui.label(RichText::new("The newest runtime log appears here after launch. Use Play → Launch game.").font(f_body(13.0)).color(FAINT));
                    } else {
                        for line in &self.log_lines {
                            let col = if line.contains("ERROR") || line.contains("Error") || line.contains("failed") {
                                Color32::from_rgb(255, 176, 164)
                            } else if line.contains("Renderer:") || line.contains("Imports:") || line.contains("PC options") {
                                GOLD_BRIGHT
                            } else {
                                Color32::from_rgb(204, 216, 236)
                            };
                            ui.label(RichText::new(line).font(f_mono(11.2)).color(col));
                        }
                    }
                });
            });
        });
        if refresh_clicked { self.refresh_log(); self.set_toast("Log refreshed.", true); }
        if open_clicked { open_folder(&self.app.logs_dir); }
        if copy_clicked {
            let text = self.log_lines.join("\n");
            ui.ctx().copy_text(text);
            self.set_toast("Log copied to clipboard.", true);
        }
    }

    // =========================================================================================
    // ABOUT PAGE
    // =========================================================================================
    fn page_about(&mut self, ui: &mut Ui) {
        big_title(ui, "ABOUT  ·  CREDITS  ·  LEGAL", "Unicorn Overlord — Europe PC Port");
        ui.add_space(8.0);
        let avail = ui.available_width();
        let gap = 16.0;
        let art_w = (avail * 0.34).clamp(240.0, 340.0);
        ui.horizontal_top(|ui| {
            ui.allocate_ui_with_layout(Vec2::new(avail - art_w - gap, 0.0), Layout::top_down(Align::Min), |ui| {
                glass_card(ui, |ui| {
                    section_label(ui, "UNOFFICIAL FAN PROJECT", GOLD);
                    ui.label(RichText::new("A native PC port for the Europe release").font(f_display_regular(22.0)).color(INK));
                    ui.add_space(4.0);
                    ui.label(RichText::new("Unicorn Overlord Europe (CUSA35792 v01.05) runs from your own legally obtained PS4 dump through the open-source PC port runtime. The original x86-64 game code runs directly on your PC; a verified address map enables the native Vulkan renderer and PC features on the Europe build.").font(f_body(13.0)).color(MUTED));
                    ui.add_space(6.0);
                    ui.label(RichText::new("• Native EU runtime with 29 verified graphics hooks and 160 HLE imports\n• Built-in PKG extraction and update merging with the bundled Orbis CLI\n• Keyboard, mouse, Xbox and DualShock 4 input with F1 keycap legend and F2 keyboard icon bar\n• Native glass Rust launcher — no localhost server or browser needed\n• Manual save and Load Game verified at 1632×918 and 1920×1080\n• 720p bilinear default: about 44 FPS in the saved tutorial battle on Intel Iris Xe").font(f_medium(12.5)).color(INK));
                    ui.add_space(8.0);
                    ui.label(RichText::new("Credits: VanillaWare / ATLUS / SEGA (game); hachi23 and contributors (upstream Unicorn Overlord PC port, GPL-2.0-or-later); Rinkarious (Europe port and launcher); shadPS4 contributors (fallback video core, GPL-2.0-or-later); AMD FidelityFX (spatial FSR 1 + RCAS); Antti/orbis contributors (Orbis CLI, MIT/Apache-2.0); elripalda/RecompLauncher (manifest schema); saulob/dragons-crown-pro-pc (architecture reference). Launcher built with Rust, eframe/egui and image (MIT/Apache-2.0); fonts Cinzel Decorative and Barlow (SIL OFL 1.1). Official key art and screenshots © ATLUS / SEGA from unicornoverlord.atlus.com.").font(f_body(11.8)).color(FAINT));
                    ui.add_space(8.0);
                    ui.label(RichText::new("No game data is included or downloaded. Do not redistribute PKG files, dumps, CPK archives or saves. Not affiliated with or endorsed by ATLUS, SEGA, VanillaWare or Sony Interactive Entertainment. Spatial FSR 1 + RCAS and internal render resolution are the supported performance path.").font(f_body(11.5)).color(FAINT));
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(format!("Launcher v{}  ·  Rust native desktop app", LAUNCHER_VERSION)).font(f_mono(10.8)).color(FAINT));
                        if glow_button(ui, "about_docs", "TECHNICAL DOCS", None, 170.0, 36.0, BtnKind::Glass, true, false) {
                            let _ = Command::new("explorer.exe").arg(self.app.root.join("docs").join("EU_CUSA35792.md")).spawn();
                        }
                    });
                });
            });
            ui.add_space(gap);
            ui.allocate_ui_with_layout(Vec2::new(art_w, 0.0), Layout::top_down(Align::Center), |ui| {
                glass_card(ui, |ui| {
                    let w = ui.available_width();
                    let h = w * self.tex.characters.size.y / self.tex.characters.size.x;
                    let (r, _) = ui.allocate_exact_size(Vec2::new(w, h), Sense::hover());
                    egui::Image::new(&self.tex.characters.handle).fit_to_exact_size(r.size()).paint_at(ui, r);
                    ui.add_space(4.0);
                    ui.label(RichText::new("Alain and his allies").font(f_display_regular(18.0)).color(GOLD_BRIGHT));
                    ui.label(RichText::new("Official character art · ATLUS / VanillaWare").font(f_body(11.0)).color(FAINT));
                });
            });
        });
    }

    // =========================================================================================
    // ACTIONS
    // =========================================================================================
    fn do_launch(&mut self) {
        if self.extract_running {
            self.set_toast("Wait for PKG extraction to finish first.", false);
            return;
        }
        let res = self.app.launch();
        if json_bool(&res, "ok") {
            self.running = true;
            self.last_exit_code = None;
            self.last_log = Instant::now() - Duration::from_secs(5);
            self.set_toast("Launching Unicorn Overlord — Europe…", true);
        } else {
            let msg = json_str(&res, "error");
            self.set_toast(if msg.is_empty() { "Launch failed.".into() } else { format!("Launch failed: {}", msg) }, false);
        }
    }

    fn do_stop(&mut self) {
        let res = self.app.stop();
        if json_bool(&res, "ok") {
            self.running = false;
            self.set_toast("Game stopped.", true);
            self.refresh_log();
        } else {
            self.set_toast(json_str(&res, "error"), false);
        }
    }

    fn draw_toast(&mut self, ctx: &egui::Context) {
        let Some(t) = &self.toast else { return };
        let elapsed = t.created.elapsed().as_secs_f32();
        if elapsed > 4.8 {
            self.toast = None;
            return;
        }
        let fade = if elapsed > 4.0 { (1.0 - (elapsed - 4.0) / 0.8).clamp(0.0, 1.0) } else { 1.0 };
        let col = if t.ok { OK_GREEN } else { DANGER };
        let text = t.text.clone();
        egui::Area::new(egui::Id::unique("launcher_toast"))
            .order(egui::Order::Foreground)
            .anchor(Align2::CENTER_BOTTOM, Vec2::new(0.0, -22.0))
            .show(ctx, |ui| {
                egui::Frame::new()
                    .fill(Color32::from_rgba_unmultiplied(10, 16, 28, (236.0 * fade) as u8))
                    .corner_radius(CornerRadius::same(14))
                    .stroke(Stroke::new(1.2, Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), (160.0 * fade) as u8)))
                    .inner_margin(Margin::symmetric(18, 11))
                    .shadow(egui::epaint::Shadow { offset: [0, 8], blur: 22, spread: 0, color: Color32::from_black_alpha(120) })
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            let (r_resp, p) = ui.allocate_painter(Vec2::new(14.0, 18.0), Sense::hover());
                            let r = r_resp.rect;
                            status_dot(&p, r.center(), col, true);
                            ui.label(RichText::new(text).font(f_medium(13.0)).color(Color32::from_rgba_unmultiplied(INK.r(), INK.g(), INK.b(), (255.0 * fade) as u8)));
                        });
                    });
            });
        ctx.request_repaint_after(Duration::from_millis(80));
    }

    fn maybe_screenshot(&mut self, ctx: &egui::Context) {
        let Some(path) = self.opts.screenshot.clone() else { return; };
        self.frame_count += 1;
        if self.frame_count < 10 {
            ctx.request_repaint();
            return;
        }
        if !self.screenshot_requested {
            self.screenshot_requested = true;
            let ctx2 = ctx.clone();
            ctx.request_screenshot(move |image| {
                let [w, h] = image.resolution();
                let mut buf = Vec::with_capacity(w * h * 4);
                for px in image.pixels() {
                    buf.extend_from_slice(&[px.r(), px.g(), px.b(), 255]);
                }
                if let Some(parent) = path.parent() { let _ = std::fs::create_dir_all(parent); }
                let _ = image::save_buffer(&path, &buf, w as u32, h as u32, image::ColorType::Rgba8);
                eprintln!("SCREENSHOT_SAVED {}", path.display());
                ctx2.send_viewport_cmd(egui::ViewportCommand::Close);
            });
        }
        ctx.request_repaint();
    }
}

fn app_is_extracting(s: &extract::ExtractState) -> bool {
    s.state == "running"
}

fn nav_button(ui: &mut Ui, page: Page, selected: bool) -> bool {
    let width = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, 48.0), Sense::click());
    let resp = resp.on_hover_cursor(CursorIcon::PointingHand);
    let hover = ui.ctx().animate_bool(resp.id.with("nav_hover"), resp.hovered());
    let p = ui.painter();
    if selected {
        p.rect_filled(rect.translate(Vec2::new(0.0, 2.0)), CornerRadius::same(13), Color32::from_black_alpha(70));
        p.rect_filled(rect, CornerRadius::same(13), Color32::from_rgba_unmultiplied(120, 88, 34, 96));
        p.rect_filled(Rect::from_min_max(rect.min, Pos2::new(rect.right(), rect.top() + rect.height() * 0.5)), CornerRadius::same(13), Color32::from_rgba_unmultiplied(255, 212, 128, 26));
        p.rect_stroke(rect, CornerRadius::same(13), Stroke::new(1.2, Color32::from_rgba_unmultiplied(255, 214, 136, 175)), StrokeKind::Inside);
        p.rect_filled(Rect::from_min_size(Pos2::new(rect.left(), rect.top() + 10.0), Vec2::new(3.0, rect.height() - 20.0)), CornerRadius::same(2), GOLD_BRIGHT);
    } else if hover > 0.01 {
        p.rect_filled(rect, CornerRadius::same(13), Color32::from_rgba_unmultiplied(38, 54, 82, (120.0 * hover) as u8));
        p.rect_stroke(rect, CornerRadius::same(13), Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, (38.0 * hover) as u8)), StrokeKind::Inside);
    }
    let col = if selected { GOLD_BRIGHT } else { lerp_col(MUTED, INK, hover) };
    paint_nav_icon(p, Pos2::new(rect.left() + 25.0, rect.center().y), page, if selected { GOLD_BRIGHT } else { lerp_col(FAINT, INK, hover) });
    p.text(Pos2::new(rect.left() + 46.0, rect.center().y - 7.0), Align2::LEFT_CENTER, page.label(), f_semi(14.5), col);
    p.text(Pos2::new(rect.left() + 46.0, rect.center().y + 9.0), Align2::LEFT_CENTER, page.sublabel(), f_body(10.5), if selected { Color32::from_rgb(226, 204, 160) } else { FAINT });
    if resp.hovered() { ui.ctx().request_repaint(); }
    resp.clicked()
}

fn paint_nav_icon(p: &egui::Painter, c: Pos2, page: Page, col: Color32) {
    let s = Stroke::new(1.7, col);
    match page {
        Page::Play => {
            p.add(egui::Shape::convex_polygon(vec![Pos2::new(c.x - 4.5, c.y - 6.5), Pos2::new(c.x + 6.5, c.y), Pos2::new(c.x - 4.5, c.y + 6.5)], col, Stroke::NONE));
        }
        Page::Setup => {
            p.line_segment([Pos2::new(c.x, c.y - 7.0), Pos2::new(c.x, c.y + 3.0)], s);
            p.line_segment([Pos2::new(c.x - 4.5, c.y - 1.5), Pos2::new(c.x, c.y + 3.0)], s);
            p.line_segment([Pos2::new(c.x + 4.5, c.y - 1.5), Pos2::new(c.x, c.y + 3.0)], s);
            p.line_segment([Pos2::new(c.x - 6.5, c.y + 6.5), Pos2::new(c.x + 6.5, c.y + 6.5)], s);
        }
        Page::Settings => {
            p.circle_stroke(c, 4.0, s);
            for i in 0..4 {
                let a = std::f32::consts::FRAC_PI_4 + i as f32 * std::f32::consts::FRAC_PI_2;
                let d = Vec2::new(a.cos(), a.sin());
                p.line_segment([c + d * 4.0, c + d * 7.2], s);
            }
        }
        Page::Controls => {
            let r = Rect::from_center_size(c, Vec2::new(15.0, 10.0));
            p.rect_stroke(r, CornerRadius::same(3), s, StrokeKind::Inside);
            p.circle_filled(Pos2::new(c.x - 4.0, c.y + 0.5), 1.4, col);
            p.circle_filled(Pos2::new(c.x + 4.0, c.y - 1.5), 1.2, col);
            p.line_segment([Pos2::new(c.x + 1.5, c.y + 1.5), Pos2::new(c.x + 5.0, c.y + 1.5)], Stroke::new(1.4, col));
        }
        Page::Logs => {
            for i in -1..=1 {
                let y = c.y + i as f32 * 4.5;
                p.line_segment([Pos2::new(c.x - 6.5, y), Pos2::new(c.x + 6.5, y)], s);
            }
        }
        Page::About => {
            p.add(egui::Shape::convex_polygon(vec![
                Pos2::new(c.x, c.y - 7.0),
                Pos2::new(c.x + 4.2, c.y - 4.2),
                Pos2::new(c.x + 7.0, c.y),
                Pos2::new(c.x + 4.2, c.y + 4.2),
                Pos2::new(c.x, c.y + 7.0),
                Pos2::new(c.x - 4.2, c.y + 4.2),
                Pos2::new(c.x - 7.0, c.y),
                Pos2::new(c.x - 4.2, c.y - 4.2),
            ], col, Stroke::NONE));
        }
    }
}

fn control_row(ui: &mut Ui, action: &str, keys: &str) {
    let avail = ui.available_width();
    let right_w = (avail - 118.0).max(120.0);
    ui.horizontal(|ui| {
        ui.allocate_ui_with_layout(Vec2::new(112.0, 0.0), Layout::top_down(Align::Min), |ui| {
            ui.add(egui::Label::new(RichText::new(action).font(f_medium(12.2)).color(MUTED)).wrap());
        });
        ui.allocate_ui_with_layout(Vec2::new(right_w, 0.0), Layout::top_down(Align::Max), |ui| {
            ui.add(egui::Label::new(RichText::new(keys).font(f_semi(12.0)).color(INK)).wrap());
        });
    });
    hline(ui, 16, 4.0);
}

fn shorten_middle(text: &str, max_chars: usize) -> String {
    let chars: Vec<char> = text.chars().collect();
    if chars.len() <= max_chars { return text.to_string(); }
    let keep = max_chars.saturating_sub(3);
    let head = keep / 2;
    let tail = keep - head;
    let mut s: String = chars[..head].iter().collect();
    s.push_str("...");
    s.extend(chars[chars.len() - tail..].iter());
    s
}

impl eframe::App for LauncherApp {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        [0.025, 0.04, 0.075, 1.0]
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.poll_backend(&ctx);

        // Ambient background with blur and gradient overlays
        let full = ui.max_rect();
        {
            let p = ctx.layer_painter(egui::LayerId::background());
            p.rect_filled(full, 0, Color32::from_rgb(7, 11, 20));
            paint_cover(&p, &self.tex.bg, full, Color32::from_rgba_unmultiplied(235, 235, 245, 255));
            paint_scrim(&p, full);
        }

        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(Color32::TRANSPARENT).inner_margin(Margin::same(0)))
            .show(ui, |ui| {
                let rect = ui.max_rect();
                let side_w = 250.0_f32.min(rect.width() * 0.30).max(196.0);
                let side_rect = Rect::from_min_max(rect.left_top(), Pos2::new(rect.left() + side_w, rect.bottom()));
                self.draw_sidebar(ui, side_rect);
                let content_rect = Rect::from_min_max(Pos2::new(side_rect.right(), rect.top()), rect.right_bottom());
                ui.scope_builder(UiBuilder::new().max_rect(content_rect).layout(Layout::top_down(Align::Min)), |ui| {
                    self.draw_page(ui);
                });
            });

        self.draw_toast(&ctx);
        self.maybe_screenshot(&ctx);
    }
}
