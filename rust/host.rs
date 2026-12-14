//! `cpui.app-callbacks`: keep each UI and paint borrow inside its own call
//! until Terrane can implement both `App` methods without retaining a frame.
//! `cpui.scoped-builders`: child layouts temporarily replace the current UI
//! and restore the parent when the child callback returns.
use cpui::{App, Context, Offscreen, Options, Theme, Ui};
use scoped_tls_hkt::scoped_thread_local;
use std::cell::RefCell;
use std::sync::Arc;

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
    assert!(!BRUSH.is_set(), "CPUI controls cannot run inside a painter");
    assert!(CURRENT.is_set(), "CPUI controls require a draw callback");
    let mut result = None;
    CURRENT.with(|frame| frame.visit(&mut |ui| result = Some(draw(ui))));
    result.expect("a frame visits its UI once")
}

// A canvas paints immediately but a custom area is painted later by App::paint.
// Retain only callbacks for this frame, never a borrowed painter or UI.
type Paint = Arc<dyn Fn() + Send + Sync>;
type Brush<'a> = RefCell<&'a mut dyn FnMut(cpui::Rect, cpui::Color)>;
scoped_thread_local!(static AREAS: for<'a> &'a RefCell<Vec<Paint>>);
scoped_thread_local!(static BRUSH: for<'a> &'a dyn BrushTarget);

trait BrushTarget {
    fn fill(&self, rect: cpui::Rect, color: cpui::Color);
}

impl BrushTarget for Brush<'_> {
    fn fill(&self, rect: cpui::Rect, color: cpui::Color) {
        self.borrow_mut()(rect, color);
    }
}

pub fn fill(rect: cpui::Rect, rgb: u32) {
    assert!(
        BRUSH.is_set(),
        "fill-rect requires a canvas or custom-area painter"
    );
    BRUSH.with(|target| target.fill(rect, cpui::Color::hex(rgb)));
}

pub fn canvas(width: u32, height: u32, draw: Paint) {
    with_ui(|ui| {
        ui.canvas(width, height).paint(|p| {
            let mut paint = |rect, color| p.rect(rect, color);
            let brush: Brush<'_> = RefCell::new(&mut paint);
            BRUSH.set(&brush, || draw());
        });
    });
}

pub fn custom_area(width: u32, height: u32, draw: Paint, revision: Option<u64>) {
    assert!(
        AREAS.is_set() && !BRUSH.is_set(),
        "custom-area requires a draw callback outside a painter"
    );
    let tag = AREAS.with(|areas| {
        let mut areas = areas.borrow_mut();
        let tag = areas.len() as u32;
        areas.push(draw);
        tag
    });
    with_ui(|ui| {
        let area = ui.custom_area(tag, width, height);
        if let Some(revision) = revision {
            area.revision(revision);
        }
    });
}

pub(crate) struct Application<F> {
    draw: F,
    areas: RefCell<Vec<Paint>>,
}

impl<F> Application<F> {
    pub(crate) fn new(draw: F) -> Self {
        Self {
            draw,
            areas: RefCell::default(),
        }
    }
}

impl<F: FnMut() + 'static> App for Application<F> {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        self.areas.get_mut().clear();
        AREAS.set(&self.areas, || scope(ui, &mut self.draw));
    }

    fn paint(&mut self, tag: u32, frame: &mut cpui::Frame<'_>, bounds: cpui::Rect) {
        let draw = &self.areas.get_mut()[tag as usize];
        let mut paint = |mut rect: cpui::Rect, color| {
            rect.x += bounds.x;
            rect.y += bounds.y;
            frame.rect(rect.intersect(bounds), color);
        };
        let brush: Brush<'_> = RefCell::new(&mut paint);
        BRUSH.set(&brush, || draw());
    }
}

pub fn run(options: Options, draw: impl FnMut() + 'static) -> Option<String> {
    cpui::run(options, Application::new(draw))
        .err()
        .map(|e| e.to_string())
}

// Context::frame needs the same App adapter. Convert CPUI's borrowed ARGB
// words to owned, byte-order-independent RGBA before dropping the target.
pub fn preview(width: u32, height: u32, draw: impl FnMut() + 'static) -> Result<Vec<u8>, String> {
    let mut target = Offscreen::new(width as f32, height as f32, 1.0).map_err(|e| e.to_string())?;
    Context::new(Theme::light()).frame(&mut target, &mut Application::new(draw));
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
