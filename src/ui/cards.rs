//! Video / channel / playlist cards in YouTube desktop style.
use super::*;
use crate::i18n::{t, tf};
use crate::api::types::*;
use crate::store;
use crate::ui::app::{MenuItem, Route, activate, navigate, open_menu};
use parking_lot::Mutex;
use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

// ───────────────────────── watched progress cache ─────────────────────────

#[derive(Default)]
pub struct Watched(pub HashMap<String, (f64, f64)>);
impl Global for Watched {}

pub fn watched_progress(id: &str, cx: &App) -> Option<f32> {
    let (p, d) = *cx.try_global::<Watched>()?.0.get(id)?;
    if d > 0.0 {
        Some((p / d).clamp(0.0, 1.0) as f32)
    } else {
        Some(0.0)
    }
}

pub fn is_watched(id: &str, cx: &App) -> bool {
    cx.try_global::<Watched>().map(|w| w.0.contains_key(id)).unwrap_or(false)
}

// ───────────────────────── DeArrow lazy lookups ─────────────────────────

fn pending() -> &'static Mutex<HashSet<String>> {
    static P: OnceLock<Mutex<HashSet<String>>> = OnceLock::new();
    P.get_or_init(Default::default)
}

/// Returns (title, thumbnail) possibly replaced by DeArrow.
pub fn branded(v: &VideoItem, cx: &mut App) -> (String, String) {
    let s = store::settings_snapshot();
    if !s.dearrow_titles && !s.dearrow_thumbnails {
        return (v.title.clone(), v.thumbnail.clone());
    }
    match crate::api::services::branding_cached(&v.id) {
        Some(Some(b)) => {
            let title = if s.dearrow_titles { b.title.clone().unwrap_or(v.title.clone()) } else { v.title.clone() };
            let thumb = match (s.dearrow_thumbnails, b.thumbnail_time) {
                (true, Some(t)) => crate::api::services::dearrow_thumbnail_url(&v.id, t),
                _ => v.thumbnail.clone(),
            };
            (title, thumb)
        }
        Some(None) => (v.title.clone(), v.thumbnail.clone()),
        None => {
            let id = v.id.clone();
            if pending().lock().insert(id.clone()) {
                cx.spawn(async move |cx| {
                    let id2 = id.clone();
                    blocking(move || crate::api::services::dearrow_branding(&id2)).await;
                    // cached now; dropping the mark lets it be looked up again if the cache is trimmed
                    pending().lock().remove(&id);
                    let _ = cx.update(|cx| cx.refresh_windows());
                })
                .detach();
            }
            (v.title.clone(), v.thumbnail.clone())
        }
    }
}

// ───────────────────────── shared pieces ─────────────────────────

/// "3 hours ago" style, and a plain date once the video is more than a year old.
pub fn published_age(ts: i64) -> String {
    let now = chrono::Utc::now().timestamp();
    if now.saturating_sub(ts) > 365 * 86400 {
        return chrono::DateTime::from_timestamp(ts, 0)
            .map(|d| d.format("%b %d, %Y").to_string())
            .unwrap_or_else(|| crate::api::json::relative_from_ts(ts));
    }
    crate::api::json::relative_from_ts(ts)
}

/// Uploaded within the last two weeks (for the "New" badge).
pub fn is_new(v: &VideoItem) -> bool {
    v.published_ts.is_some_and(|ts| {
        let now = chrono::Utc::now().timestamp();
        ts <= now && now - ts < 14 * 86400
    })
}

pub fn meta_line(v: &VideoItem) -> String {
    let s = store::settings_snapshot();
    let mut parts = Vec::new();
    if !s.hide_view_counts {
        if let Some(vw) = &v.views_text {
            parts.push(vw.clone());
        }
    }
    if v.is_live {
        if parts.is_empty() {
            parts.push(t("LIVE").into());
        }
    } else {
        // Shorts get a date from YouTube; always show their age instead.
        let published = if v.is_short {
            v.published_ts.map(published_age).or_else(|| v.published_text.clone())
        } else {
            v.published_text.clone().or_else(|| v.published_ts.map(published_age))
        };
        if let Some(p) = published {
            parts.push(p);
        }
    }
    parts.join(", ")
}

fn badge(v: &VideoItem, cx: &App) -> Option<AnyElement> {
    let _ = cx;
    let (text, bg): (String, Hsla) = if v.is_live {
        (t("LIVE").into(), rgb(0xcc0000).into())
    } else if v.is_upcoming {
        (t("UPCOMING").into(), hsla(0., 0., 0., 0.8))
    } else if v.is_short && v.duration_text.is_none() {
        ("SHORTS".into(), hsla(0., 0., 0., 0.8))
    } else {
        (v.duration_text.clone()?, hsla(0., 0., 0., 0.8))
    };
    Some(
        div()
            .absolute()
            .bottom_1()
            .right_1()
            .px_1()
            .rounded_sm()
            .bg(bg)
            .text_xs()
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(white())
            .child(text)
            .into_any_element(),
    )
}

