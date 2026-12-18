#![cfg_attr(target_family = "wasm", no_main)]

#[path = "example_support/fonts.rs"]
mod example_support;

use gpui::{
    App, Bounds, Context, TitlebarOptions, Window, WindowBackgroundAppearance, WindowBounds,
    WindowOptions, div, prelude::*, px, rgb, rgba, size,
};
use gpui_platform::application;

struct WindowBackground {
    selected: WindowBackgroundAppearance,
}

impl Render for WindowBackground {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        use WindowBackgroundAppearance::{Blurred, LiquidGlass, Transparent};

        let backgrounds = [
            ("Transparent", Transparent),
            ("Blurred", Blurred),
            ("Liquid Glass", LiquidGlass),
        ];

        // Keep the root transparent so the window background shows through.
        div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .child(
                div()
                    .flex()
                    .p_1()
                    .rounded_full()
                    .bg(rgba(0x17171be6))
                    .text_color(rgb(0xffffff))
                    .text_sm()
                    .children(backgrounds.map(|(label, appearance)| {
                        div()
                            .id(label)
                            .cursor_pointer()
                            .px_4()
                            .py_2()
                            .rounded_full()
                            .when(self.selected == appearance, |button| {
                                button.bg(rgb(0xffffff)).text_color(rgb(0x17171b))
                            })
                            .on_click(cx.listener(move |this, _, window, cx| {
                                window.set_background_appearance(appearance);
                                this.selected = appearance;
                                cx.notify();
                            }))
                            .child(label)
                    })),
            )
    }
}

fn run_example() {
    application().run(|cx: &mut App| {
        if !example_support::load_fonts(cx) {
            return;
        }
        let bounds = Bounds::centered(None, size(px(480.), px(280.)), cx);
        let selected = WindowBackgroundAppearance::LiquidGlass;
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                window_background: selected,
                is_resizable: false,
                titlebar: Some(TitlebarOptions {
                    appears_transparent: true,
                    ..Default::default()
                }),
                ..Default::default()
            },
            move |_, cx| cx.new(|_| WindowBackground { selected }),
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}

#[cfg(not(target_family = "wasm"))]
fn main() {
    run_example();
}

#[cfg(target_family = "wasm")]
#[wasm_bindgen::prelude::wasm_bindgen(start)]
pub fn start() {
    gpui_platform::web_init();
    run_example();
}
