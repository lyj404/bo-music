//! Shared visual primitives for the Fluent desktop interface.
use gpui::{Animation, AnimationExt, App, Div, Rgba, Stateful, Svg, div, prelude::*, px};
use std::time::Duration;
use std::{borrow::Cow, cell::Cell, rc::Rc};

pub struct Assets;
impl gpui::AssetSource for Assets {
    fn load(&self, path: &str) -> gpui::Result<Option<Cow<'static, [u8]>>> {
        let bytes: &'static [u8] = match path {
            "icons/lyrics.svg" => include_bytes!("../assets/icons/lyrics.svg"),
            "icons/mini-player.svg" => include_bytes!("../assets/icons/mini-player.svg"),
            "icons/desktop-lyrics.svg" => include_bytes!("../assets/icons/desktop-lyrics.svg"),
            "icons/lock.svg" => include_bytes!("../assets/icons/lock.svg"),
            "icons/equalizer.svg" => include_bytes!("../assets/icons/equalizer.svg"),
            "icons/quality.svg" => include_bytes!("../assets/icons/quality.svg"),
            "icons/home.svg" => include_bytes!("../assets/icons/home.svg"),
            "icons/grid.svg" => include_bytes!("../assets/icons/grid.svg"),
            "icons/chart.svg" => include_bytes!("../assets/icons/chart.svg"),
            "icons/heart.svg" => include_bytes!("../assets/icons/heart.svg"),
            "icons/clock.svg" => include_bytes!("../assets/icons/clock.svg"),
            "icons/list.svg" => include_bytes!("../assets/icons/list.svg"),
            "icons/music.svg" => include_bytes!("../assets/icons/music.svg"),
            "icons/settings.svg" => include_bytes!("../assets/icons/settings.svg"),
            "icons/back.svg" => include_bytes!("../assets/icons/back.svg"),
            "icons/search.svg" => include_bytes!("../assets/icons/search.svg"),
            "icons/sun.svg" => include_bytes!("../assets/icons/sun.svg"),
            "icons/play.svg" => include_bytes!("../assets/icons/play.svg"),
            "icons/pause.svg" => include_bytes!("../assets/icons/pause.svg"),
            "icons/next.svg" => include_bytes!("../assets/icons/next.svg"),
            "icons/previous.svg" => include_bytes!("../assets/icons/previous.svg"),
            "icons/play-sequential.svg" => include_bytes!("../assets/icons/play-sequential.svg"),
            "icons/repeat.svg" => include_bytes!("../assets/icons/repeat.svg"),
            "icons/repeat-one.svg" => include_bytes!("../assets/icons/repeat-one.svg"),
            "icons/shuffle.svg" => include_bytes!("../assets/icons/shuffle.svg"),
            "icons/more.svg" => include_bytes!("../assets/icons/more.svg"),
            "icons/volume.svg" => include_bytes!("../assets/icons/volume.svg"),
            "icons/close.svg" => include_bytes!("../assets/icons/close.svg"),
            "icons/check.svg" => include_bytes!("../assets/icons/check.svg"),
            "icons/share.svg" => include_bytes!("../assets/icons/share.svg"),
            "icons/edit.svg" => include_bytes!("../assets/icons/edit.svg"),
            "icons/delete.svg" => include_bytes!("../assets/icons/delete.svg"),
            "icons/collapse.svg" => include_bytes!("../assets/icons/collapse.svg"),
            "icons/translate.svg" => include_bytes!("../assets/icons/translate.svg"),
            "icons/add.svg" => include_bytes!("../assets/icons/add.svg"),
            "icons/refresh.svg" => include_bytes!("../assets/icons/refresh.svg"),
            "icons/arrow-right.svg" => include_bytes!("../assets/icons/arrow-right.svg"),
            _ => return Ok(None),
        };
        Ok(Some(Cow::Borrowed(bytes)))
    }
    fn list(&self, _: &str) -> gpui::Result<Vec<gpui::SharedString>> {
        Ok(Vec::new())
    }
}
pub fn icon(name: &str, color: Rgba) -> Svg {
    gpui::svg()
        .path(format!("icons/{name}.svg"))
        .size(px(19.))
        .text_color(color)
}
pub fn icon_button(id: impl Into<gpui::ElementId>, name: &str, cx: &App) -> Stateful<Div> {
    let label = match name {
        "previous" => "上一首",
        "next" => "下一首",
        "heart" => "喜欢 / 取消喜欢",
        "more" => "更多播放选项",
        "list" => "播放队列",
        "sun" => "切换深浅主题",
        "chart" => "热门搜索",
        "clock" => "搜索历史",
        "search" => "搜索",
        "back" => "返回",
        "close" => "关闭",
        "play" => "播放",
        "pause" => "暂停",
        "share" => "分享",
        "edit" => "编辑",
        "delete" => "删除",
        "add" => "新建",
        "collapse" => "收起",
        "translate" => "译文",
        "refresh" => "刷新",
        _ => "操作",
    };
    icon_button_labeled(id, name, label, cx)
}