pub fn thumbnail(v: &VideoItem, url: String, w: Pixels, h: Pixels, radius: Pixels, cx: &App) -> Stateful<Div> {
    let p = pal(cx);
    let progress = watched_progress(&v.id, cx);
    let group = SharedString::from(format!("thumb-{}", v.id));
    let save = v.clone();
    let queue = v.clone();
    let room = v.clone();
    let chooser = v.clone();
    div()
        .id(SharedString::from(format!("th-{}", v.id)))
        .relative()
        .w(w)
        .h(h)
        .flex_none()
        .rounded(radius)
        .overflow_hidden()
        .bg(p.surface)
        .group(group.clone())
        .on_aux_click(move |ev, window, cx| {
            // Right click opens the save dialog; middle click bubbles to the
            // card so it opens in a new tab.
            if !ev.is_right_click() {
                return;
            }
            cx.stop_propagation();
            crate::ui::app::open_save_dialog(chooser.clone(), window, cx);
        })
        .child(img(SharedString::from(url)).size_full().object_fit(ObjectFit::Cover))
        .child(crate::player::preview::slot_marker(&v.id, cx))
        .children(badge(v, cx))
        .when_some(progress.filter(|p| *p > 0.01), |d, pr| {
            d.child(
                // a rectangle would stick out past the rounded bottom corners, so the bar
                // stops short of them
                div()
                    .absolute()
                    .bottom_0()
                    .left(radius * 0.5)
                    .right(radius * 0.5)
                    .h(px(4.))
                    .rounded_full()
                    .overflow_hidden()
                    .bg(hsla(0., 0., 0.6, 0.6))
                    .child(div().h_full().w(relative(pr)).rounded_full().bg(p.accent)),
            )
        })
        .child(
            div()
                .absolute()
                .top_2()
                .right_2()
                .flex()
                .flex_col()
                .gap_1()
                .invisible()
                .group_hover(group, |s| s.visible())
                .child(
                    icon_square(SharedString::from(format!("wl-{}", v.id)), "clock")
                        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                        .on_click(move |_, _, cx| {
                            cx.stop_propagation();
                            crate::ui::app::save_to_watch_later(save.clone(), cx);
                        }),
                )
                .child(
                    icon_square(SharedString::from(format!("aq-{}", v.id)), "list-plus")
                        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                        .on_click(move |_, _, cx| {
                            cx.stop_propagation();
                            crate::player::controller::enqueue(queue.clone(), cx);
                            toast(cx, "Added to queue");
                        }),
                )
                .when(crate::room::in_room(cx), |d| {
                    d.child(
                        icon_square(SharedString::from(format!("ar-{}", v.id)), "users")
                            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                            .on_click(move |_, _, cx| {
                                cx.stop_propagation();
                                crate::room::enqueue(room.clone(), cx);
                            }),
                    )
                }),
        )
}

pub fn download_menu_items(video: &VideoItem, anchor: Point<Pixels>) -> Vec<MenuItem> {
    let mut items: Vec<_> = crate::downloads::FORMATS
        .iter()
        .map(|&(format, label)| {
            let video = video.clone();
            let icon = if format == "audio" { "music" } else { "film" };
            MenuItem::new(icon, t(label), move |_, cx| {
                crate::downloads::start(video.clone(), Some(format.into()), cx);
            })
        })
        .collect();
    for &(format, label) in crate::downloads::TRANSCRIPTS {
        let video = video.clone();
        items.push(MenuItem::new("captions", t(label), move |window, cx| {
            super::transcript_menu::open_picker(anchor, &video, format, window, cx);
        }));
    }
    items
}

