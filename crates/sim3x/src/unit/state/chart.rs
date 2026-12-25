//! What the display remembers of the terminal chart it shows.

/// How much larger a chart is drawn a step closer.
const STEP: f32 = 1.4;
/// The closest step.
const CLOSEST: i32 = 4;
/// The step that shows the whole page. The next one fits its width.
const WHOLE: i32 = -1;

/// How large a page is drawn and the part of the screen it is seen through, pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Extent {
    pub(crate) page: [f32; 2],
    pub(crate) view: [f32; 2],
}

/// What is done to a chart.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum ChartAct {
    /// Dragging moves it.
    Look(Extent),
    /// Draws it larger, or smaller when negative, by steps.
    Zoom(i32),
    /// Gives it the whole page, or lets the rest of the page back.
    Expand,
    /// Shows another of the airport's charts.
    Choose(usize),
}

/// Which chart is looked at and how.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct ChartLook {
    airport: Option<String>,
    /// The chart's place in the list of the airport's.
    pub(crate) chosen: usize,
    /// It has the whole page.
    pub(crate) expanded: bool,
    step: i32,
    /// The point of the page in the middle of the view, as parts of its width and height.
    /// Zero is its upper edge, which is where a page is first read.
    middle: [f32; 2],
}

/// `middle` where the page still fills the view, or the page's own middle if it is smaller.
fn held(middle: [f32; 2], extent: Extent) -> [f32; 2] {
    let [x, y] = middle;
    let [wide, high] = extent.page;
    let [view_w, view_h] = extent.view;
    [(x, view_w / wide), (y, view_h / high)].map(|(at, seen)| {
        if seen >= 1.0 {
            0.5
        } else {
            at.clamp(seen / 2.0, 1.0 - seen / 2.0)
        }
    })
}

impl ChartLook {
    /// Starts anew when another airport is looked at.
    pub(super) fn follow(&mut self, airport: Option<&str>) {
        if self.airport.as_deref() != airport {
            *self = Self {
                airport: airport.map(str::to_owned),
                middle: [0.5, 0.0],
                ..Self::default()
            };
        }
    }

    /// Does what a button of the chart does.
    pub(crate) fn act(&mut self, act: ChartAct) {
        match act {
            ChartAct::Look(_) => {}
            ChartAct::Zoom(steps) => self.step = (self.step + steps).clamp(WHOLE, CLOSEST),
            ChartAct::Expand => self.expanded = !self.expanded,
            ChartAct::Choose(chart) => {
                self.chosen = chart;
                self.step = 0;
                self.middle = [0.5, 0.0];
            }
        }
    }

    /// Moves the page by as many pixels.
    pub(crate) fn drag(&mut self, by: [f32; 2], extent: Extent) {
        let [x, y] = held(self.middle, extent);
        let [wide, high] = extent.page;
        let [right, down] = by;
        self.middle = held([x - right / wide, y - down / high], extent);
    }

    /// How large a page is drawn whose width is `aspect` of its height, and which point of
    /// it is in the middle of a view of the size `view`.
    pub(crate) fn seen(&self, aspect: f32, view: [f32; 2]) -> (Extent, [f32; 2]) {
        let [view_w, view_h] = view;
        let whole = view_w.min(view_h * aspect);
        let wide = if self.step == WHOLE {
            whole
        } else {
            view_w * STEP.powi(self.step)
        };
        let extent = Extent {
            page: [wide, wide / aspect],
            view,
        };
        (extent, held(self.middle, extent))
    }
}