pub fn icon_button_labeled(
    id: impl Into<gpui::ElementId>,
    name: &str,
    label: &'static str,
    cx: &App,
) -> Stateful<Div> {
    let palette = crate::appearance::palette(cx);
    let (ink, hover) = match name {
        "delete" => (palette.danger, palette.danger_hover),
        "heart" => (palette.accent, palette.accent_hover),
        "add" | "edit" | "share" | "refresh" => (palette.action, palette.hover),
        _ => (palette.icon, palette.hover),
    };
    icon_control(id, name, label, ink, hover)
}

pub fn icon_button_on_dark(
    id: impl Into<gpui::ElementId>,
    name: &str,
    label: &'static str,
) -> Stateful<Div> {
    icon_control(id, name, label, gpui::rgb(0xb5c3d6), gpui::rgb(0x38383d))
}

fn icon_control(
    id: impl Into<gpui::ElementId>,
    name: &str,
    label: &'static str,
    ink: Rgba,
    hover: Rgba,
) -> Stateful<Div> {
    div()
        .id(id)
        .size(px(34.))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .rounded_md()
        .cursor_pointer()
        .text_color(ink)
        .hover(move |style| style.bg(hover))
        .active(|style| style.opacity(0.65))
        // GPUI Svg::paint requires its own color; parent text color is not inherited.
        .child(icon(name, ink))
        .tooltip(move |_, cx| cx.new(|_| Hint(label)).into())
}

/// Primary action with an explicit tooltip and a disabled state.
pub fn primary_icon_button(
    id: impl Into<gpui::ElementId>,
    name: &str,
    label: &'static str,
    enabled: bool,
    cx: &App,
) -> Stateful<Div> {
    let rgb = crate::appearance::paint(cx);
    div()
        .id(id)
        .size(px(40.))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .bg(rgb(0x4d66e5))
        .text_color(gpui::rgb(0xffffff))
        .child(icon(name, gpui::rgb(0xffffff)).size(px(20.)))
        .when(enabled, |button| {
            button
                .cursor_pointer()
                .hover(|style| style.bg(rgb(0x3854d5)))
                .active(|style| style.opacity(0.85))
        })
        .when(!enabled, |button| button.cursor_default().opacity(0.45))
        .tooltip(move |_, cx| cx.new(|_| Hint(label)).into())
}

pub fn playing_bars(color: Rgba) -> impl IntoElement {
    div()
        .flex()
        .items_end()
        .gap(px(2.5))
        .h(px(14.))
        .with_animation(
            "playing-bars",
            Animation::new(Duration::from_millis(960)).repeat(),
            move |bars, progress| {
                bars.children([0.0, 0.33, 0.66].map(|phase| {
                    let wave = ((progress + phase) * std::f32::consts::TAU).sin();
                    div()
                        .w(px(2.5))
                        .h(px(8.5 + 4.5 * wave))
                        .rounded_full()
                        .bg(color)
                }))
            },
        )
}

pub fn batch_toolbar(cx: &App) -> Div {
    let colors = crate::appearance::palette(cx);
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_2()
        .mb_3()
        .p_2()
        .rounded_lg()
        .border_1()
        .border_color(colors.border)
        .bg(colors.surface)
        .text_sm()
        .text_color(colors.muted)
}

pub fn batch_action(
    id: &'static str,
    name: &'static str,
    label: &'static str,
    cx: &App,
) -> Stateful<Div> {
    let colors = crate::appearance::palette(cx);
    let destructive = name == "delete";
    let ink = if destructive {
        colors.danger
    } else {
        colors.text
    };
    let hover = if destructive {
        colors.danger_hover
    } else {
        colors.hover
    };
    div()
        .id(id)
        .flex()
        .items_center()
        .gap_1()
        .px_2()
        .h(px(30.))
        .rounded_md()
        .text_color(ink)
        .cursor_pointer()
        .hover(move |button| button.bg(hover))
        .active(|button| button.opacity(0.78))
        .child(icon(name, ink).size(px(14.)))
        .child(label)
}