pub fn video_menu_items(v: &VideoItem) -> Vec<MenuItem> {
    let mut items = Vec::new();
    {
        let route = if v.is_short { Route::Shorts(Some(v.id.clone())) } else { Route::Watch { id: v.id.clone(), playlist: None, start: None } };
        let title = v.title.clone();
        let channel = Some(crate::ui::app::TabChannel::from(v));
        items.push(MenuItem::new("app-window", "Open in new tab", move |window, cx| {
            crate::ui::app::open_in_new_tab(route.clone(), Some(title.clone()), channel.clone(), false, window, cx)
        }));
    }
    let v1 = v.clone();
    items.push(MenuItem::new("list-plus", t("Add to queue"), move |_, cx| {
        crate::player::controller::enqueue(v1.clone(), cx);
        toast(cx, t("Added to queue"));
    }));
    let v_room = v.clone();
    items.push(MenuItem::new("users", t("Add to room queue"), move |_, cx| {
        if crate::room::in_room(cx) {
            crate::room::enqueue(v_room.clone(), cx);
        } else {
            toast(cx, "Open a room first");
        }
    }));
    let v_room_now = v.clone();
    items.push(MenuItem::new("radio", t("Play in room"), move |_, cx| {
        if crate::room::in_room(cx) {
            crate::room::play_now(v_room_now.clone(), cx);
        } else {
            toast(cx, "Open a room first");
        }
    }));
    let v_share = v.clone();
    items.push(MenuItem::new("users", t("Share with friends"), move |_, cx| {
        crate::room::share_all(v_share.clone(), cx);
    }));
    let v2 = v.clone();
    items.push(MenuItem::new("clock", t("Save to Watch later"), move |_, cx| {
        crate::ui::app::save_to_watch_later(v2.clone(), cx);
    }));
    let v3 = v.clone();
    items.push(MenuItem::new("bookmark", t("Save to playlist…"), move |window, cx| {
        crate::ui::app::open_save_dialog(v3.clone(), window, cx);
    }));
    let v4 = v.clone();
    items.push(MenuItem::new("download", t("Download"), move |_, cx| {
        crate::downloads::start(v4.clone(), None, cx);
    }));
    let v5 = v.clone();
    items.push(MenuItem::new("external-link", t("Open in external player"), move |_, cx| {
        crate::downloads::open_external(&v5.id, cx);
    }));
    let id = v.id.clone();
    items.push(MenuItem::new("link", t("Copy link"), move |_, cx| {
        copy_to_clipboard(format!("https://www.youtube.com/watch?v={id}"), cx);
    }));
    let thumb = v.thumbnail.clone();
    items.push(MenuItem::new("image", "Copy thumbnail", move |_, cx| {
        copy_image_to_clipboard(thumb.clone(), cx);
    }));
    let id2 = v.id.clone();
    items.push(MenuItem::new("globe", t("Open on YouTube"), move |_, _| {
        let _ = open::that(format!("https://www.youtube.com/watch?v={id2}"));
    }));
    let hid_id = v.id.clone();
    let hid_title = v.title.clone();
    items.push(MenuItem::new("eye-off", t("Not interested"), move |_, cx| {
        let (id, title) = (hid_id.clone(), hid_title.clone());
        store::update_settings(|s| {
            if !s.hidden_videos.iter().any(|(i, _)| *i == id) {
                s.hidden_videos.push((id, title));
            }
        });
        toast(cx, t("Video hidden. Manage in Settings → Content filters"));
        cx.refresh_windows();
    }));
    if let Some(cid) = v.channel_id.clone() {
        let name = v.channel_name.clone();
        items.push(MenuItem::new("ban", t("Don't recommend channel"), move |_, cx| {
            let (cid, name) = (cid.clone(), name.clone());
            store::update_settings(|s| {
                if !s.blocked_channels.iter().any(|(i, _)| *i == cid) {
                    s.blocked_channels.push((cid, name));
                }
            });
            toast(cx, t("Channel blocked. Manage in Settings → Content filters"));
            cx.refresh_windows();
        }));
    }
    if is_watched_in_history(&v.id) {
        let id3 = v.id.clone();
        items.push(MenuItem::new("eye-off", t("Remove from history"), move |_, cx| {
            store::history_remove(&id3);
            cx.default_global::<Watched>().0.remove(&id3);
            cx.refresh_windows();
        }));
    }
    items
}

fn is_watched_in_history(id: &str) -> bool {
    store::progress_map().contains_key(id)
}

fn more_button(id: SharedString, v: &VideoItem, cx: &App) -> Stateful<Div> {
    more_button_with(id, v, Vec::new(), cx)
}

/// The video's menu; `extra` items go in after "Save to playlist…".
fn menu_with(v: &VideoItem, extra: &[MenuItem]) -> Vec<MenuItem> {
    let mut items = video_menu_items(v);
    let at = items.len().min(4);
    items.splice(at..at, extra.iter().cloned());
    items
}

/// A right click on a card opens the same menu as its three-dots button.
fn right_click_menu(v: &VideoItem, extra: Vec<MenuItem>) -> impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static {
    let v = v.clone();
    move |ev, window, cx| {
        cx.stop_propagation();
        open_menu(ev.position, menu_with(&v, &extra), window, cx);
    }
}

/// The lighter rounded background that appears behind a card under the pointer. It
/// reaches past the card's edges so the thumbnail isn't flush with it, as on YouTube.
fn hover_backdrop(cx: &App) -> impl IntoElement {
    let p = pal(cx);
    div()
        .id("card-hover")
        .absolute()
        .top(px(-8.))
        .bottom(px(-8.))
        .left(px(-8.))
        .right(px(-8.))
        .rounded_xl()
        .bg(p.surface)
        .invisible()
        .group_hover("card", |s| s.visible())
}

/// The three-dots button, shown while the pointer is over its card; `extra` items go
/// into the menu after "Save to playlist…".
fn more_button_with(id: SharedString, v: &VideoItem, extra: Vec<MenuItem>, cx: &App) -> Stateful<Div> {
    let p = pal(cx);
    let v = v.clone();
    div()
        .id(id)
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size_8()
        .rounded_full()
        .cursor_pointer()
        .invisible()
        .group_hover("card", |s| s.visible())
        .hover(move |s| s.bg(p.hover))
        .child(icon("ellipsis-vertical").size_4().text_color(p.text))
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .on_click(move |ev, window, cx| {
            cx.stop_propagation();
            open_menu(ev.position(), menu_with(&v, &extra), window, cx);
        })
}

