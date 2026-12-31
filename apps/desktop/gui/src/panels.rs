use hytte_client::Panel;
use rune::Spring;

pub const GAP: f32 = 8.0;
pub const SIDEBAR: f32 = 264.0;
const COLLAPSED: f32 = 76.0;
pub const SLIDE: Spring = Spring::new(0.3, 0.0);
const WIDE_FROM: f32 = 1360.0;
const WIDE_SIDE: f32 = 368.0;
const SMALLEST_MAIN: f32 = 328.0;
const ROOMY_MAIN: f32 = 540.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layout {
    pub has_sidebar: bool,
    pub has_agenda: bool,
    pub side: f32,
    main: f32,
}

impl Layout {
    pub fn new(window: f32, open: &[Panel]) -> Self {
        let mut layout = Self {
            has_sidebar: false,
            has_agenda: false,
            side: if window < WIDE_FROM { 320.0 } else { WIDE_SIDE },
            main: window - COLLAPSED - GAP,
        };
        for panel in open.iter().rev() {
            let (cost, shown) = match panel {
                Panel::Sidebar => (SIDEBAR - COLLAPSED, &mut layout.has_sidebar),
                Panel::Agenda => (layout.side + GAP, &mut layout.has_agenda),
            };
            if layout.main - cost >= SMALLEST_MAIN {
                layout.main -= cost;
                *shown = true;
            }
        }
        layout
    }

    pub fn is_wide(&self) -> bool {
        self.side >= WIDE_SIDE
    }

    pub fn is_narrow(&self) -> bool {
        self.main < ROOMY_MAIN
    }

    pub const fn shows(&self, panel: Panel) -> bool {
        match panel {
            Panel::Sidebar => self.has_sidebar,
            Panel::Agenda => self.has_agenda,
        }
    }

    pub const fn navigation(&self) -> f32 {
        if self.has_sidebar { SIDEBAR } else { COLLAPSED }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BOTH: [Panel; 2] = [Panel::Sidebar, Panel::Agenda];

    #[test]
    fn both_panels_fit_beside_half_a_screen() {
        let layout = Layout::new(928.0, &BOTH);
        assert!(layout.has_sidebar && layout.has_agenda);
    }

    #[test]
    fn the_panel_opened_last_wins_the_space() {
        let agenda_last = Layout::new(900.0, &BOTH);
        assert!(agenda_last.has_agenda && !agenda_last.has_sidebar);
        let sidebar_last = Layout::new(900.0, &[Panel::Agenda, Panel::Sidebar]);
        assert!(sidebar_last.has_sidebar && !sidebar_last.has_agenda);
    }
}
