//! Menu bar wiring: layout + hit-testing of titles and dropdown rows (pure), item id -> command mapping,
//! and the draw/click glue for `State`. Measurements follow `Blender 6.0 UI.html` `.mmn` (popup menu).
use crate::ui_menu_items::{self as items, Item, ItemId};
use crate::ui_menubar::{Event, MenuBar};
use crate::{theme, Action, State, Ui};

pub(crate) const ROW_H: f32 = 25.0;
pub(crate) const SEP_H: f32 = 7.0;
pub(crate) const PAD: f32 = 4.0;
pub(crate) const MIN_W: f32 = 176.0;
pub(crate) const TITLE_PAD: f32 = 12.0;

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Cmd {
    Act(Action),
    Undo,
    ResetSculpt,
    SaveSculpt,
    LoadSculpt,
    ResetCamera,
    FrameAll,
}

/// What a menu item runs.
pub(crate) fn cmd_for(id: ItemId) -> Cmd {
    match id {
        ItemId::SaveMpz => Cmd::Act(Action::SaveMpz),
        ItemId::LoadMpz => Cmd::Act(Action::LoadMpz),
        ItemId::SaveSculpt => Cmd::SaveSculpt,
        ItemId::LoadSculpt => Cmd::LoadSculpt,
        ItemId::Undo => Cmd::Undo,
        ItemId::ResetSculpt => Cmd::ResetSculpt,
        ItemId::ToggleSculpt => Cmd::Act(Action::ToggleSculpt),
        ItemId::ToggleDeform => Cmd::Act(Action::ToggleDeform),
        ItemId::CycleBrush => Cmd::Act(Action::CycleBrush),
        ItemId::ToggleNoise => Cmd::Act(Action::ToggleNoise),
        ItemId::ShadeSolid => Cmd::Act(Action::SetView(0)),
        ItemId::ShadeWire => Cmd::Act(Action::SetView(1)),
        ItemId::ShadeHeat => Cmd::Act(Action::SetView(2)),
        ItemId::ToggleLod => Cmd::Act(Action::ToggleLod),
        ItemId::ToggleAuto => Cmd::Act(Action::ToggleAuto),
        ItemId::ToggleVsync => Cmd::Act(Action::ToggleVsync),
        ItemId::ResetCamera => Cmd::ResetCamera,
        ItemId::FrameAll => Cmd::FrameAll,
        ItemId::ExportGltf(n) => Cmd::Act(match n {
            1_000_000 => Action::Export1M,
            10_000_000 => Action::Export10M,
            _ => Action::Export100M,
        }),
        ItemId::ExportFbx(n) => Cmd::Act(match n {
            1_000_000 => Action::ExportFbx1M,
            10_000_000 => Action::ExportFbx10M,
            _ => Action::ExportFbx100M,
        }),
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Row {
    pub y: f32,
    pub h: f32,
    pub id: Option<ItemId>,
}

/// Stack rows from `y0` (popup top + padding); separators have `id == None`.
pub(crate) fn layout_rows(list: &[Item], y0: f32) -> Vec<Row> {
    let mut y = y0;
    list.iter()
        .map(|it| {
            let (h, id) = match it {
                Item::Entry { id, .. } => (ROW_H, Some(*id)),
                Item::Separator => (SEP_H, None),
            };
            let r = Row { y, h, id };
            y += h;
            r
        })
        .collect()
}

pub(crate) fn popup_height(list: &[Item]) -> f32 {
    list.iter().map(|it| if matches!(it, Item::Entry { .. }) { ROW_H } else { SEP_H }).sum::<f32>() + 2.0 * PAD + 2.0
}

#[derive(Clone, Debug, Default)]
pub(crate) struct MenuLayout {
    pub titles: Vec<(f32, f32)>, // x, width per title
    pub bar_h: f32,
    pub popup: (f32, f32, f32, f32),
    pub rows: Vec<Row>,
}

pub(crate) struct MenuState {
    pub bar: MenuBar,
    pub lay: MenuLayout,
}

impl MenuState {
    pub(crate) fn new() -> Self {
        MenuState { bar: MenuBar::new(items::TITLES.len()), lay: MenuLayout::default() }
    }

    pub(crate) fn title_at(&self, p: (f32, f32)) -> Option<usize> {
        if p.1 < 0.0 || p.1 >= self.lay.bar_h {
            return None;
        }
        self.lay.titles.iter().position(|&(x, w)| p.0 >= x && p.0 < x + w)
    }

    fn in_popup(&self, p: (f32, f32)) -> bool {
        let (x, y, w, h) = self.lay.popup;
        self.bar.open.is_some() && p.0 >= x && p.0 < x + w && p.1 >= y && p.1 < y + h
    }

    pub(crate) fn row_at(&self, p: (f32, f32)) -> Option<ItemId> {
        if !self.in_popup(p) {
            return None;
        }
        self.lay.rows.iter().find(|r| p.1 >= r.y && p.1 < r.y + r.h).and_then(|r| r.id)
    }

    /// Left press at `p` (UI px). Returns (consumed, item to run).
    pub(crate) fn press(&mut self, p: (f32, f32)) -> (bool, Option<ItemId>) {
        if self.bar.open.is_some() {
            if let Some(id) = self.row_at(p) {
                self.bar.esc();
                return (true, Some(id));
            }
            if self.in_popup(p) {
                return (true, None);
            }
            let t = self.title_at(p);
            self.bar.click(t);
            return (true, None);
        }
        match self.title_at(p) {
            Some(t) => {
                self.bar.click(Some(t));
                (true, None)
            }
            None => (false, None),
        }
    }

    /// Cursor move; true when the open menu changed (needs redraw).
    pub(crate) fn hover(&mut self, p: (f32, f32)) -> bool {
        let t = self.title_at(p);
        self.bar.hover(t) != Event::None
    }
}

impl State {
    pub(crate) fn menu_run(&mut self, c: Cmd) {
        match c {
            Cmd::Act(a) => self.apply(a),
            Cmd::Undo => self.undo(),
            Cmd::ResetSculpt => self.reset_sculpt = true,
            Cmd::SaveSculpt => self.save_sculpt(),
            Cmd::LoadSculpt => self.load_sculpt(),
            Cmd::ResetCamera => self.cam = crate::Camera::new(),
            Cmd::FrameAll => {
                let sp = self.mesh.cpu_pb.iter().map(|p| (p.center, p.radius));
                if let Some((c, r)) = crate::view_frame::enclosing_sphere(sp) {
                    let asp = self.config.width as f32 / (self.config.height as f32).max(1.0);
                    self.cam.target = c;
                    self.cam.dist = crate::view_frame::fit_distance(r, crate::FOV_Y, asp).clamp(crate::MIN_SURF, 12.0);
                }
            }
        }
    }

    /// Mouse press in window px; true when the menu bar consumed it.
    pub(crate) fn menu_press(&mut self, k: f32) -> bool {
        let p = (self.mouse.0 / k, self.mouse.1 / k);
        let (used, id) = self.menu.press(p);
        self.redraw = self.redraw.max(2);
        if let Some(id) = id {
            self.menu_run(cmd_for(id));
        }
        used
    }
}

/// Draw titles (highlight for the open one) and the open dropdown; stores the layout for hit-testing.
/// `x0` = x of the first title, `bar_h` = menu bar height; `mouse` in UI px.
pub(crate) fn draw(ui: &mut Ui, menu: &mut MenuState, x0: f32, bar_h: f32, mouse: (f32, f32)) {
    let (txt, fs) = (theme::POPUP_TEXT, 12.0);
    let mut titles = Vec::with_capacity(items::TITLES.len());
    let mut mx = x0;
    for name in items::TITLES {
        let w = ui.tw(name, fs) + 2.0 * TITLE_PAD;
        titles.push((mx, w));
        if menu.bar.open == Some(titles.len() - 1) {
            ui.fill(mx, 4.0, w, bar_h - 8.0, theme::POPUP_HOVER, 1.0);
        }
        ui.textc(mx + TITLE_PAD, bar_h / 2.0, fs, name, if menu.bar.open == Some(titles.len() - 1) { theme::TEXT_SEL } else { theme::TEXT });
        mx += w;
    }
    menu.lay.titles = titles;
    menu.lay.bar_h = bar_h;
    menu.lay.rows.clear();
    let Some(open) = menu.bar.open else { return };
    let list = items::items(open);
    if list.is_empty() {
        menu.lay.popup = (0.0, 0.0, 0.0, 0.0);
        return;
    }
    let mut w = MIN_W;
    for it in list {
        if let Item::Entry { label, shortcut, .. } = it {
            w = w.max(PAD * 2.0 + 20.0 + ui.tw(label, fs) + 14.0 + ui.tw(shortcut, fs) + 12.0 + 2.0);
        }
    }
    let (x, y, h) = (menu.lay.titles[open].0, bar_h, popup_height(list));
    menu.lay.popup = (x, y, w, h);
    ui.fill(x, y, w, h, theme::WIDGET_OUTLINE, 1.0);
    ui.fill(x + 1.0, y + 1.0, w - 2.0, h - 2.0, theme::POPUP_BG, 1.0);
    menu.lay.rows = layout_rows(list, y + 1.0 + PAD);
    for (r, it) in menu.lay.rows.iter().zip(list) {
        match it {
            Item::Separator => ui.fill(x + 1.0 + PAD, r.y + SEP_H / 2.0 - 0.5, w - 2.0 - 2.0 * PAD, 1.0, theme::POPUP_SEP, 1.0),
            Item::Entry { label, shortcut, .. } => {
                let hot = mouse.0 >= x && mouse.0 < x + w && mouse.1 >= r.y && mouse.1 < r.y + r.h;
                let (rx, rw) = (x + 1.0 + PAD, w - 2.0 - 2.0 * PAD);
                if hot {
                    ui.fill(rx, r.y, rw, r.h, theme::POPUP_HOVER, 1.0);
                }
                let cy = r.y + r.h / 2.0;
                ui.textc(rx + 20.0, cy, fs, label, if hot { theme::TEXT_SEL } else { txt });
                ui.textr(rx + rw - 12.0, cy, fs, shortcut, if hot { theme::POPUP_SHORTCUT_HOT } else { theme::POPUP_SHORTCUT });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn laid_out(open: usize) -> MenuState {
        let mut m = MenuState::new();
        m.lay.bar_h = 32.0;
        m.lay.titles = (0..6).map(|i| (50.0 + 60.0 * i as f32, 56.0)).collect();
        m.bar.open = Some(open);
        let list = items::items(open);
        m.lay.popup = (m.lay.titles[open].0, 32.0, 176.0, popup_height(list));
        m.lay.rows = layout_rows(list, 32.0 + 1.0 + PAD);
        m
    }

    #[test]
    fn every_item_maps_to_a_command() {
        for t in 0..items::TITLES.len() {
            for it in items::items(t) {
                if let Item::Entry { id, .. } = it {
                    let _ = cmd_for(*id);
                }
            }
        }
    }

    #[test]
    fn id_to_action_mapping() {
        assert!(cmd_for(ItemId::SaveMpz) == Cmd::Act(Action::SaveMpz));
        assert!(cmd_for(ItemId::ShadeWire) == Cmd::Act(Action::SetView(1)));
        assert!(cmd_for(ItemId::ShadeSolid) == Cmd::Act(Action::SetView(0)));
        assert!(cmd_for(ItemId::ExportFbx(10_000_000)) == Cmd::Act(Action::ExportFbx10M));
        assert!(cmd_for(ItemId::ExportGltf(1_000_000)) == Cmd::Act(Action::Export1M));
        assert!(cmd_for(ItemId::Undo) == Cmd::Undo);
    }

    #[test]
    fn rows_stack_and_separators_have_no_id() {
        let l = items::items(0);
        let rows = layout_rows(l, 10.0);
        assert_eq!(rows[0].y, 10.0);
        assert_eq!(rows[1].y, 10.0 + ROW_H);
        assert_eq!(rows[2].id, None);
        assert_eq!(rows[3].y, 10.0 + 2.0 * ROW_H + SEP_H);
    }

    #[test]
    fn click_title_opens_then_row_runs_and_closes() {
        let mut m = MenuState::new();
        m.lay.bar_h = 32.0;
        m.lay.titles = (0..6).map(|i| (50.0 + 60.0 * i as f32, 56.0)).collect();
        assert_eq!(m.press((10.0, 10.0)), (false, None));
        assert_eq!(m.press((60.0, 10.0)), (true, None));
        assert_eq!(m.bar.open, Some(0));
        let mut m = laid_out(0);
        let y = m.lay.rows[0].y + 5.0;
        assert_eq!(m.press((60.0, y)), (true, Some(ItemId::SaveMpz)));
        assert_eq!(m.bar.open, None);
    }

    #[test]
    fn separator_and_padding_keep_menu_open_outside_closes() {
        let mut m = laid_out(0);
        let sep = m.lay.rows[2].y + 1.0;
        assert_eq!(m.press((60.0, sep)), (true, None));
        assert_eq!(m.bar.open, Some(0));
        assert_eq!(m.press((600.0, 400.0)), (true, None));
        assert_eq!(m.bar.open, None);
    }

    #[test]
    fn hover_switches_open_menu() {
        let mut m = laid_out(0);
        assert!(m.hover((115.0, 10.0)));
        assert_eq!(m.bar.open, Some(1));
        let mut c = MenuState::new();
        c.lay.bar_h = 32.0;
        c.lay.titles = vec![(50.0, 56.0)];
        assert!(!c.hover((60.0, 10.0)));
    }
}