fn watch_route(v: &VideoItem) -> Route {
    match &v.playlist_id {
        // a show's own list ("OL…") plays the latest episode with the episodes queued
        Some(list) if list.starts_with("OL") => Route::Watch { id: v.id.clone(), playlist: Some(list.clone()), start: None },
        // any other show opens its page, a list of episodes, like on YouTube
        Some(list) => Route::Playlist(list.clone()),
        None => Route::Watch { id: v.id.clone(), playlist: None, start: None },
    }
}

fn video_title(title: String) -> Stateful<Div> {
    let full_title = SharedString::from(title.clone());
    let mut h = std::collections::hash_map::DefaultHasher::new();
    std::hash::Hash::hash(&title, &mut h);
    let id = format!("video-title-{:x}", std::hash::Hasher::finish(&h));
    div()
        .id("video-title")
        .line_clamp(2)
        .tooltip(move |window, cx| gpui_kit::component::tooltip::Tooltip::new(full_title.clone()).max_w(px(420.)).build(window, cx))
        .child(crate::ui::widgets::selectable_text(id, title))
}

fn middle_click_tab(route: Route) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
    move |event, window, cx| {
        if let ClickEvent::Mouse(click) = event {
            if click.down.button == MouseButton::Middle && click.up.button == MouseButton::Middle {
                cx.stop_propagation();
                crate::ui::app::open_in_new_tab(route.clone(), None, None, false, window, cx);
            }
        }
    }
}

/// Opens a channel link: left click in place, a middle click (or Ctrl+click)
/// in a new tab. Does nothing when the video has no channel id.
pub fn open_channel(route: Option<Route>, name: &str, ev: &ClickEvent, window: &mut Window, cx: &mut App) {
    if let Some(route) = route {
        cx.stop_propagation();
        activate(route, Some(name.to_string()), None, ev, window, cx);
    }
}

// ───────────────────────── grid card (home / subscriptions / channel) ─────────────────────────

/// Starts resolving a video's streams when the pointer rests on its thumbnail,
/// so playback begins almost immediately on click.
fn prefetch_hover(id: &str) -> impl Fn(&bool, &mut Window, &mut App) + 'static {
    let id = id.to_string();
    move |hovered, _, cx| {
        if *hovered {
            crate::api::streams::prefetch_on_hover(&id);
        }
        crate::player::preview::hover(&id, *hovered, cx);
    }
}

pub fn video_card(v: &VideoItem, width: Pixels, show_channel: bool, cx: &mut App) -> AnyElement {
    if v.is_short {
        return shorts_card(v, width.min(px(240.)), cx);
    }
    let p = pal(cx);
    let (title, thumb) = branded(v, cx);
    let tab_title = title.clone();
    let h = width * (9. / 16.);
    let route = watch_route(v);
    let route_aux = route.clone();
    let title_aux = tab_title.clone();
    let channel = Some(crate::ui::app::TabChannel::from(v));
    let channel_aux = channel.clone();
    let channel_route = v.channel_id.clone().map(Route::Channel);
    let meta = meta_line(v);
    let show_avatar = show_channel && !store::settings_snapshot().hide_channel_avatars;
    div()
        .id(SharedString::from(format!("vc-{}", v.id)))
        .on_hover(prefetch_hover(&v.id))
        .relative()
        .flex()
        .flex_col()
        .w(width)
        .gap_3()
        .cursor_pointer()
        .group("card")
        .on_click(move |ev, window, cx| activate(route.clone(), Some(tab_title.clone()), channel.clone(), ev, window, cx))
        .on_aux_click(move |ev, window, cx| activate(route_aux.clone(), Some(title_aux.clone()), channel_aux.clone(), ev, window, cx))
        .child(thumbnail(v, thumb, width, h, px(12.), cx))
        .child(
            div()
                .flex()
                .gap_3()
                .w_full()
                .when(show_avatar, |d| {
                    let (cr1, cr2) = (channel_route.clone(), channel_route.clone());
                    let (n1, n2) = (v.channel_name.clone(), v.channel_name.clone());
                    d.child(
                        div()
                            .id(SharedString::from(format!("va-{}", v.id)))
                            .flex_none()
                            .self_start()
                            .rounded_full()
                            .border_1()
                            .border_color(p.border.opacity(0.0))
                            .hover(move |s| s.border_color(p.text2))
                            .on_click(move |ev, window, cx| open_channel(cr1.clone(), &n1, ev, window, cx))
                            .on_aux_click(move |ev, window, cx| {
                                if ev.is_middle_click() {
                                    open_channel(cr2.clone(), &n2, ev, window, cx);
                                }
                            })
                            .child(avatar(v.channel_avatar.as_deref(), px(36.), &v.channel_name, cx)),
                    )
                })
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .flex_1()
                        .min_w_0()
                        .gap_1()
                        .child(
                            video_title(title)
                                .text_base()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(p.text),
                        )
                        .when(show_channel && !v.channel_name.is_empty(), |d| {
                            let (cr1, cr2) = (channel_route.clone(), channel_route.clone());
                            let (n1, n2) = (v.channel_name.clone(), v.channel_name.clone());
                            d.child(
                                div()
                                    .id(SharedString::from(format!("vn-{}", v.id)))
                                    .text_sm()
                                    .text_color(p.text2)
                                    .hover(move |s| s.text_color(p.text))
                                    .truncate()
                                    .on_click(move |ev, window, cx| open_channel(cr1.clone(), &n1, ev, window, cx))
                                    .on_aux_click(move |ev, window, cx| {
                                        if ev.is_middle_click() {
                                            open_channel(cr2.clone(), &n2, ev, window, cx);
                                        }
                                    })
                                    .child(v.channel_name.clone()),
                            )
                        })
                        .child(div().text_sm().text_color(p.text2).truncate().child(meta)),
                )
                .child(more_button(SharedString::from(format!("vm-{}", v.id)), v, cx)),
        )
        .into_any_element()
}