pub fn batch_select_all(id: &'static str, count: usize, total: usize, cx: &App) -> Stateful<Div> {
    let colors = crate::appearance::palette(cx);
    let selected = total > 0 && count == total;
    div()
        .id(id)
        .flex()
        .items_center()
        .gap_2()
        .px_2()
        .h(px(30.))
        .rounded_md()
        .bg(if count > 0 {
            colors.accent_hover
        } else {
            colors.elevated
        })
        .text_color(if count > 0 {
            colors.accent
        } else {
            colors.text
        })
        .when(total > 0, |button| {
            button
                .cursor_pointer()
                .hover(|button| button.bg(colors.accent_hover))
                .active(|button| button.opacity(0.78))
        })
        .when(total == 0, |button| button.opacity(0.5))
        .child(selection_mark(selected, count > 0 && !selected, cx))
        .child("全选已加载")
}

pub fn track_checkbox(id: impl Into<gpui::ElementId>, checked: bool, cx: &App) -> Stateful<Div> {
    let colors = crate::appearance::palette(cx);
    div()
        .id(id)
        .size(px(24.))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .rounded_md()
        .cursor_pointer()
        .hover(|button| button.bg(colors.accent_hover))
        .active(|button| button.opacity(0.72))
        .child(selection_mark(checked, false, cx))
}

fn selection_mark(checked: bool, mixed: bool, cx: &App) -> Div {
    let colors = crate::appearance::palette(cx);
    let active = checked || mixed;
    let accent = crate::appearance::paint(cx)(0x4d66e5);
    div()
        .size(px(16.))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(4.))
        .border_1()
        .border_color(if active { accent } else { colors.muted })
        .when(active, |mark| mark.bg(accent))
        .when(checked, |mark| {
            mark.child(icon("check", gpui::rgb(0xffffff)).size(px(12.)))
        })
        .when(mixed, |mark| {
            mark.child(
                div()
                    .w(px(8.))
                    .h(px(2.))
                    .rounded_full()
                    .bg(gpui::rgb(0xffffff)),
            )
        })
}

pub fn eyebrow(label: &'static str, cx: &App) -> Div {
    div()
        .text_size(px(10.))
        .text_color(crate::appearance::paint(cx)(0x8a91a2))
        .child(label)
}
pub fn heading(label: impl Into<gpui::SharedString>, cx: &App) -> Div {
    div()
        .text_size(px(27.))
        .font_weight(gpui::FontWeight::SEMIBOLD)
        .text_color(crate::appearance::paint(cx)(0x20293a))
        .child(label.into())
}
/// Consistent loading and empty-content treatment across browsing pages.
pub fn empty_state(title: &'static str, detail: &'static str, cx: &App) -> Div {
    let colors = crate::appearance::palette(cx);
    div()
        .w_full()
        .py_6()
        .px_4()
        .flex()
        .flex_col()
        .items_center()
        .gap_2()
        .text_color(colors.muted)
        .child(icon("music", colors.muted).size(px(28.)))
        .child(
            div()
                .text_sm()
                .font_weight(gpui::FontWeight::MEDIUM)
                .child(title),
        )
        .child(div().text_size(px(12.)).child(detail))
}

pub fn section_label(label: &'static str, cx: &App) -> Div {
    div()
        .px_3()
        .pt_5()
        .pb_2()
        .text_size(px(11.))
        .text_color(crate::appearance::paint(cx)(0x8a91a2))
        .child(label)
}

