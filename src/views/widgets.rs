use crate::{
    app::Bench,
    components::{button, icon, section},
    views::menu::platform,
};
use fedibelt_sdk::{ConnectionState, Protocol};
use gpui::{prelude::*, *};
pub fn render(b: &Bench, cx: &mut Context<Bench>) -> impl IntoElement {
    let t = b.theme();
    let selected = b
        .selected
        .as_ref()
        .and_then(|id| b.posts.iter().find(|p| &p.id == id));
    div()
        .w(px(b.prefs.widget_width))
        .flex_shrink_0()
        .h_full()
        .bg(t.panel)
        .flex()
        .flex_col()
        .child(
            div()
                .h(px(54.))
                .px_3()
                .border_b_1()
                .border_color(t.line)
                .flex()
                .items_center()
                .justify_between()
                .child(div().font_weight(FontWeight::SEMIBOLD).child("Inspector"))
                .child(
                    button("collapse-widgets", "", t)
                        .child(icon("right", t))
                        .on_click(cx.listener(|b, _, _, cx| {
                            b.prefs.widgets_visible = false;
                            b.save();
                            cx.notify()
                        })),
                ),
        )
        .child(
            div()
                .id("widgets-scroll")
                .flex_1()
                .overflow_y_scroll()
                .flex()
                .flex_col()
                .child(
                    div()
                        .p_3()
                        .border_b_1()
                        .border_color(t.line)
                        .child(
                            button("context-toggle", "Context", t)
                                .w_full()
                                .justify_between()
                                .child(icon(
                                    if b.prefs.context_open {
                                        "down"
                                    } else {
                                        "right"
                                    },
                                    t,
                                ))
                                .on_click(cx.listener(|b, _, _, cx| {
                                    b.prefs.context_open = !b.prefs.context_open;
                                    b.save();
                                    cx.notify()
                                })),
                        )
                        .when(b.prefs.context_open, |d| {
                            d.child(if let Some(p) = selected {
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap_2()
                                    .pt_3()
                                    .child(
                                        div()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .child(p.author.display_name.clone()),
                                    )
                                    .child(
                                        div()
                                            .text_color(t.muted)
                                            .child(format!("@{}", p.author.id.remote_id)),
                                    )
                                    .child(section("SOURCE", t))
                                    .child(platform(p.id.protocol))
                                    .child(section("POST ID", t))
                                    .child(
                                        div()
                                            .text_size(px(11.))
                                            .text_color(t.muted)
                                            .child(p.id.remote_id.clone()),
                                    )
                                    .child(section("PUBLISHED", t))
                                    .child(p.published_at.clone())
                            } else {
                                div()
                                    .pt_3()
                                    .text_color(t.muted)
                                    .text_size(px(12.))
                                    .child("Select a post to inspect its author and source.")
                            })
                        }),
                )
                .child(
                    div()
                        .p_3()
                        .border_b_1()
                        .border_color(t.line)
                        .child(
                            button("connections-toggle", "Connections", t)
                                .w_full()
                                .justify_between()
                                .child(icon(
                                    if b.prefs.connections_open {
                                        "down"
                                    } else {
                                        "right"
                                    },
                                    t,
                                ))
                                .on_click(cx.listener(|b, _, _, cx| {
                                    b.prefs.connections_open = !b.prefs.connections_open;
                                    b.save();
                                    cx.notify()
                                })),
                        )
                        .when(b.prefs.connections_open, |d| {
                            d.children(b.service.client.sources().iter().map(|s| {
                                let (label, color) = match b.statuses.get(&s.id) {
                                    Some(ConnectionState::Connected) => ("Connected", t.good),
                                    Some(ConnectionState::Disconnected { .. }) => {
                                        ("Failed", t.error)
                                    }
                                    Some(ConnectionState::Reconnecting { .. }) => {
                                        ("Rate limited", t.error)
                                    }
                                    None if b.failures.contains(&s.id) => ("Unavailable", t.error),
                                    None => ("Waiting", t.muted),
                                };
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .py_2()
                                    .child(div().size(px(6.)).rounded(px(3.)).bg(color))
                                    .child(
                                        div()
                                            .flex_1()
                                            .text_size(px(12.))
                                            .child(s.id.trim_start_matches("demo-").to_owned()),
                                    )
                                    .child(div().text_color(color).text_size(px(11.)).child(label))
                            }))
                        }),
                )
                .child(
                    div()
                        .p_3()
                        .child(
                            button("filters-toggle", "Quick filters", t)
                                .w_full()
                                .justify_between()
                                .child(icon(
                                    if b.prefs.filters_open {
                                        "down"
                                    } else {
                                        "right"
                                    },
                                    t,
                                ))
                                .on_click(cx.listener(|b, _, _, cx| {
                                    b.prefs.filters_open = !b.prefs.filters_open;
                                    b.save();
                                    cx.notify()
                                })),
                        )
                        .when(b.prefs.filters_open, |d| {
                            d.child(
                                div()
                                    .pt_3()
                                    .child(section("PLATFORM", t))
                                    .child(
                                        div().flex().flex_wrap().gap_1().pt_2().children(
                                            [
                                                None,
                                                Some(Protocol::Mastodon),
                                                Some(Protocol::Misskey),
                                                Some(Protocol::Atproto),
                                                Some(Protocol::Nostr),
                                                Some(Protocol::Pixelfed),
                                                Some(Protocol::Lemmy),
                                            ]
                                            .into_iter()
                                            .map(|p| {
                                                let label = p.map(platform).unwrap_or("All");
                                                button(label, label, t)
                                                    .border_1()
                                                    .border_color(t.line)
                                                    .when(b.platform == p, |d| {
                                                        d.bg(t.selected).text_color(t.accent)
                                                    })
                                                    .on_click(cx.listener(move |b, _, _, cx| {
                                                        b.platform = p;
                                                        b.filter();
                                                        cx.notify()
                                                    }))
                                            }),
                                        ),
                                    )
                                    .child(
                                        button(
                                            "media-filter",
                                            if b.media_only {
                                                "✓  Media only"
                                            } else {
                                                "□  Media only"
                                            },
                                            t,
                                        )
                                        .w_full()
                                        .justify_start()
                                        .on_click(
                                            cx.listener(|b, _, _, cx| {
                                                b.media_only = !b.media_only;
                                                b.filter();
                                                cx.notify()
                                            }),
                                        ),
                                    )
                                    .child(
                                        button(
                                            "repost-filter",
                                            if b.hide_reposts {
                                                "✓  Hide reposts"
                                            } else {
                                                "□  Hide reposts"
                                            },
                                            t,
                                        )
                                        .w_full()
                                        .justify_start()
                                        .on_click(
                                            cx.listener(|b, _, _, cx| {
                                                b.hide_reposts = !b.hide_reposts;
                                                b.filter();
                                                cx.notify()
                                            }),
                                        ),
                                    ),
                            )
                        }),
                ),
        )
}