pub fn shorts_card(v: &VideoItem, width: Pixels, cx: &mut App) -> AnyElement {
    let p = pal(cx);
    let (title, thumb) = branded(v, cx);
    let tab_title = title.clone();
    let title_aux = tab_title.clone();
    let id = v.id.clone();
    let route = if store::settings_snapshot().shorts_in_player {
        Route::Watch { id: id.clone(), playlist: None, start: None }
    } else {
        Route::Shorts(Some(id.clone()))
    };
    let route_aux = route.clone();
    let channel = Some(crate::ui::app::TabChannel::from(v));
    let channel_aux = channel.clone();
    let meta = meta_line(v);
    let new = is_new(v);
    let h = width * (16. / 9.);
    div()
        .id(SharedString::from(format!("sc-{}", v.id)))
        .relative()
        .flex()
        .flex_col()
        .w(width)
        .gap_2()
        .cursor_pointer()
        .on_click(move |ev, window, cx| activate(route.clone(), Some(tab_title.clone()), channel.clone(), ev, window, cx))
        .on_aux_click(move |ev, window, cx| activate(route_aux.clone(), Some(title_aux.clone()), channel_aux.clone(), ev, window, cx))
        .child(thumbnail(v, thumb, width, h, px(12.), cx))
        .when(new, |d| {
            d.child(
                div()
                    .absolute()
                    .top_2()
                    .left_2()
                    .px_2()
                    .py_0p5()
                    .rounded_md()
                    .bg(white())
                    .text_xs()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(Hsla::from(rgb(0x0f0f0f)))
                    .child("New"),
            )
        })
        .child(
            div()
                .flex()
                .gap_1()
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .flex_1()
                        .min_w_0()
                        .child(
                            div()
                                .text_sm()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(p.text)
                                .line_clamp(2)
                                .child(crate::ui::widgets::selectable_text(format!("sct-{}", v.id), title)),
                        )
                        .when(!meta.is_empty(), |d| d.child(div().text_xs().text_color(p.text2).child(meta))),
                )
                .child(more_button(SharedString::from(format!("sm-{}", v.id)), v, cx)),
        )
        .into_any_element()
}

// ───────────────────────── list row (search results) ─────────────────────────

