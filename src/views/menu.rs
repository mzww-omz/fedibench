use crate::{
    app::{Bench, View},
    components::{button, icon, section},
    theme::Theme,
};
use fedibelt_sdk::Protocol;
use gpui::{prelude::*, *};
pub fn platform(p: Protocol) -> &'static str {
    match p {
        Protocol::Mastodon => "Mastodon",
        Protocol::Misskey => "Misskey",
        Protocol::Atproto => "Bluesky",
        Protocol::Nostr => "Nostr",
        Protocol::Pixelfed => "Pixelfed",
        Protocol::Lemmy => "Lemmy",
    }
}
pub fn row(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    glyph: &'static str,
    selected: bool,
    t: Theme,
) -> Stateful<Div> {
    div()
        .id(id)
        .flex()
        .items_center()
        .gap_2()
        .h(px(34.))
        .px_2()
        .rounded(px(3.))
        .when(selected, |d| {
            d.bg(t.selected)
                .text_color(t.accent)
                .font_weight(FontWeight::MEDIUM)
        })
        .hover(move |d| d.bg(t.hover))
        .cursor_pointer()
        .focusable()
        .tab_stop(true)
        .focus(move |d| d.border_1().border_color(t.accent))
        .child(icon(glyph, t))
        .child(label.into())
}
pub fn render(b: &Bench, cx: &mut Context<Bench>) -> impl IntoElement {
    let t = b.theme();
    div()
        .w(px(b.prefs.menu_width))
        .flex_shrink_0()
        .h_full()
        .bg(t.panel)
        .flex()
        .flex_col()
        .child(
            div()
                .h(px(54.))
                .px_3()
                .flex()
                .items_center()
                .justify_between()
                .border_b_1()
                .border_color(t.line)
                .child(
                    div()
                        .font_weight(FontWeight::BOLD)
                        .text_size(px(18.))
                        .child("Fedibench"),
                )
                .child(
                    button("collapse-menu", "", t)
                        .child(icon("left", t))
                        .on_click(cx.listener(|b, _, _, cx| {
                            b.prefs.menu_visible = false;
                            b.save();
                            cx.notify()
                        })),
                ),
        )
        .child(
            div()
                .id("menu-scroll")
                .flex_1()
                .overflow_y_scroll()
                .p_3()
                .flex()
                .flex_col()
                .gap_1()
                .child(section("WORKSPACE", t))
                .children(
                    [
                        (View::Home, "home"),
                        (View::Notifications, "bell"),
                        (View::Search, "search"),
                        (View::Bookmarks, "bookmark"),
                    ]
                    .into_iter()
                    .map(|(v, i)| {
                        row(v.name(), v.name(), i, b.view == v && b.account.is_none(), t)
                            .on_click(cx.listener(move |b, _, _, cx| b.navigate(v, None, cx)))
                    }),
                )
                .child(
                    div()
                        .mt_5()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(section("ACCOUNTS", t))
                        .child(
                            button("add-account", "", t)
                                .child(icon("plus", t))
                                .on_click(cx.listener(|b, _, _, cx| {
                                    b.navigate(View::Settings, None, cx);
                                })),
                        ),
                )
                .child(
                    row(
                        "combined",
                        "Combined timeline",
                        "panel",
                        b.view == View::Home && b.account.is_none(),
                        t,
                    )
                    .on_click(cx.listener(|b, _, _, cx| b.navigate(View::Home, None, cx))),
                )
                .children(b.accounts.iter().map(|a| {
                    let id = a.id.clone();
                    let selected = b.account.as_ref() == Some(&id);
                    div()
                        .pt_3()
                        .child(section(platform(a.source.protocol), t))
                        .child(
                            row(
                                SharedString::from(id.clone()),
                                a.remote_id.clone(),
                                "home",
                                selected,
                                t,
                            )
                            .on_click(cx.listener(
                                move |b, _, _, cx| b.navigate(View::Home, Some(id.clone()), cx),
                            )),
                        )
                })),
        )
        .child(
            div()
                .p_3()
                .border_t_1()
                .border_color(t.line)
                .child(
                    row(
                        "settings",
                        "Settings",
                        "settings",
                        b.view == View::Settings,
                        t,
                    )
                    .on_click(cx.listener(|b, _, _, cx| b.navigate(View::Settings, None, cx))),
                )
                .child(
                    div()
                        .mt_2()
                        .flex()
                        .items_center()
                        .gap_2()
                        .text_size(px(11.))
                        .text_color(t.muted)
                        .child(div().size(px(6.)).rounded(px(3.)).bg(t.good))
                        .child(if b.service.demo_mode {
                            "Offline demo · SDK 0.2.0"
                        } else {
                            "Live · SDK 0.2.0"
                        }),
                ),
        )
}

/// Keep navigation available when the full account sidebar cannot fit.
pub fn compact(b: &Bench, cx: &mut Context<Bench>) -> impl IntoElement {
    let t = b.theme();
    div()
        .w(px(48.))
        .h_full()
        .flex_shrink_0()
        .bg(t.panel)
        .border_r_1()
        .border_color(t.line)
        .flex()
        .flex_col()
        .items_center()
        .gap_2()
        .py_3()
        .child(
            button("rail-collapse", "", t)
                .child(icon("left", t))
                .on_click(cx.listener(|b, _, _, cx| {
                    b.prefs.menu_visible = false;
                    b.save();
                    cx.notify()
                })),
        )
        .children(
            [
                (View::Home, "home"),
                (View::Notifications, "bell"),
                (View::Search, "search"),
                (View::Bookmarks, "bookmark"),
            ]
            .into_iter()
            .map(|(view, glyph)| {
                button(view.name(), "", t)
                    .size(px(34.))
                    .when(b.view == view, |d| d.bg(t.selected))
                    .child(icon(glyph, t))
                    .on_click(cx.listener(move |b, _, _, cx| b.navigate(view, None, cx)))
            }),
        )
        .child(div().flex_1())
        .child(
            button("rail-settings", "", t)
                .child(icon("settings", t))
                .on_click(cx.listener(|b, _, _, cx| b.navigate(View::Settings, None, cx))),
        )
}
