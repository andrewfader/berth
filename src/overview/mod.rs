pub mod corner;
pub mod layout;
pub mod paint;

use std::collections::BTreeSet;

use crate::windows::{AppId, WindowId};

pub const MOST_APPS: usize = 8;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Pick {
    Window(WindowId),
    App(AppId),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Whereabouts {
    Everywhere,
    Workspace(usize),
    Elsewhere,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Placed {
    pub window: WindowId,
    pub words: String,
    pub whereabouts: Whereabouts,
}

pub struct Overview {
    windows: Vec<Placed>,
    apps: Vec<(AppId, String)>,
    workspace: Option<usize>,
    query: String,
    selected: usize,
}

impl Overview {
    pub fn open(windows: Vec<Placed>, apps: Vec<(AppId, String)>, workspace: Option<usize>) -> Self {
        Self {
            windows,
            apps,
            workspace,
            query: String::new(),
            selected: 0,
        }
    }

    pub fn workspace(&self) -> Option<usize> {
        self.workspace
    }

    pub fn scroll(&mut self, by: isize) -> Option<usize> {
        let current = self.workspace?;
        let occupied: Vec<usize> = self
            .windows
            .iter()
            .filter_map(|placed| match placed.whereabouts {
                Whereabouts::Workspace(workspace) => Some(workspace),
                _ => None,
            })
            .chain([current])
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        let at = occupied.iter().position(|workspace| *workspace == current)? as isize;
        let next = occupied[(at + by).rem_euclid(occupied.len() as isize) as usize];
        if next == current {
            return None;
        }
        self.workspace = Some(next);
        self.selected = 0;
        Some(next)
    }

    fn in_view(&self, placed: &Placed) -> bool {
        match (placed.whereabouts, self.workspace) {
            (_, None) | (Whereabouts::Everywhere, _) => true,
            (Whereabouts::Workspace(workspace), Some(shown)) => workspace == shown,
            (Whereabouts::Elsewhere, Some(_)) => false,
        }
    }

    pub fn query(&self) -> &str {
        &self.query
    }

    pub fn typed(&mut self, text: &str) {
        self.query
            .extend(text.chars().filter(|letter| !letter.is_control()));
        self.selected = 0;
    }

    pub fn erased(&mut self) {
        self.query.pop();
        self.selected = 0;
    }

    pub fn windows(&self) -> Vec<WindowId> {
        let wanted = self.query.to_lowercase();
        self.windows
            .iter()
            .filter(|placed| match wanted.is_empty() {
                true => self.in_view(placed),
                false => placed.words.to_lowercase().contains(&wanted),
            })
            .map(|placed| placed.window)
            .collect()
    }

    pub fn apps(&self) -> Vec<AppId> {
        let wanted = self.query.to_lowercase();
        if wanted.is_empty() {
            return Vec::new();
        }
        let named = |from_the_start: bool| {
            let wanted = wanted.clone();
            self.apps.iter().filter(move |(_, name)| {
                let name = name.to_lowercase();
                name.contains(&wanted) && name.starts_with(&wanted) == from_the_start
            })
        };
        named(true)
            .chain(named(false))
            .take(MOST_APPS)
            .map(|(app, _)| app.clone())
            .collect()
    }

    pub fn picks(&self) -> Vec<Pick> {
        let windows = self.windows().into_iter().map(Pick::Window);
        windows.chain(self.apps().into_iter().map(Pick::App)).collect()
    }

    pub fn selected(&self) -> Option<Pick> {
        self.picks().into_iter().nth(self.selected)
    }

    pub fn selected_index(&self) -> usize {
        self.selected
    }

    pub fn select(&mut self, index: usize) {
        if index < self.picks().len() {
            self.selected = index;
        }
    }

    pub fn numbered(&self, number: usize) -> Option<Pick> {
        let window = *self.windows().get(number.checked_sub(1)?)?;
        Some(Pick::Window(window))
    }

    pub fn step(&mut self, by: isize) {
        let count = self.picks().len() as isize;
        if count > 0 {
            self.selected = (self.selected as isize + by).rem_euclid(count) as usize;
        }
    }

    pub fn forget(&mut self, window: WindowId) {
        self.windows.retain(|placed| placed.window != window);
        self.selected = self.selected.min(self.picks().len().saturating_sub(1));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn placed(window: u32, words: &str, whereabouts: Whereabouts) -> Placed {
        Placed {
            window: WindowId(window),
            words: words.to_owned(),
            whereabouts,
        }
    }

    fn overview() -> Overview {
        Overview::open(
            vec![
                placed(1, "Inbox — Mail", Whereabouts::Everywhere),
                placed(2, "notes.txt — Editor", Whereabouts::Everywhere),
                placed(3, "Terminal", Whereabouts::Everywhere),
            ],
            vec![
                (AppId::new("calculator"), "Calculator".to_owned()),
                (AppId::new("editor"), "Text Editor".to_owned()),
                (AppId::new("mail"), "Mail".to_owned()),
                (AppId::new("terminal"), "Terminal".to_owned()),
            ],
            None,
        )
    }

    fn over_four_workspaces() -> Overview {
        Overview::open(
            vec![
                placed(1, "Mail", Whereabouts::Workspace(0)),
                placed(2, "Editor", Whereabouts::Workspace(2)),
                placed(3, "Clock", Whereabouts::Everywhere),
                placed(4, "Terminal", Whereabouts::Workspace(0)),
                placed(5, "Music", Whereabouts::Elsewhere),
                placed(6, "Notes", Whereabouts::Workspace(3)),
            ],
            Vec::new(),
            Some(0),
        )
    }

    #[test]
    fn it_opens_on_the_windows_of_the_current_workspace_and_those_shown_on_every_one() {
        let overview = over_four_workspaces();

        assert_eq!(overview.windows(), [WindowId(1), WindowId(3), WindowId(4)]);
    }

    #[test]
    fn scrolling_moves_on_to_the_next_workspace_that_has_windows() {
        let mut overview = over_four_workspaces();

        assert_eq!(overview.scroll(1), Some(2));
        assert_eq!(overview.windows(), [WindowId(2), WindowId(3)]);
        assert_eq!(overview.scroll(1), Some(3));
        assert_eq!(overview.windows(), [WindowId(3), WindowId(6)]);
    }

    #[test]
    fn scrolling_past_the_last_workspace_with_windows_wraps_around_to_the_first() {
        let mut overview = over_four_workspaces();

        assert_eq!(overview.scroll(-1), Some(3));
        assert_eq!(overview.scroll(1), Some(0));
        assert_eq!(overview.scroll(3), None);
        assert_eq!(overview.workspace(), Some(0));
    }

    #[test]
    fn an_empty_workspace_it_opened_on_drops_out_of_the_round_once_left() {
        let mut overview = Overview::open(
            vec![placed(1, "Mail", Whereabouts::Workspace(0))],
            Vec::new(),
            Some(1),
        );

        assert_eq!(overview.windows(), []);
        assert_eq!(overview.scroll(1), Some(0));
        assert_eq!(overview.scroll(1), None);
    }

    #[test]
    fn with_only_one_workspace_in_use_scrolling_goes_nowhere() {
        let mut overview = Overview::open(
            vec![placed(1, "Mail", Whereabouts::Workspace(0))],
            Vec::new(),
            Some(0),
        );

        assert_eq!(overview.scroll(1), None);
        assert_eq!(overview.scroll(-1), None);
    }

    #[test]
    fn without_workspaces_every_window_is_shown_and_scrolling_goes_nowhere() {
        let mut overview = overview();

        assert_eq!(overview.scroll(1), None);
        assert_eq!(overview.windows().len(), 3);
    }

    #[test]
    fn scrolling_selects_the_first_window_of_the_workspace_it_arrives_at() {
        let mut overview = over_four_workspaces();
        overview.select(2);

        overview.scroll(1);

        assert_eq!(overview.selected(), Some(Pick::Window(WindowId(2))));
    }

    #[test]
    fn a_search_looks_through_every_workspace() {
        let mut overview = over_four_workspaces();

        overview.typed("o");

        assert_eq!(overview.windows(), [WindowId(2), WindowId(3), WindowId(6)]);
    }

    #[test]
    fn it_opens_on_every_window_with_the_most_recent_one_selected() {
        let overview = overview();

        assert_eq!(overview.windows(), [WindowId(1), WindowId(2), WindowId(3)]);
        assert_eq!(overview.apps(), []);
        assert_eq!(overview.selected(), Some(Pick::Window(WindowId(1))));
    }

    #[test]
    fn typing_narrows_the_windows_and_brings_up_matching_apps() {
        let mut overview = overview();

        overview.typed("edit");

        assert_eq!(overview.windows(), [WindowId(2)]);
        assert_eq!(overview.apps(), [AppId::new("editor")]);
        assert_eq!(overview.selected(), Some(Pick::Window(WindowId(2))));
    }

    #[test]
    fn the_search_does_not_care_about_case() {
        let mut overview = overview();

        overview.typed("MAIL");

        assert_eq!(overview.windows(), [WindowId(1)]);
        assert_eq!(overview.apps(), [AppId::new("mail")]);
    }

    #[test]
    fn when_no_window_matches_the_first_matching_app_is_selected() {
        let mut overview = overview();

        overview.typed("calc");

        assert_eq!(overview.selected(), Some(Pick::App(AppId::new("calculator"))));
    }

    #[test]
    fn apps_whose_name_starts_with_the_search_come_before_those_that_merely_contain_it() {
        let mut overview = Overview::open(
            Vec::new(),
            vec![
                (AppId::new("a"), "Solitaire".to_owned()),
                (AppId::new("b"), "Terminal".to_owned()),
            ],
            None,
        );

        overview.typed("t");

        assert_eq!(overview.apps(), [AppId::new("b"), AppId::new("a")]);
    }

    #[test]
    fn no_more_apps_are_offered_than_fit_in_a_row() {
        let many = (0..30)
            .map(|number| (AppId::new(format!("app{number}")), format!("App {number}")))
            .collect();
        let mut overview = Overview::open(Vec::new(), many, None);

        overview.typed("app");

        assert_eq!(overview.apps().len(), MOST_APPS);
    }

    #[test]
    fn erasing_widens_the_search_again() {
        let mut overview = overview();
        overview.typed("term");

        overview.erased();
        overview.erased();
        overview.erased();
        overview.erased();

        assert_eq!(overview.query(), "");
        assert_eq!(overview.windows().len(), 3);
    }

    #[test]
    fn the_selection_walks_through_windows_then_apps_and_wraps_around() {
        let mut overview = overview();
        overview.typed("te");

        overview.step(1);
        assert_eq!(overview.selected(), Some(Pick::Window(WindowId(3))));
        overview.step(1);
        assert_eq!(overview.selected(), Some(Pick::App(AppId::new("editor"))));
        overview.step(2);
        assert_eq!(overview.selected(), Some(Pick::Window(WindowId(2))));
        overview.step(-1);
        assert_eq!(overview.selected(), Some(Pick::App(AppId::new("terminal"))));
    }

    #[test]
    fn windows_are_numbered_from_one_in_the_order_they_are_shown() {
        let mut overview = overview();

        assert_eq!(overview.numbered(1), Some(Pick::Window(WindowId(1))));
        assert_eq!(overview.numbered(3), Some(Pick::Window(WindowId(3))));
        assert_eq!(overview.numbered(4), None);
        assert_eq!(overview.numbered(0), None);

        overview.typed("term");
        assert_eq!(overview.numbered(1), Some(Pick::Window(WindowId(3))));
    }

    #[test]
    fn pointing_at_something_selects_it() {
        let mut overview = overview();

        overview.select(2);
        overview.select(99);

        assert_eq!(overview.selected(), Some(Pick::Window(WindowId(3))));
    }

    #[test]
    fn a_window_that_closes_drops_out_and_the_selection_stays_valid() {
        let mut overview = overview();
        overview.select(2);

        overview.forget(WindowId(3));

        assert_eq!(overview.windows(), [WindowId(1), WindowId(2)]);
        assert_eq!(overview.selected(), Some(Pick::Window(WindowId(2))));
    }

    #[test]
    fn typed_control_characters_are_not_part_of_the_search() {
        let mut overview = overview();

        overview.typed("\u{1b}t\r");

        assert_eq!(overview.query(), "t");
    }

    #[test]
    fn nothing_is_selected_when_nothing_matches() {
        let mut overview = overview();

        overview.typed("zzzz");

        assert_eq!(overview.selected(), None);
        overview.step(1);
        assert_eq!(overview.selected(), None);
    }
}