pub fn video_row(v: &VideoItem, thumb_w: Pixels, cx: &mut App) -> AnyElement {
    let p = pal(cx);
    let (title, thumb) = branded(v, cx);
    let tab_title = title.clone();
    let route = watch_route(v);
    let route_aux = route.clone();
    let title_aux = tab_title.clone();
    let channel = Some(crate::ui::app::TabChannel::from(v));
    let channel_aux = channel.clone();
    let channel_route = v.channel_id.clone().map(Route::Channel);
    let meta = meta_line(v);
    div()
        .id(SharedString::from(format!("vr-{}", v.id)))
        .on_hover(prefetch_hover(&v.id))
        .relative()
        .flex()
        .gap_4()
        .w_full()
        .cursor_pointer()
        .on_click(move |ev, window, cx| activate(route.clone(), Some(tab_title.clone()), channel.clone(), ev, window, cx))
        .on_aux_click(move |ev, window, cx| activate(route_aux.clone(), Some(title_aux.clone()), channel_aux.clone(), ev, window, cx))
        .child(thumbnail(v, thumb, thumb_w, thumb_w * (9. / 16.), px(12.), cx))
        .child(
            div()
                .flex()
                .flex_col()
                .flex_1()
                .min_w_0()
                .gap_1()
                .child(
                    div()
                        .flex()
                        .gap_2()
                        .child(video_title(title).flex_1().text_lg().text_color(p.text))
                        .child(more_button(SharedString::from(format!("vrm-{}", v.id)), v, cx)),
                )
                .child(div().text_xs().text_color(p.text2).child(meta))
                .when(!v.channel_name.is_empty(), |d| {
                    let (cr1, cr2) = (channel_route.clone(), channel_route.clone());
                    let (n1, n2) = (v.channel_name.clone(), v.channel_name.clone());
                    d.child(
                        div()
                            .id(SharedString::from(format!("vrc-{}", v.id)))
                            .flex()
                            .items_center()
                            .gap_2()
                            .py_2()
                            .text_xs()
                            .text_color(p.text2)
                            .hover(move |s| s.text_color(p.text))
                            .on_click(move |ev, window, cx| open_channel(cr1.clone(), &n1, ev, window, cx))
                            .on_aux_click(move |ev, window, cx| {
                                if ev.is_middle_click() {
                                    open_channel(cr2.clone(), &n2, ev, window, cx);
                                }
                            })
                            .child(
                                div()
                                    .flex_none()
                                    .self_start()
                                    .rounded_full()
                                    .border_1()
                                    .border_color(p.border.opacity(0.0))
                                    .hover(move |s| s.border_color(p.text2))
                                    .child(avatar(v.channel_avatar.as_deref(), px(24.), &v.channel_name, cx)),
                            )
                            .child(v.channel_name.clone()),
                    )
                })
                .when_some(v.description_snippet.clone(), |d, s| {
                    d.child(div().text_xs().text_color(p.text2).line_clamp(2).child(s))
                }),
        )
        .into_any_element()
}

/// Compact row used for related videos / queues.
pub fn compact_row(v: &VideoItem, active: bool, on_click: Option<Arc<dyn Fn(&mut Window, &mut App)>>, cx: &mut App) -> AnyElement {
    compact_row_with(v, active, on_click, Vec::new(), cx)
}

/// `compact_row` with extra items in the video's menu.
pub fn compact_row_with(v: &VideoItem, active: bool, on_click: Option<Arc<dyn Fn(&mut Window, &mut App)>>, extra: Vec<MenuItem>, cx: &mut App) -> AnyElement {
    let p = pal(cx);
    let (title, thumb) = branded(v, cx);
    let thumb = if thumb == v.thumbnail {
        v.compact_thumbnail.clone().unwrap_or(thumb)
    } else {
        thumb
    };
    let route = watch_route(v);
    let route_aux = route.clone();
    let tab_title = title.clone();
    let title_aux = tab_title.clone();
    let channel = Some(crate::ui::app::TabChannel::from(v));
    let channel_aux = channel.clone();
    let channel_route = v.channel_id.clone().map(Route::Channel);
    let cname = v.channel_name.clone();
    let mut cname_el = div()
        .id(SharedString::from(format!("crc-{}", v.id)))
        .text_xs()
        .text_color(p.text2)
        .truncate();
    if let Some(cr) = channel_route {
        let (cr1, cr2) = (cr.clone(), cr);
        let (n1, n2) = (cname.clone(), cname.clone());
        cname_el = cname_el
            .hover(move |s| s.text_color(p.text))
            .on_click(move |ev, window, cx| open_channel(Some(cr1.clone()), &n1, ev, window, cx))
            .on_aux_click(move |ev, window, cx| {
                if ev.is_middle_click() {
                    open_channel(Some(cr2.clone()), &n2, ev, window, cx);
                }
            });
    }
    div()
        .id(SharedString::from(format!("cr-{}", v.id)))
        .on_hover(prefetch_hover(&v.id))
        .flex()
        .gap_2()
        .w_full()
        .p_1()
        .rounded_lg()
        .cursor_pointer()
        .group("card")
        .when(active, |d| d.bg(p.hover))
        .hover(move |s| s.bg(p.surface))
        .on_click(move |ev, window, cx| match &on_click {
            Some(f) => f(window, cx),
            None => activate(route.clone(), Some(tab_title.clone()), channel.clone(), ev, window, cx),
        })
        .on_aux_click(move |ev, window, cx| activate(route_aux.clone(), Some(title_aux.clone()), channel_aux.clone(), ev, window, cx))
        .child(thumbnail(v, thumb, px(168.), px(94.), px(8.), cx))
        .child(
            div()
                .flex()
                .flex_col()
                .flex_1()
                .min_w_0()
                .gap_1()
                .child(
                    div()
                        .id(SharedString::from(format!("crt-title-{}", v.id)))
                        .text_sm()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(p.text)
                        .line_clamp(2)
                        .tooltip({
                            let full_title = SharedString::from(title.clone());
                            move |window, cx| gpui_kit::component::tooltip::Tooltip::new(full_title.clone()).max_w(px(420.)).build(window, cx)
                        })
                        .child(crate::ui::widgets::selectable_text(format!("crt-{}", v.id), title)),
                )
                .child(cname_el.child(v.channel_name.clone()))
                .child(div().text_xs().text_color(p.text2).truncate().child(meta_line(v))),
        )
        .child(more_button_with(SharedString::from(format!("crm-{}", v.id)), v, extra, cx))
        .into_any_element()
}

