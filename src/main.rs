mod app;
mod components;
mod input;
mod preferences;
mod services;
mod theme;
mod views;
use app::{Bench, Compose, Escape, NextPost, PreviousPost, Quit, Refresh, Search};
use gpui::{
    App, Application, Bounds, KeyBinding, WindowBounds, WindowOptions, prelude::*, px, size,
};
fn main() {
    let service = match std::env::args_os().nth(1).as_deref() {
        Some(flag) if flag == "--live" => match std::env::args_os()
            .nth(2)
            .map(|p| services::Service::live(std::path::Path::new(&p)))
        {
            Some(Ok(service)) => service,
            _ => {
                eprintln!(
                    "Could not open live client. Provide a valid sources JSON file with --live <path>."
                );
                return;
            }
        },
        _ => services::Service::demo(),
    };
    let shutdown = service.clone();
    Application::new()
        .with_assets(components::Icons)
        .run(move |cx: &mut App| {
            input::TextInput::bind(cx);
            cx.bind_keys([
                KeyBinding::new("cmd-n", Compose, None),
                KeyBinding::new("cmd-r", Refresh, None),
                KeyBinding::new("cmd-f", Search, None),
                KeyBinding::new("escape", Escape, None),
                KeyBinding::new("down", NextPost, None),
                KeyBinding::new("up", PreviousPost, None),
                KeyBinding::new("cmd-q", Quit, None),
            ]);
            cx.on_window_closed(|cx| {
                if cx.windows().is_empty() {
                    cx.quit()
                }
            })
            .detach();
            let bounds = Bounds::centered(None, size(px(1280.), px(800.)), cx);
            cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    titlebar: Some(gpui::TitlebarOptions {
                        title: Some("Fedibench".into()),
                        appears_transparent: false,
                        traffic_light_position: None,
                    }),
                    window_min_size: Some(size(px(480.), px(420.))),
                    app_id: Some("com.fedibench.desktop".into()),
                    ..Default::default()
                },
                move |window, cx| {
                    cx.new(|cx| {
                        let mut b = Bench::new(service, cx);
                        b.focus.focus(window);
                        b.load(true, cx);
                        b
                    })
                },
            )
            .expect("open native window");
            cx.activate(true);
        });
    let _ = shutdown.runtime.block_on(shutdown.client.shutdown());
}
