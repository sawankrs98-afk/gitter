mod app;
mod view;

use std::path::PathBuf;

use gpui::{
    App, AppContext, Application, Bounds, TitlebarOptions, WindowBounds, WindowOptions, px, size,
};

use app::Viewer;

fn main() {
    let directory = std::env::args_os().nth(1).map(PathBuf::from);
    let directory = directory.unwrap_or_else(|| PathBuf::from("."));

    Application::new().run(move |cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(1150.), px(740.)), cx);
        let options = WindowOptions {
            app_id: Some("gitter-desktop".into()),
            titlebar: Some(TitlebarOptions {
                title: Some("Gitter".into()),
                ..Default::default()
            }),
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            window_min_size: Some(size(px(720.), px(480.))),
            ..Default::default()
        };

        if let Err(error) = cx.open_window(options, |window, cx| {
            window.set_window_title("Gitter");
            cx.new(|cx| Viewer::new(directory, window, cx))
        }) {
            eprintln!("gitter-desktop: {error:#}");
            cx.quit();
            return;
        }

        cx.on_window_closed(|cx| cx.quit()).detach();
        cx.activate(true);
    });
}