// ───────────────────────── channel & playlist ─────────────────────────

pub fn channel_row(c: &ChannelItem, cx: &mut App) -> AnyElement {
    let p = pal(cx);
    let id = c.id.clone();
    let subscribed = store::is_subscribed(&c.id);
    let c2 = c.clone();
    div()
        .id(SharedString::from(format!("ch-{}", c.id)))
        .flex()
        .items_center()
        .gap_4()
        .w_full()
        .py_2()
        .cursor_pointer()
        .on_click(move |_, window, cx| navigate(Route::Channel(id.clone()), window, cx))
        .child(div().w(px(360.)).flex().justify_center().child(avatar(c.avatar.as_deref(), px(136.), &c.name, cx)))
        .child(
            div()
                .flex()
                .flex_col()
                .flex_1()
                .gap_1()
                .child(div().text_lg().text_color(p.text).child(c.name.clone()))
                .child(
                    div().text_xs().text_color(p.text2).child(
                        [c.handle.clone(), c.subscribers_text.clone().filter(|_| !store::settings_snapshot().hide_subscriber_counts), c.video_count_text.clone()]
                            .into_iter()
                            .flatten()
                            .collect::<Vec<_>>()
                            .join(" • "),
                    ),
                )
                .when_some(c.description.clone(), |d, s| d.child(div().text_xs().text_color(p.text2).line_clamp(2).child(s))),
        )
        .child(subscribe_button(SharedString::from(format!("chs-{}", c.id)), &c2, subscribed, cx))
        .into_any_element()
}

/// Mirrors a subscribe/unsubscribe to the signed-in YouTube account.
pub fn sync_subscription(channel_id: String, on: bool, cx: &mut App) {
    if !crate::api::auth::signed_in() || channel_id.is_empty() {
        return;
    }
    cx.spawn(async move |cx| {
        let res = blocking(move || crate::api::auth::subscribe(&channel_id, on)).await;
        if res.is_err() {
            let _ = cx.update(|cx| toast(cx, t("Couldn't update the subscription on your YouTube account")));
        }
    })
    .detach();
}

pub fn subscribe_button(id: SharedString, c: &ChannelItem, subscribed: bool, cx: &App) -> AnyElement {
    let p = pal(cx);
    let c = c.clone();
    div()
        .id(id)
        .flex()
        .flex_none()
        .items_center()
        .gap_2()
        .h_9()
        .px_4()
        .rounded_full()
        .cursor_pointer()
        .text_sm()
        .font_weight(FontWeight::MEDIUM)
        .when(subscribed, |d| d.bg(p.chip).text_color(p.text).hover(move |s| s.bg(p.hover)).child(icon("bell").size_4()).child(t("Subscribed")))
        .when(!subscribed, |d| d.bg(p.chip_active_bg).text_color(p.chip_active_fg).child(t("Subscribe")))
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .on_click(move |_, _, cx| {
            cx.stop_propagation();
            let on = !store::is_subscribed(&c.id);
            if on {
                store::subscribe(&c.id, &c.name, c.avatar.as_deref());
                toast(cx, tf!("Subscribed to {0}", c.name));
            } else {
                store::unsubscribe(&c.id);
                toast(cx, tf!("Unsubscribed from {0}", c.name));
            }
            sync_subscription(c.id.clone(), on, cx);
            cx.refresh_windows();
        })
        .into_any_element()
}

pub fn channel_card(c: &ChannelItem, width: Pixels, cx: &mut App) -> AnyElement {
    let p = pal(cx);
    let id = c.id.clone();
    let subscribed = store::is_subscribed(&c.id);
    div()
        .id(SharedString::from(format!("cc-{}", c.id)))
        .flex()
        .flex_col()
        .items_center()
        .gap_2()
        .w(width)
        .py_4()
        .cursor_pointer()
        .on_click(move |_, window, cx| navigate(Route::Channel(id.clone()), window, cx))
        .child(avatar(c.avatar.as_deref(), px(104.), &c.name, cx))
        .child(div().text_base().text_color(p.text).text_center().line_clamp(1).child(c.name.clone()))
        .when_some(c.subscribers_text.clone().filter(|_| !store::settings_snapshot().hide_subscriber_counts), |d, s| d.child(div().text_xs().text_color(p.text2).child(s)))
        .child(subscribe_button(SharedString::from(format!("ccs-{}", c.id)), c, subscribed, cx))
        .into_any_element()
}

