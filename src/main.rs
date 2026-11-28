mod omarchy;
mod sandbox;

use gpui_kit::*;
use sandbox::Sandbox;

fn main() {
    gpui_kit::application()
        .with_assets(gpui_kit::assets::Assets)
        .run(move |cx| {
            gpui_kit::init(cx);

            // Match the active Omarchy theme before the first window opens.
            let omarchy_theme = omarchy::apply(cx);

            let window_options = WindowOptions {
                window_bounds: Some(WindowBounds::centered(None, size(px(980.), px(760.)), cx)),
                app_id: Some("gpui-kit-sandbox".into()),
                titlebar: Some(TitlebarOptions {
                    title: Some("GPUI Kit × Omarchy".into()),
                    ..Default::default()
                }),
                ..Default::default()
            };

            gpui_kit::open_window(window_options, cx, move |window, cx| {
                cx.new(|cx| Sandbox::new(window, cx, omarchy_theme))
            })
            .expect("Failed to open window");
        });
}
