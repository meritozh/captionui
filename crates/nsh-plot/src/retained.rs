//! A plot kept across frames, so its transform pipeline and static canvas
//! drawing run once per `(size, scale, theme)`.

use std::cell::RefCell;
use std::rc::Rc;

use nsh_core::canvas::Drawing;
use nsh_core::prelude::{
    AnyElement, IntoElement, Painter, Point, Points as Pixels, SharedString, Size,
};

use crate::plot::element::{HoverHit, PointerMatch, build_plot_element};
use crate::plot::{Interaction, Plot};
use crate::theme::PlotTheme;

/// A [`Plot`] that resolves its marks and records its static drawing once per
/// `(size, scale, theme)`; build it with [`Plot::retained`].
#[derive(Clone)]
pub struct RetainedPlot(Rc<RefCell<Retained>>);

struct Retained {
    plot: Plot,
    appeared: bool,
    cached: Option<CachedDrawing>,
    heights: Vec<(u32, SharedString, f32)>,
}

struct CachedDrawing {
    size: [u32; 2],
    scale: u32,
    theme: PlotTheme,
    drawing: Rc<Drawing>,
}

impl Plot {
    /// Keep this plot across frames: its pipeline and static canvas run once
    /// per `(size, scale, theme)` instead of on every hover or redraw.
    pub fn retained(self) -> RetainedPlot {
        RetainedPlot(Rc::new(RefCell::new(Retained {
            plot: self,
            appeared: false,
            cached: None,
            heights: Vec::new(),
        })))
    }
}

impl RetainedPlot {
    /// Replay a fresh static drawing, preserving the operation range of each facet mark.
    #[doc(hidden)]
    pub fn mark_audit(
        &self,
        size: Size<Pixels>,
        theme: &PlotTheme,
        scale: f32,
    ) -> Vec<crate::MarkAudit> {
        use nsh_core::prelude::{Bounds, point, px};
        let mut inner = self.0.borrow_mut();
        inner.cached = None;
        inner.plot.resolve(size, theme);
        let mut records = Vec::new();
        let mut canvas = crate::paint::PlotCanvas::new(scale);
        inner.plot.paint_with_audit(
            Bounds::new(point(px(0.), px(0.)), size),
            theme,
            &mut canvas,
            Some(&mut records),
        );
        crate::debug_dump::audit::replay(&canvas.finish().ops, size, theme, &mut records);
        records
    }

    // Claim at first layout so even an interrupted reveal cannot restart.
    pub(crate) fn begin_appear(&self) -> bool {
        !std::mem::replace(&mut self.0.borrow_mut().appeared, true)
    }

    pub(crate) fn appeared(&self) -> bool {
        self.0.borrow().appeared
    }

    /// Whether the plot draws in when first shown ([`Plot::appear`]).
    pub(crate) fn appears(&self) -> bool {
        self.0.borrow().plot.appear
    }

    /// [`Plot::natural_height`], remembered per width.
    pub fn natural_height(&self, width: f32) -> f32 {
        let mut inner = self.0.borrow_mut();
        let theme = PlotTheme::current();
        if let Some(&(_, _, height)) = inner
            .heights
            .iter()
            .find(|(w, font, _)| *w == width.to_bits() && *font == theme.font_family)
        {
            return height;
        }
        let height = if inner.cached.is_none() {
            let (height, prepared) = inner.plot.measure_height(width, &theme);
            inner.plot.prime(prepared);
            height
        } else {
            inner.plot.natural_height(width)
        };
        inner
            .heights
            .push((width.to_bits(), theme.font_family, height));
        height
    }

    /// Return the memoized static [`Drawing`] for `(size, theme, scale)`.
    pub fn cached_drawing(&self, size: Size<Pixels>, theme: &PlotTheme, scale: f32) -> Rc<Drawing> {
        let key_size = [size.width.0.to_bits(), size.height.0.to_bits()];
        let key_scale = scale.to_bits();
        let mut inner = self.0.borrow_mut();
        if let Some(cached) = &inner.cached
            && cached.size == key_size
            && cached.scale == key_scale
            && cached.theme == *theme
        {
            return cached.drawing.clone();
        }
        let drawing = Rc::new(inner.plot.render_drawing(size, theme, scale));
        inner.cached = Some(CachedDrawing {
            size: key_size,
            scale: key_scale,
            theme: theme.clone(),
            drawing: drawing.clone(),
        });
        drawing
    }

    /// Whether any mark uses Observable Plot's `pointer`, `crosshair`, or `tip` option.
    pub fn has_pointer_marks(&self) -> bool {
        self.0.borrow().plot.has_pointer_marks()
    }

