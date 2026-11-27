use gpui::{
    App, AppContext, Bounds, ClickEvent, Context, IntoElement, Render, Window, WindowBounds,
    WindowOptions, div, prelude::*, px, rgb, size,
};

// 1. Your app's state. A plain struct.
struct ChatApp {
    clicks: usize,
}

// 2. How the state looks on screen. GPUI calls this again whenever you call cx.notify().
impl Render for ChatApp {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_3()
            .bg(rgb(0x1e2126))
            .text_color(rgb(0xe6e6e6))
            .child(div().text_xl().child("Hello GPUI"))
            .child(
                div()
                    .id("count-button") // an element needs an id to be clickable
                    .px_4()
                    .py_2()
                    .rounded_md()
                    .bg(rgb(0x3b6fd8))
                    .hover(|style| style.bg(rgb(0x4c80e8)))
                    .cursor_pointer()
                    .child(format!("Clicked {} times", self.clicks))
                    .on_click(cx.listener(|this, _: &ClickEvent, _window, cx| {
                        this.clicks += 1; // change the state...
                        cx.notify();      // ...then ask GPUI to redraw
                    })),
            )
    }
}

fn main() {
    gpui_platform::application().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(800.), px(600.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            // 3. The window's root is an Entity holding your state.
            |_window, cx| cx.new(|_cx| ChatApp { clicks: 0 }),
        )
        .expect("failed to open window");
        cx.activate(true);
    });
}