/// Pointer hit area stays larger than the visible track.
pub fn slider(
    id: &'static str,
    fraction: f64,
    show_thumb: bool,
    rgb: impl Fn(u32) -> Rgba + Copy,
    adjust: impl Fn(f64, &mut App) + 'static,
) -> Div {
    let fraction = gpui::relative(fraction.clamp(0., 1.) as f32);
    div()
        .relative()
        .w_full()
        .h(px(16.))
        .flex()
        .items_center()
        .cursor_pointer()
        .child(
            div()
                .w_full()
                .h(px(4.))
                .rounded_full()
                .bg(rgb(0xd8dce6))
                .child(div().h_full().w(fraction).rounded_full().bg(rgb(0x415de5))),
        )
        .when(show_thumb, |slider| {
            slider.child(
                div()
                    .absolute()
                    .left(fraction)
                    .ml(px(-5.))
                    .top(px(3.))
                    .size(px(10.))
                    .rounded_full()
                    .bg(rgb(0x415de5)),
            )
        })
        .child(
            gpui::canvas(
                move |_, window, cx| {
                    window
                        .use_keyed_state(id, cx, |_, _| Rc::new(Cell::new(None::<f64>)))
                        .read(cx)
                        .clone()
                },
                move |bounds, pressed, window, _| {
                    if bounds.size.width <= px(0.) {
                        return;
                    }
                    let fraction_at = move |position: gpui::Point<gpui::Pixels>| {
                        f64::from(
                            ((position.x - bounds.origin.x) / bounds.size.width).clamp(0., 1.),
                        )
                    };
                    let adjust = Rc::new(adjust);
                    let drag = Rc::clone(&adjust);
                    let move_state = Rc::clone(&pressed);
                    let down_state = Rc::clone(&pressed);
                    window.on_mouse_event(move |event: &gpui::MouseDownEvent, phase, _, cx| {
                        if phase == gpui::DispatchPhase::Bubble
                            && event.button == gpui::MouseButton::Left
                            && bounds.contains(&event.position)
                        {
                            let next = fraction_at(event.position);
                            down_state.set(Some(next));
                            adjust(next, cx);
                        }
                    });
                    window.on_mouse_event(move |event: &gpui::MouseMoveEvent, phase, _, cx| {
                        if phase != gpui::DispatchPhase::Bubble {
                            return;
                        }
                        if !event.dragging() {
                            move_state.set(None);
                        } else if let Some(previous) = move_state.get() {
                            let next = fraction_at(event.position);
                            if next != previous {
                                move_state.set(Some(next));
                                drag(next, cx);
                            }
                        }
                    });
                    window.on_mouse_event(move |event: &gpui::MouseUpEvent, phase, _, _| {
                        if phase == gpui::DispatchPhase::Bubble
                            && event.button == gpui::MouseButton::Left
                        {
                            pressed.set(None);
                        }
                    });
                },
            )
            .absolute()
            .inset_0(),
        )
}

pub(super) fn app_icon(width: i32, height: i32) -> Option<&'static [u8]> {
    icon_payload(
        include_bytes!("../../../assets/bo_music.ico"),
        width,
        height,
    )
}

pub(super) fn icon_payload(bytes: &[u8], width: i32, height: i32) -> Option<&[u8]> {
    if bytes.get(..4)? != [0, 0, 1, 0] {
        return None;
    }
    let count = usize::from(u16::from_le_bytes(bytes.get(4..6)?.try_into().ok()?));
    let entries_end = 6 + count * 16;
    let entries = bytes.get(6..entries_end)?;
    entries
        .chunks_exact(16)
        .filter_map(|entry| {
            let dimension = |value: u8| if value == 0 { 256 } else { i32::from(value) };
            let distance =
                dimension(entry[0]).abs_diff(width) + dimension(entry[1]).abs_diff(height);
            let length = u32::from_le_bytes(entry[8..12].try_into().ok()?) as usize;
            let start = u32::from_le_bytes(entry[12..16].try_into().ok()?) as usize;
            if length == 0 || start < entries_end {
                return None;
            }
            Some((distance, bytes.get(start..start.checked_add(length)?)?))
        })
        .min_by_key(|(distance, _)| *distance)
        .map(|(_, payload)| payload)
}

pub fn logo() -> gpui::Img {
    static IMAGE: std::sync::OnceLock<std::sync::Arc<gpui::Image>> = std::sync::OnceLock::new();
    gpui::img(
        IMAGE
            .get_or_init(|| {
                let png = app_icon(32, 32)
                    .filter(|frame| frame.starts_with(b"\x89PNG\r\n\x1a\n"))
                    .unwrap_or(include_bytes!("../../../assets/bo_music.png"));
                std::sync::Arc::new(gpui::Image::from_bytes(
                    gpui::ImageFormat::Png,
                    png.to_vec(),
                ))
            })
            .clone(),
    )
    .size(px(32.))
    .flex_shrink_0()
    .object_fit(gpui::ObjectFit::Contain)
}

pub fn hero_illustration() -> gpui::Img {
    static IMAGE: std::sync::OnceLock<std::sync::Arc<gpui::Image>> = std::sync::OnceLock::new();
    gpui::img(
        IMAGE
            .get_or_init(|| {
                std::sync::Arc::new(gpui::Image::from_bytes(
                    gpui::ImageFormat::Png,
                    include_bytes!("../assets/hero-record.png").to_vec(),
                ))
            })
            .clone(),
    )
    .w_full()
    .h_full()
    .object_fit(gpui::ObjectFit::Contain)
}

struct Hint(&'static str);
impl gpui::Render for Hint {
    fn render(&mut self, _: &mut gpui::Window, cx: &mut gpui::Context<Self>) -> impl IntoElement {
        let rgb = crate::appearance::paint(cx);
        div()
            .px_3()
            .py_2()
            .rounded_md()
            .border_1()
            .border_color(rgb(0xd8dce6))
            .shadow_md()
            .bg(rgb(0xffffff))
            .text_color(rgb(0x20293a))
            .text_size(px(12.))
            .child(self.0)
    }
}