    /// Whether the plot has any interaction (Observable Plot pointer/crosshair/tip or opt-in).
    pub fn interactive(&self) -> bool {
        self.0.borrow().plot.is_interactive()
    }

    /// Whether legacy opt-in `Interaction::enabled` is set.
    pub fn legacy_interactive(&self) -> bool {
        self.0.borrow().plot.interaction.enabled
    }

    /// Run Observable Plot's exact pointer hit-test across all interactive marks.
    pub fn pointer_hit_test(&self, position: Point<Pixels>) -> Vec<PointerMatch> {
        self.0.borrow().plot.pointer_hit_test(position)
    }

    /// Paint the matched interactive marks (`crosshair`, `pointer`, `tip`) onto an overlay [`Painter`].
    pub fn paint_pointer_matches(
        &self,
        matches: &[PointerMatch],
        theme: &PlotTheme,
        scale: f32,
    ) -> Painter {
        self.0
            .borrow()
            .plot
            .paint_pointer_matches(matches, theme, scale)
    }

    /// Legacy opt-in hit-test.
    pub fn hit_test(&self, position: Point<Pixels>) -> Option<HoverHit> {
        self.0.borrow().plot.hit_test(position)
    }

    /// Legacy opt-in keyboard step.
    pub fn step_hover(&self, current: Option<usize>, delta: isize) -> Option<HoverHit> {
        self.0.borrow().plot.step_hover(current, delta)
    }

    /// The plot's legacy interaction settings.
    pub fn interaction(&self) -> Interaction {
        self.0.borrow().plot.interaction.clone()
    }

    pub(crate) fn accessibility_title(&self) -> Option<SharedString> {
        let inner = self.0.borrow();
        let plot = &inner.plot;
        plot.accessibility_label.clone().or_else(|| plot.title.text.clone())
    }

    /// Invoke the plot's `on_hover` callback for the first matched pointer row.
    pub fn emit_hover_matches(&self, matches: &[PointerMatch]) {
        let inner = self.0.borrow();
        let Some(cb) = &inner.plot.on_hover else {
            return;
        };
        let row = matches.first().and_then(|m| {
            inner
                .plot
                .facets_cache
                .as_ref()?
                .get(m.cell)?
                .get(m.mark_index)?
                .rows
                .get(m.row_index)
                .map(|r| &r.row)
        });
        cb(row);
    }

    /// Invoke the plot's `on_hover` callback for the opt-in hover's datum,
    /// `None` once the hover goes. The plot is not borrowed while it runs, so
    /// the callback may read it.
    pub(crate) fn emit_hover_hit(&self, hit: Option<&HoverHit>) {
        let (callback, row) = {
            let inner = self.0.borrow();
            let Some(callback) = inner.plot.on_hover.clone() else {
                return;
            };
            (callback, hit.and_then(|hit| inner.plot.row_for_hit(hit).cloned()))
        };
        callback(row.as_ref());
    }

    /// Invoke the plot's `on_press` callback for `row` of the plot's marks
    /// (`(cell, mark_index, row_index)`), unborrowed while it runs.
    pub(crate) fn emit_press(&self, cell: usize, mark_index: usize, row_index: usize) {
        let (callback, row) = {
            let inner = self.0.borrow();
            let Some(callback) = inner.plot.on_press.clone() else {
                return;
            };
            let row = inner
                .plot
                .facets_cache
                .as_ref()
                .and_then(|facets| facets.get(cell)?.get(mark_index)?.rows.get(row_index))
                .map(|row| row.row.clone());
            (callback, row)
        };
        if let Some(row) = row {
            callback(&row);
        }
    }

    /// Whether the plot reports presses ([`Plot::on_press`]).
    pub(crate) fn takes_presses(&self) -> bool {
        self.0.borrow().plot.on_press.is_some()
    }

    /// Make the element the opt-in tooltip holds ([`Plot::tooltip_content`]).
    pub(crate) fn tooltip_content(&self) -> Option<AnyElement> {
        let make = self.0.borrow().plot.tooltip_content.clone()?;
        Some(make())
    }

    pub(crate) fn custom_tooltip(&self, hit: &HoverHit) -> Option<AnyElement> {
        let inner = self.0.borrow();
        let formatter = inner.plot.tooltip_formatter.as_ref()?;
        let row = inner.plot.row_for_hit(hit)?;
        Some(formatter(row))
    }

    pub fn is_prepared(&self) -> bool {
        self.0.borrow().cached.is_some()
    }

    #[cfg(test)]
    pub(crate) fn with_plot<R>(&self, read: impl FnOnce(&Plot) -> R) -> R {
        read(&self.0.borrow().plot)
    }
}

impl IntoElement for RetainedPlot {
    fn into_element(self) -> AnyElement {
        build_plot_element(self)
    }
}