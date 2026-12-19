use crate::{
    app::{Bench, MediaState, View},
    components::{button, icon, section},
    views::menu::platform,
};
use fedibelt_sdk::{Post, PostAction};
use gpui::{prelude::*, *};
pub fn render(
    b: &Bench,
    cx: &mut Context<Bench>,
    menu_visible: bool,
    inspector_fits: bool,
) -> impl IntoElement {
    let t = b.theme();
    let weak = cx.weak_entity();
    let list_state = b.list.clone();
    div()
        .flex_1()
        .min_w_0()
        .h_full()
        .flex()
        .flex_col()
        .child(toolbar(b, cx, menu_visible, inspector_fits))
        .when(!inspector_fits && b.compact_filters, |d| {
            d.child(
                div()
                    .p_3()
                    .bg(t.panel)
                    .border_b_1()
                    .border_color(t.line)
                    .child(crate::views::widgets::filters(b, cx)),
            )
        })
        .when(!b.failures.is_empty() && b.view == View::Home, |d| {
            d.child(
                div()
                    .h(px(34.))
                    .flex_shrink_0()
                    .px_3()
                    .bg(t.panel)
                    .border_b_1()
                    .border_color(t.line)
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(div().text_size(px(11.)).text_color(t.error).child(format!(
                        "{} sources unavailable · other sources continue",
                        b.failures.len()
                    )))
                    .child(
                        button("retry", "Retry", t)
                            .on_click(cx.listener(|b, _, _, cx| b.load(true, cx))),
                    ),
            )
        })
        .when_some(b.message.clone(), |d, msg| {
            d.child(div().px_3().py_2().text_color(t.error).child(msg))
        })
        .when(!b.new_posts.is_empty() && b.view == View::Home, |d| {
            d.child(
                button(
                    "new-posts",
                    format!(
                        "{} new {} · Show",
                        b.new_posts.len(),
                        if b.new_posts.len() == 1 {
                            "post"
                        } else {
                            "posts"
                        }
                    ),
                    t,
                )
                .w_full()
                .bg(t.selected)
                .on_click(cx.listener(|b, _, _, cx| {
                    let mut new = std::mem::take(&mut b.new_posts);
                    new.retain(|post| !b.posts.iter().any(|p| p.id == post.id));
                    new.append(&mut b.posts);
                    new.truncate(2048);
                    b.posts = new;
                    b.filter();
                    b.list.scroll_to(ListOffset {
                        item_ix: 0,
                        offset_in_item: px(0.),
                    });
                    cx.notify()
                })),
            )
        })
        .when(b.compose, |d| d.child(compose(b, cx)))
        .when(b.view == View::Search, |d| d.child(search(b, cx)))
        .when(b.view == View::Settings, |d| d.child(settings(b, cx)))
        .when(b.view != View::Settings && b.visible.is_empty(), |d| {
            d.child(empty(b))
        })
        .when(b.view != View::Settings && !b.visible.is_empty(), |d| {
            d.child(
                list(list_state, move |i, _, cx| {
                    weak.update(cx, |b, cx| {
                        b.visible
                            .get(i)
                            .map(|index| post_row(b, &b.posts[*index], cx).into_any_element())
                            .unwrap_or_else(|| div().into_any_element())
                    })
                    .unwrap_or_else(|_| div().into_any_element())
                })
                .flex_1()
                .w_full(),
            )
        })
        .when(b.view == View::Home, |d| d.child(footer(b, cx)))
}
fn toolbar(
    b: &Bench,
    cx: &mut Context<Bench>,
    menu_visible: bool,
    inspector_fits: bool,
) -> impl IntoElement {
    let t = b.theme();
    let name = b
        .account
        .as_ref()
        .and_then(|id| b.accounts.iter().find(|a| &a.id == id))
        .map(|a| platform(a.source.protocol))
        .unwrap_or("Combined timeline");
    div()
        .h(px(54.))
        .flex_shrink_0()
        .px_3()
        .border_b_1()
        .border_color(t.line)
        .flex()
        .items_center()
        .gap_2()
        .when(!menu_visible, |d| {
            d.child(
                button("expand-menu", "", t)
                    .child(icon("panel", t))
                    .on_click(cx.listener(|b, _, _, cx| {
                        if b.prefs.menu_visible {
                            b.prefs.menu_width = 168.;
                        } else {
                            b.prefs.menu_visible = true;
                        }
                        b.save();
                        cx.notify()
                    })),
            )
        })
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .child(
                    div()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_size(px(17.))
                        .child(b.view.name()),
                )
                .when(b.view == View::Home, |d| {
                    d.child(div().text_size(px(11.)).text_color(t.muted).child(name))
                }),
        )
        .child(
            button("refresh", "", t)
                .child(icon("refresh", t))
                .on_click(cx.listener(|b, _, _, cx| b.load(true, cx))),
        )
        .child(
            button("filters", "", t)
                .child(icon("filter", t))
                .on_click(cx.listener(move |b, _, _, cx| {
                    if inspector_fits {
                        b.prefs.widgets_visible = !b.prefs.widgets_visible;
                        b.save();
                    } else {
                        b.compact_filters = !b.compact_filters;
                    }

                    cx.notify()
                })),
        )
        .child(
            button("compose", "New post", t)
                .bg(t.accent)
                .text_color(t.canvas)
                .hover(move |d| d.opacity(0.85))
                .on_click(cx.listener(|b, _, window, cx| {
                    b.compose = true;
                    b.reply_to = None;
                    b.draft_input.read(cx).focus_handle(cx).focus(window);
                    cx.notify()
                })),
        )
}
fn compose(b: &Bench, cx: &mut Context<Bench>) -> impl IntoElement {
    let t = b.theme();
    let account = b
        .reply_to
        .as_ref()
        .map(|(id, _)| id)
        .or(b.account.as_ref())
        .and_then(|id| b.accounts.iter().find(|a| &a.id == id))
        .or(b.accounts.first());
    let author = account
        .map(|a| format!("{} · {}", platform(a.source.protocol), a.remote_id))
        .unwrap_or_default();
    div()
        .p_4()
        .border_b_1()
        .border_color(t.line)
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(if b.reply_to.is_some() {
                            "Reply"
                        } else {
                            "New post"
                        }),
                )
                .child(
                    button("close-compose", "", t)
                        .child(icon("close", t))
                        .on_click(cx.listener(|b, _, _, cx| {
                            b.compose = false;
                            b.reply_to = None;
                            cx.notify()
                        })),
                ),
        )
        .child(div().text_size(px(11.)).text_color(t.muted).child(author))
        .child(
            div()
                .mt_3()
                .p_3()
                .min_h(px(100.))
                .border_1()
                .border_color(t.accent)
                .child(b.draft_input.clone()),
        )
        .child(
            div()
                .mt_3()
                .flex()
                .justify_between()
                .items_center()
                .child(
                    div()
                        .text_color(t.muted)
                        .child(format!("{} characters", b.draft.chars().count())),
                )
                .child(
                    button(
                        "publish",
                        if b.publishing {
                            "Publishing…"
                        } else {
                            "Publish"
                        },
                        t,
                    )
                    .bg(t.selected)
                    .text_color(t.accent)
                    .when(b.draft.trim().is_empty() || b.publishing, |d| {
                        d.opacity(0.5)
                    })
                    .on_click(cx.listener(|b, _, _, cx| b.publish(cx))),
                ),
        )
}
fn search(b: &Bench, cx: &mut Context<Bench>) -> impl IntoElement {
    let t = b.theme();
    div()
        .p_3()
        .flex()
        .items_center()
        .gap_2()
        .border_b_1()
        .border_color(t.line)
        .child(
            div()
                .p_2()
                .flex_1()
                .border_1()
                .border_color(t.accent)
                .child(b.search_input.clone()),
        )
        .child(button("run-search", "Search", t).on_click(cx.listener(|b, _, _, cx| b.search(cx))))
}
fn settings(b: &Bench, cx: &mut Context<Bench>) -> impl IntoElement {
    let t = b.theme();
    div().p_4().flex().flex_col().gap_3()
        .child(section("APPEARANCE",t)).child(button("theme",if b.prefs.dark{"Switch to light theme"}else{"Switch to dark theme"},t).border_1().border_color(t.line).on_click(cx.listener(|b,_,_,cx|{b.prefs.dark = !b.prefs.dark;b.save();cx.notify()})))
        .child(section("ACCOUNTS",t)).when(b.service.demo_mode,|d|d.child("Demo accounts are provided by Fedibelt. Authentication is unavailable in offline mode."))
        .when(!b.service.demo_mode,|d|d.children(b.service.client.sources().iter().map(|source|{let owned=source.clone();let browser=matches!(source.protocol,fedibelt_sdk::Protocol::Mastodon|fedibelt_sdk::Protocol::Pixelfed|fedibelt_sdk::Protocol::Misskey);div().border_b_1().border_color(t.line).py_2().flex().items_center().justify_between().child(div().flex().flex_col().child(platform(source.protocol)).child(div().text_size(px(11.)).text_color(t.muted).child(source.endpoint.clone()))).child(if browser{button(SharedString::from(source.id.clone()),"Connect",t).on_click(cx.listener(move|b,_,_,cx|b.authorize(owned.clone(),cx)))}else{button(SharedString::from(source.id.clone()),"Terminal authentication",t).opacity(0.5)})})))
        .when(b.auth_task.is_some(),|d|d.child(button("cancel-auth","Cancel authorization",t).on_click(cx.listener(|b,_,_,cx|{if let Some(task)=b.auth_task.take(){task.abort();}cx.notify()}))))
        .child(section("CAPABILITIES",t)).child("Mute, block and report are unavailable in Fedibelt 0.2.0.")
}
fn empty(b: &Bench) -> impl IntoElement {
    let t = b.theme();
    div()
        .flex_1()
        .p_5()
        .flex()
        .flex_col()
        .gap_3()
        .text_color(t.muted)
        .child(if b.loading {
            "Loading timeline…"
        } else if b.view == View::Search {
            "Search across connected accounts."
        } else {
            "No posts in this view."
        })
        .when(b.loading, |d| {
            d.children((0..4).map(|_| {
                div()
                    .flex()
                    .gap_3()
                    .py_3()
                    .border_b_1()
                    .border_color(t.line)
                    .child(div().size(px(38.)).bg(t.hover))
                    .child(
                        div()
                            .flex_1()
                            .flex()
                            .flex_col()
                            .gap_2()
                            .child(div().w(px(126.)).h(px(12.)).bg(t.hover))
                            .child(div().w_full().h(px(12.)).bg(t.hover))
                            .child(div().w(px(180.)).h(px(10.)).bg(t.hover)),
                    )
            }))
        })
}
fn footer(b: &Bench, cx: &mut Context<Bench>) -> impl IntoElement {
    let t = b.theme();
    div()
        .h(px(34.))
        .flex_shrink_0()
        .border_t_1()
        .border_color(t.line)
        .px_3()
        .flex()
        .items_center()
        .justify_between()
        .text_size(px(11.))
        .text_color(t.muted)
        .child(format!("{} of {} posts", b.visible.len(), b.posts.len()))
        .child(if b.more {
            button("more", if b.loading { "Loading…" } else { "Load more" }, t)
                .on_click(cx.listener(|b, _, _, cx| b.load(false, cx)))
        } else {
            button(
                "end",
                if b.loading {
                    "Loading…"
                } else {
                    "End of timeline"
                },
                t,
            )
        })
}
fn post_row(b: &Bench, p: &Post, cx: &mut Context<Bench>) -> impl IntoElement {
    let t = b.theme();
    let id = p.id.clone();
    let selected = b.selected.as_ref() == Some(&id);
    let revealed = b.revealed.contains(&id);
    let sensitive = p.is_sensitive() && !revealed;
    let name = p.author.display_name.clone();
    let initials: String = name
        .split_whitespace()
        .filter_map(|s| s.chars().next().filter(|c| c.is_alphanumeric()))
        .take(2)
        .collect();
    let pending = b.pending.contains(&id);
    let liked = p
        .metadata
        .get("viewer_liked")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    let boosted = p
        .metadata
        .get("viewer_boosted")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    let caps = p.id.protocol.capabilities();
    let supported = |name: &str| {
        caps.iter().any(|c| c.name == name && c.supported) && b.account_for(p).is_some()
    };
    let bookmark = b.bookmarks.contains(&id);
    let select_id = id.clone();
    let reveal_id = id.clone();
    let saved = p.clone();
    let context_id = id.clone();
    let copy_content = p.content.clone();
    let timestamp = p
        .published_at
        .get(11..16)
        .unwrap_or(&p.published_at)
        .to_owned();
    let platform = platform(p.id.protocol);
    let like = p.clone();
    let boost = p.clone();
    let reaction = p.clone();
    let more = p.clone();
    div()
        .id(SharedString::from(format!(
            "{}:{}",
            id.source_id, id.remote_id
        )))
        .w_full()
        .px_4()
        .py_2()
        .border_b_1()
        .border_color(t.line)
        .when(selected, |d| d.bg(t.selected))
        .hover(move |d| d.bg(if selected { t.selected } else { t.panel }))
        .on_click(cx.listener(move |b, _, _, cx| {
            b.select_post(select_id.clone(), cx);
        }))
        .flex()
        .gap_3()
        .child(
            div()
                .flex_shrink_0()
                .size(px(36.))
                .rounded(px(3.))
                .bg(t.selected)
                .text_color(t.accent)
                .font_weight(FontWeight::SEMIBOLD)
                .text_size(px(13.))
                .flex()
                .items_center()
                .justify_center()
                .child(initials),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap_1()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(
                            div()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_size(px(14.))
                                .child(name),
                        )
                        .child(
                            div()
                                .text_size(px(11.))
                                .text_color(t.muted)
                                .flex_1()
                                .truncate()
                                .child(format!("@{}", p.author.id.remote_id)),
                        )
                        .child(
                            div()
                                .text_size(px(11.))
                                .text_color(t.muted)
                                .child(format!("{platform} · {timestamp}")),
                        ),
                )
                .when(sensitive, |d| {
                    d.child(
                        div().py_2().child(
                            p.content_warning()
                                .unwrap_or("Sensitive content")
                                .to_owned(),
                        ),
                    )
                    .child(
                        button("reveal", "Reveal content", t)
                            .border_1()
                            .border_color(t.line)
                            .on_click(cx.listener(move |b, _, _, cx| {
                                b.revealed.insert(reveal_id.clone());
                                cx.notify()
                            })),
                    )
                })
                .when(!sensitive, |d| {
                    d.child(
                        div()
                            .text_size(px(14.))
                            .line_height(px(21.))
                            .child(selectable_text(b, p, cx)),
                    )
                    .children(p.attachments.iter().enumerate().map(|(index, a)| {
                        let url = a.url.clone();
                        let label = match b.media.get(&url) {
                            Some(MediaState::Loading) => "Retrieving attachment…".to_owned(),
                            Some(MediaState::Unavailable(message)) => message.clone(),
                            _ => format!(
                                "{} attachment · Load preview",
                                a.media_type.as_deref().unwrap_or("Media")
                            ),
                        };
                        let content = div()
                            .mt_2()
                            .p_2()
                            .bg(t.panel)
                            .border_1()
                            .border_color(t.line);
                        match b.media.get(&url) {
                            Some(MediaState::Ready(image)) => content.child(
                                img(image.clone())
                                    .max_w_full()
                                    .h(px(180.))
                                    .object_fit(ObjectFit::Contain),
                            ),
                            _ => content.child(
                                button(("attachment", index), label, t)
                                    .w_full()
                                    .justify_start()
                                    .child(icon("image", t))
                                    .on_click(cx.listener(move |b, _, _, cx| {
                                        b.fetch_media(url.clone(), cx)
                                    })),
                            ),
                        }
                    }))
                })
                .child(
                    div()
                        .mt_1()
                        .flex()
                        .items_center()
                        .gap_3()
                        .when(supported("reply"), |d| {
                            d.child(button("reply", "", t).child(icon("reply", t)).on_click(
                                cx.listener(move |b, _, window, cx| {
                                    b.compose = true;
                                    b.reply_to = b
                                        .account_for(&more)
                                        .map(|account| (account, more.id.remote_id.clone()));
                                    b.draft = format!("@{} ", more.author.id.remote_id);
                                    b.draft_input
                                        .update(cx, |input, cx| input.set(b.draft.clone(), cx));
                                    b.draft_input.read(cx).focus_handle(cx).focus(window);
                                    cx.notify()
                                }),
                            ))
                        })
                        .when(supported("like"), |d| {
                            d.child(
                                button(
                                    "like",
                                    p.metadata
                                        .get("favourites_count")
                                        .or_else(|| p.metadata.get("like_count"))
                                        .and_then(|v| v.as_u64())
                                        .unwrap_or(0)
                                        .to_string(),
                                    t,
                                )
                                .when(liked || pending, |d| d.text_color(t.accent))
                                .child(icon("heart", t))
                                .on_click(cx.listener(
                                    move |b, _, _, cx| {
                                        b.act(
                                            like.clone(),
                                            if liked {
                                                PostAction::Unlike
                                            } else {
                                                PostAction::Like
                                            },
                                            cx,
                                        )
                                    },
                                )),
                            )
                        })
                        .when(supported("react"), |d| {
                            d.child(
                                button("react", "React", t)
                                    .child(icon("heart", t))
                                    .on_click(cx.listener(move |b, _, _, cx| {
                                        b.act(
                                            reaction.clone(),
                                            PostAction::React {
                                                reaction: "+".into(),
                                            },
                                            cx,
                                        )
                                    })),
                            )
                        })
                        .when(supported("boost"), |d| {
                            d.child(
                                button(
                                    "boost",
                                    p.metadata
                                        .get("reblogs_count")
                                        .or_else(|| p.metadata.get("repost_count"))
                                        .and_then(|v| v.as_u64())
                                        .unwrap_or(0)
                                        .to_string(),
                                    t,
                                )
                                .when(boosted, |d| d.text_color(t.accent))
                                .child(icon("repost", t))
                                .on_click(cx.listener(
                                    move |b, _, _, cx| {
                                        b.act(
                                            boost.clone(),
                                            if boosted {
                                                PostAction::Unboost
                                            } else {
                                                PostAction::Boost
                                            },
                                            cx,
                                        )
                                    },
                                )),
                            )
                        })
                        .child(
                            button("bookmark", if bookmark { "Saved" } else { "" }, t)
                                .child(icon("bookmark", t))
                                .on_click(
                                    cx.listener(move |b, _, _, cx| b.bookmark(saved.clone(), cx)),
                                ),
                        )
                        .child(div().flex_1())
                        .child(button("details", "", t).child(icon("more", t)).on_click(
                            cx.listener(move |b, _, _, cx| {
                                b.menu_post = if b.menu_post.as_ref() == Some(&context_id) {
                                    None
                                } else {
                                    Some(context_id.clone())
                                };
                                cx.notify()
                            }),
                        )),
                )
                .when(b.menu_post.as_ref() == Some(&id), |d| {
                    d.child(
                        div()
                            .border_1()
                            .border_color(t.line)
                            .p_2()
                            .text_size(px(12.))
                            .when(!sensitive, |d| {
                                d.child(
                                    button("copy-post", "Copy post text", t)
                                        .w_full()
                                        .justify_start()
                                        .on_click(move |_, _, cx| {
                                            cx.write_to_clipboard(ClipboardItem::new_string(
                                                copy_content.clone(),
                                            ))
                                        }),
                                )
                            })
                            .child(
                                div()
                                    .text_color(t.muted)
                                    .child("Mute, block and report unavailable for this source."),
                            ),
                    )
                }),
        )
}