pub fn playlist_card(pl: &PlaylistItem, width: Pixels, pin: Option<bool>, cx: &mut App) -> AnyElement {
    let p = pal(cx);
    let id = pl.id.clone();
    let h = width * (9. / 16.);
    let thumb = playlist_thumb(pl.thumbnail.clone(), pl.video_count_text.clone(), width, h, cx);
    let thumb = match pin {
        Some(pinned) => {
            let item = pl.clone();
            div()
                .relative()
                .child(thumb)
                .child(
                    div()
                        .absolute()
                        .top_2()
                        .right_2()
                        .child(
                            icon_square(SharedString::from(format!("pin-{}", pl.id)), if pinned { "pin" } else { "pin-off" })
                                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                                .on_click(move |_, _, cx| {
                                    cx.stop_propagation();
                                    store::set_playlist_pinned(&item, !pinned);
                                    cx.refresh_windows();
                                }),
                        ),
                )
        }
        None => thumb,
    };
    div()
        .id(SharedString::from(format!("pc-{}", pl.id)))
        .flex()
        .flex_col()
        .w(width)
        .gap_3()
        .cursor_pointer()
        .on_click(move |_, window, cx| navigate(Route::Playlist(id.clone()), window, cx))
        .child(thumb)
        .child(
            div()
                .flex()
                .flex_col()
                .gap_1()
                .child(div().text_base().font_weight(FontWeight::SEMIBOLD).text_color(p.text).line_clamp(2).child(pl.title.clone()))
                .when_some(pl.channel_name.clone(), |d, c| d.child(div().text_sm().text_color(p.text2).truncate().child(c)))
                .child(div().text_sm().text_color(p.text2).child(t("View full playlist"))),
        )
        .into_any_element()
}

pub fn playlist_thumb(thumb: Option<String>, count: Option<String>, w: Pixels, h: Pixels, cx: &App) -> Div {
    let p = pal(cx);
    div()
        .relative()
        .w(w)
        .h(h)
        .pt_2()
        .child(
            div()
                .absolute()
                .top_0()
                .left(px(12.))
                .right(px(12.))
                .h_4()
                .rounded_t_lg()
                .bg(p.hover),
        )
        .child(
            div()
                .relative()
                .size_full()
                .rounded_xl()
                .overflow_hidden()
                .bg(p.surface)
                .when_some(thumb, |d, t| d.child(img(SharedString::from(t)).size_full().rounded_xl().object_fit(ObjectFit::Cover)))
                .child(
                    div()
                        .absolute()
                        .bottom_1()
                        .right_1()
                        .flex()
                        .items_center()
                        .gap_1()
                        .px_1()
                        .rounded_sm()
                        .bg(hsla(0., 0., 0., 0.8))
                        .text_xs()
                        .text_color(white())
                        .child(icon("list-video").size_3().text_color(white()))
                        .child(count.unwrap_or_default()),
                ),
        )
}

pub fn playlist_row(pl: &PlaylistItem, cx: &mut App) -> AnyElement {
    let p = pal(cx);
    let id = pl.id.clone();
    div()
        .id(SharedString::from(format!("pr-{}", pl.id)))
        .flex()
        .gap_4()
        .w_full()
        .cursor_pointer()
        .on_click(move |_, window, cx| navigate(Route::Playlist(id.clone()), window, cx))
        .child(playlist_thumb(pl.thumbnail.clone(), pl.video_count_text.clone(), px(360.), px(202.), cx))
        .child(
            div()
                .flex()
                .flex_col()
                .gap_1()
                .flex_1()
                .child(div().text_lg().text_color(p.text).line_clamp(2).child(pl.title.clone()))
                .when_some(pl.channel_name.clone(), |d, c| d.child(div().text_xs().text_color(p.text2).child(c)))
                .child(div().text_xs().text_color(p.text2).font_weight(FontWeight::MEDIUM).child(t("View full playlist"))),
        )
        .into_any_element()
}

/// Renders any item in a grid.
pub fn grid_item(item: &Item, width: Pixels, show_channel: bool, cx: &mut App) -> AnyElement {
    match item {
        Item::Video(v) => video_card(v, width, show_channel, cx),
        Item::Channel(c) => channel_card(c, width, cx),
        Item::Playlist(p) => playlist_card(p, width, None, cx),
    }
}

/// Grid layout: computes columns from available width.
pub fn grid(items: Vec<AnyElement>, _avail: Pixels) -> Div {
    div().flex().flex_wrap().gap_x_4().gap_y(grid_row_gap()).w_full().children(items)
}

pub fn grid_row_gap() -> Pixels {
    px(match store::settings_snapshot().density.as_str() {
        "compact" => 20.,
        "comfortable" => 48.,
        _ => 36.,
    })
}

pub fn grid_columns(avail: Pixels, min_card: f32, gap: Pixels) -> (usize, Pixels) {
    let cfg = store::settings_snapshot().grid_columns as usize;
    let gap: f32 = gap.into();
    let w: f32 = avail.into();
    let cols = if cfg > 0 { cfg } else { (((w + gap) / (min_card + gap)).floor() as usize).clamp(1, 6) };
    let card = (w - gap * (cols as f32 - 1.0)) / cols as f32;
    (cols, px(card.floor() - 1.0))
}
