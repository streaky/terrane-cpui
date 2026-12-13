//! CPUI requires an App with a fresh, invariant Ui borrow on every call.
//! Keep that borrow inside the synchronous draw scope until projected App
//! implementations can pass it through Terrane callbacks and child layouts.
use cpui::{App, Context, Offscreen, Options, Theme, Ui};
use scoped_tls_hkt::scoped_thread_local;
use std::cell::RefCell;

// Erase the two independent borrow lengths, not the UI itself. No pointer or
// handle can be retained by the application, even when a draw unwinds.
trait Frame {
    fn visit(&self, draw: &mut dyn FnMut(&mut Ui<'_>));
}

impl Frame for RefCell<&mut Ui<'_>> {
    fn visit(&self, draw: &mut dyn FnMut(&mut Ui<'_>)) {
        draw(&mut self.borrow_mut());
    }
}

scoped_thread_local!(static CURRENT: for<'a> &'a dyn Frame);

pub fn scope(ui: &mut Ui<'_>, draw: impl FnOnce()) {
    CURRENT.set(&RefCell::new(ui), draw);
}

pub fn with_ui<R>(mut draw: impl FnMut(&mut Ui<'_>) -> R) -> R {
    assert!(CURRENT.is_set(), "CPUI controls require a draw callback");
    let mut result = None;
    CURRENT.with(|frame| frame.visit(&mut |ui| result = Some(draw(ui))));
    result.expect("a frame visits its UI once")
}

struct Application<F>(F);

impl<F: FnMut() + 'static> App for Application<F> {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        scope(ui, &mut self.0);
    }
}

pub fn run(options: Options, draw: impl FnMut() + 'static) -> Option<String> {
    cpui::run(options, Application(draw))
        .err()
        .map(|e| e.to_string())
}

// Context::frame needs the same App adapter. Convert CPUI's borrowed ARGB
// words to owned, byte-order-independent RGBA before dropping the target.
pub fn preview(width: u32, height: u32, draw: impl FnMut() + 'static) -> Result<Vec<u8>, String> {
    let mut target = Offscreen::new(width as f32, height as f32, 1.0).map_err(|e| e.to_string())?;
    Context::new(Theme::light()).frame(&mut target, &mut Application(draw));
    let image = target.snapshot();
    if (image.width as u32, image.height as u32) != (width, height) {
        return Err("CPUI could not render the requested dimensions".into());
    }
    Ok(image
        .pixels
        .iter()
        .flat_map(|pixel| pixel.rotate_left(8).to_be_bytes())
        .collect())
}