fn selectable_text(b: &Bench, p: &Post, cx: &mut Context<Bench>) -> impl IntoElement {
    let selected = b
        .text_selection
        .as_ref()
        .filter(|(id, _, _)| id == &p.id)
        .map(|(_, a, z)| (*a).min(*z)..(*a).max(*z));
    let (text, layout) = crate::components::linked_text(&p.content, b.theme(), selected);
    let anchor_layout = layout.clone();
    let anchor_id = p.id.clone();
    let move_id = p.id.clone();
    let len = p.content.len();
    div()
        .cursor(CursorStyle::IBeam)
        .child(text)
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |b, e: &MouseDownEvent, window, cx| {
                let index = anchor_layout
                    .index_for_position(e.position)
                    .unwrap_or_else(|index| index)
                    .min(len);
                b.focus.focus(window);
                b.text_selection = Some((anchor_id.clone(), index, index));
                cx.notify();
            }),
        )
        .on_mouse_move(cx.listener(move |b, e: &MouseMoveEvent, _, cx| {
            if e.dragging()
                && let Some((id, _, end)) = &mut b.text_selection
                && *id == move_id
            {
                let index = layout
                    .index_for_position(e.position)
                    .unwrap_or_else(|index| index)
                    .min(len);
                if *end != index {
                    *end = index;
                    cx.notify();
                }
            }
        }))
}
