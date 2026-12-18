use crate::theme::Theme;
use gpui::{AssetSource, Div, IntoElement, SharedString, Stateful, div, prelude::*, px, svg};
use std::borrow::Cow;
pub struct Icons;
impl AssetSource for Icons {
    fn load(&self, path: &str) -> anyhow::Result<Option<Cow<'static, [u8]>>> {
        let d = match path {
            "home" => "M3 10 12 3l9 7v11h-6v-7H9v7H3Z",
            "bell" => "M5 17h14l-2-3V9a5 5 0 0 0-10 0v5Zm5 3h4",
            "search" => "M16 16l5 5M18 10a8 8 0 1 1-16 0 8 8 0 0 1 16 0",
            "bookmark" => "M6 3h12v18l-6-4-6 4Z",
            "settings" => {
                "M12 8a4 4 0 1 0 0 8 4 4 0 0 0 0-8ZM10 2h4l1 3 3 1 3 3-1 3 1 3-3 3-3 1-1 3h-4l-1-3-3-1-3-3 1-3-1-3 3-3 3-1Z"
            }
            "refresh" => "M20 8a9 9 0 1 0 1 8M20 2v6h-6",
            "plus" => "M12 4v16M4 12h16",
            "filter" => "M3 5h18M6 12h12M9 19h6",
            "reply" => "m10 5-7 7 7 7M3 12h11a6 6 0 0 1 6 6",
            "heart" => "M12 20 4 12C-2 5 7 0 12 7c5-7 14-2 8 5Z",
            "repost" => "M4 8h15l-4-4M20 16H5l4 4M4 8v7M20 16V9",
            "more" => "M4 12h2m5 0h2m5 0h2",
            "left" => "M14 5l-7 7 7 7",
            "right" => "m10 5 7 7-7 7",
            "down" => "m5 9 7 7 7-7",
            "close" => "m5 5 14 14M19 5 5 19",
            "panel" => "M3 3h18v18H3ZM9 3v18",
            "image" => "M3 3h18v18H3Zm0 15 6-6 4 4 3-3 5 5M15 8h1",
            "check" => "m4 12 5 5 11-11",
            _ => return Ok(None),
        };
        Ok(Some(Cow::Owned(format!("<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24'><path d='{d}' fill='none' stroke='#000' stroke-width='1.65' stroke-linejoin='round' stroke-linecap='round'/></svg>").into_bytes())))
    }
    fn list(&self, _: &str) -> anyhow::Result<Vec<SharedString>> {
        Ok(vec![])
    }
}
pub fn icon(name: &'static str, t: Theme) -> impl IntoElement {
    svg().path(name).size(px(16.)).text_color(t.muted)
}
pub fn button(
    id: impl Into<gpui::ElementId>,
    label: impl Into<SharedString>,
    t: Theme,
) -> Stateful<Div> {
    div()
        .id(id)
        .flex()
        .items_center()
        .justify_center()
        .gap_1()
        .px_2()
        .h(px(30.))
        .rounded(px(3.))
        .text_size(px(12.))
        .cursor_pointer()
        .hover(move |s| s.bg(t.hover))
        .active(move |s| s.bg(t.selected))
        .child(label.into())
}
pub fn section(label: &str, t: Theme) -> Div {
    div()
        .text_size(px(11.))
        .font_weight(gpui::FontWeight::SEMIBOLD)
        .text_color(t.muted)
        .child(label.to_owned())
}
