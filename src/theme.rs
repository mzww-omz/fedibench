use gpui::{Rgba, rgb};
#[derive(Clone, Copy)]
pub struct Theme {
    pub canvas: Rgba,
    pub panel: Rgba,
    pub text: Rgba,
    pub muted: Rgba,
    pub line: Rgba,
    pub hover: Rgba,
    pub selected: Rgba,
    pub accent: Rgba,
    pub good: Rgba,
    pub error: Rgba,
}
impl Theme {
    pub fn new(dark: bool) -> Self {
        let c = if dark {
            [
                0x171a1f, 0x1e2228, 0xe8edf3, 0xa0aab7, 0x303740, 0x292f38, 0x25384c, 0x90bbf4,
                0x7ebd99, 0xe4a18a,
            ]
        } else {
            [
                0xffffff, 0xf4f6f8, 0x18212c, 0x596678, 0xdce2e8, 0xe9eef3, 0xe6effa, 0x245f9e,
                0x30764b, 0xa34f32,
            ]
        };
        Self {
            canvas: rgb(c[0]),
            panel: rgb(c[1]),
            text: rgb(c[2]),
            muted: rgb(c[3]),
            line: rgb(c[4]),
            hover: rgb(c[5]),
            selected: rgb(c[6]),
            accent: rgb(c[7]),
            good: rgb(c[8]),
            error: rgb(c[9]),
        }
    }
}
