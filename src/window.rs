use crate::page::{HTML, Tell};
use anyhow::{Context, Result};
use std::cell::Cell;
#[cfg(target_os = "macos")]
use tao::dpi::LogicalPosition;
use tao::dpi::LogicalSize;
use tao::event_loop::EventLoopWindowTarget;
use tao::window::{Icon, Theme, Window as Frame, WindowBuilder};
use wry::{WebContext, WebView, WebViewBuilder};

const SIZE: LogicalSize<f64> = LogicalSize::new(640.0, 456.0);
const SMALLEST: LogicalSize<f64> = LogicalSize::new(420.0, 360.0);
#[cfg(target_os = "macos")]
const WINDOW_BUTTONS: LogicalPosition<f64> = LogicalPosition::new(16.0, 22.0);
const LIGHT: (u8, u8, u8, u8) = (0xFE, 0xFD, 0xFB, 0xFF);
const DARK: (u8, u8, u8, u8) = (0x1D, 0x1B, 0x19, 0xFF);

pub struct Window {
    view: WebView,
    frame: Frame,
    _context: WebContext,
}

impl Window {
    pub fn open<E: 'static>(
        target: &EventLoopWindowTarget<E>,
        ask: impl Fn(String) + 'static,
    ) -> Result<Self> {
        let frame = builder().build(target).context("The window could not be opened.")?;
        let color = if frame.theme() == Theme::Dark { DARK } else { LIGHT };
        frame.set_background_color(Some(color));
        let data = dirs::data_local_dir().map(|folder| folder.join("said-so/webview"));
        let mut context = WebContext::new(data);
        let loaded = Cell::new(false);
        let view = WebViewBuilder::new_with_web_context(&mut context)
            .with_incognito(true)
            .with_background_color(color)
            .with_autoplay(true)
            .with_accept_first_mouse(true)
            .with_navigation_handler(move |_| !loaded.replace(true))
            .with_ipc_handler(move |request| ask(request.into_body()))
            .with_html(HTML);
        #[cfg(target_os = "macos")]
        let view = wry::WebViewBuilderExtDarwin::with_traffic_light_inset(view, WINDOW_BUTTONS);
        let view = attach(view, &frame).context("The window could not be filled.")?;
        Ok(Self { view, frame, _context: context })
    }

    pub fn tell(&self, message: &Tell) {
        let _ = self.view.evaluate_script(&message.script());
    }

    pub fn focus(&self) {
        self.frame.set_minimized(false);
        self.frame.set_focus();
        let _ = self.view.focus();
    }

    pub fn drag(&self) {
        let _ = self.frame.drag_window();
    }
}

fn builder() -> WindowBuilder {
    let builder = WindowBuilder::new()
        .with_title("Said So")
        .with_inner_size(SIZE)
        .with_min_inner_size(SMALLEST)
        .with_window_icon(icon());
    #[cfg(target_os = "macos")]
    let builder = {
        use tao::platform::macos::WindowBuilderExtMacOS;
        builder
            .with_titlebar_transparent(true)
            .with_title_hidden(true)
            .with_fullsize_content_view(true)
            .with_automatic_window_tabbing(false)
            .with_traffic_light_inset(WINDOW_BUTTONS)
    };
    builder
}

fn icon() -> Option<Icon> {
    if cfg!(target_os = "macos") {
        return None;
    }
    let picture = crate::picture::decode(crate::picture::WINDOW).ok()?;
    Icon::from_rgba(picture.pixels, picture.width, picture.height).ok()
}

#[cfg(not(target_os = "linux"))]
fn attach(view: WebViewBuilder, frame: &Frame) -> wry::Result<WebView> {
    view.build(frame)
}

#[cfg(target_os = "linux")]
fn attach(view: WebViewBuilder, frame: &Frame) -> wry::Result<WebView> {
    use tao::platform::unix::WindowExtUnix;
    use wry::WebViewBuilderExtUnix;
    match frame.default_vbox() {
        Some(area) => view.build_gtk(area),
        None => view.build_gtk(frame.gtk_window()),
    }
}
