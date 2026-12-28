//! The browse list: state (which page, which sort, what is downloaded) and what a click on
//! it asks for. The drawing is in `view.rs`.

use super::kids_list::KidsList;
use crate::community::{Request, client::ClientError};
use crate::ui::kit::text_input::TextInput;
use community_proto::api::{ItemKind, ItemSummary, ListPage, ListQuery, Sort};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RowStatus {
    Download,
    Downloaded,
    Update,
}

/// What the player chose on the list.
#[derive(Debug, Clone, PartialEq)]
pub enum ListAction {
    /// Enter in the search field.
    Search,
    Sort(Sort),
    Prev,
    Next,
    Download(ItemSummary),
    Report(ItemSummary),
    Retry,
}

/// What a [`ListAction`] leads to.
pub enum Step {
    Nothing,
    Send(Vec<Request>),
    /// Report this item (an account is needed first).
    Report(ItemSummary),
    /// Open the Add dialog of a light plug-in; `true` for a newer version of one added before.
    AddPlugin(ItemSummary, bool),
}

pub struct ListState {
    pub kind: ItemKind,
    pub search: TextInput,
    pub sort: Sort,
    pub page: u32,
    pub items: Vec<ItemSummary>,
    pub has_more: bool,
    /// Server id -> version downloaded last.
    pub downloaded: HashMap<String, u32>,
    pub loaded: bool,
    /// A new page arrived: the view scrolls back to the top.
    pub scroll_top: bool,
    /// The "For kids" tab, which has its own filters and rows.
    pub kids: KidsList,
}

impl ListState {
    pub fn new() -> Self {
        Self {
            kind: ItemKind::Song,
            search: TextInput::new(60, "Search shared songs"),
            sort: Sort::New,
            page: 0,
            items: Vec::new(),
            has_more: false,
            downloaded: HashMap::new(),
            loaded: false,
            scroll_top: false,
            kids: KidsList::new(),
        }
    }

    pub fn query(&self) -> ListQuery {
        let q = self.search.text.trim();
        ListQuery {
            q: (!q.is_empty()).then(|| q.to_string()),
            sort: self.sort,
            page: self.page,
        }
    }

    pub fn request(&self) -> Request {
        Request::List {
            kind: self.kind,
            query: self.query(),
        }
    }

    pub fn set_kind(&mut self, kind: ItemKind) {
        self.kind = kind;
        self.page = 0;
        self.items.clear();
        self.loaded = false;
    }

    pub fn toggle_sort(&mut self) {
        self.sort = match self.sort {
            Sort::New => Sort::Popular,
            Sort::Popular => Sort::New,
        };
        self.page = 0;
    }

    pub fn next_page(&mut self) -> bool {
        if self.has_more {
            self.page += 1;
        }
        self.has_more
    }

    pub fn prev_page(&mut self) -> bool {
        if self.page > 0 {
            self.page -= 1;
            true
        } else {
            false
        }
    }

    /// Take an answer; an answer for the other tab (sent before it was switched) is dropped.
    pub fn apply_page(&mut self, kind: ItemKind, page: ListPage, downloaded: HashMap<String, u32>) {
        if kind != self.kind {
            return;
        }
        self.items = page.items;
        self.has_more = page.has_more;
        self.downloaded = downloaded;
        self.loaded = true;
        self.scroll_top = true;
    }

    /// Apply a choice to the state and say what to send (or ask for) next.
    pub fn act(&mut self, action: ListAction) -> Step {
        match action {
            ListAction::Search => {
                self.page = 0;
                Step::Send(vec![Request::Info, self.request()])
            }
            ListAction::Sort(sort) => {
                if self.sort != sort {
                    self.toggle_sort();
                }
                Step::Send(vec![Request::Info, self.request()])
            }
            ListAction::Retry => Step::Send(vec![Request::Info, self.request()]),
            ListAction::Prev => {
                if self.prev_page() {
                    Step::Send(vec![self.request()])
                } else {
                    Step::Nothing
                }
            }
            ListAction::Next => {
                if self.next_page() {
                    Step::Send(vec![self.request()])
                } else {
                    Step::Nothing
                }
            }
            ListAction::Download(item) if item.kind == ItemKind::LightPlugin => {
                let update = self.row_status(&item) == RowStatus::Update;
                Step::AddPlugin(item, update)
            }
            ListAction::Download(item) => Step::Send(vec![Request::Download {
                kind: item.kind,
                id: item.id,
                version: item.version,
            }]),
            ListAction::Report(item) => Step::Report(item),
        }
    }

    pub fn mark_downloaded(&mut self, id: &str, version: u32) {
        self.downloaded.insert(id.to_string(), version);
    }

    pub fn row_status(&self, item: &ItemSummary) -> RowStatus {
        match self.downloaded.get(&item.id) {
            None => RowStatus::Download,
            Some(v) if *v < item.version => RowStatus::Update,
            Some(_) => RowStatus::Downloaded,
        }
    }
}

/// A server error as the page's inline line, with whether Retry applies.
pub fn error_line(e: &ClientError) -> (String, bool) {
    (
        super::user_message(e),
        matches!(e, ClientError::Unreachable),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(id: &str, version: u32) -> ItemSummary {
        ItemSummary {
            kind: ItemKind::Song,
            id: id.into(),
            title: "T".into(),
            subtitle: "S".into(),
            difficulty: 2,
            tags: vec![],
            uploader: "u".into(),
            downloads: 0,
            uploaded_at: 0,
            version,
        }
    }

    #[test]
    fn row_status_follows_downloaded_version() {
        let mut l = ListState::new();
        assert_eq!(l.row_status(&item("a", 1)), RowStatus::Download);
        l.mark_downloaded("a", 1);
        assert_eq!(l.row_status(&item("a", 1)), RowStatus::Downloaded);
        assert_eq!(l.row_status(&item("a", 2)), RowStatus::Update);
    }

    #[test]
    fn paging_sort_and_query() {
        let mut l = ListState::new();
        assert!(!l.prev_page());
        assert!(!l.next_page(), "no next page until the server says so");
        l.has_more = true;
        assert!(l.next_page());
        assert_eq!(l.page, 1);
        l.toggle_sort();
        assert_eq!((l.page, l.sort), (0, Sort::Popular), "sorting starts over");
        l.search.type_in("  moon ", 0);
        assert_eq!(l.query().q.as_deref(), Some("moon"));
        l.set_kind(ItemKind::Course);
        assert!(!l.loaded && l.items.is_empty());
    }

    #[test]
    fn answer_for_the_other_tab_is_dropped() {
        let mut l = ListState::new();
        let page = ListPage {
            items: vec![item("a", 1)],
            page: 0,
            has_more: true,
        };
        l.apply_page(ItemKind::Course, page.clone(), HashMap::new());
        assert!(l.items.is_empty());
        l.apply_page(ItemKind::Song, page, HashMap::new());
        assert_eq!(l.items.len(), 1);
        assert!(l.has_more && l.loaded);
    }

    #[test]
    fn a_plug_ins_add_opens_its_dialog_and_never_downloads() {
        let mut l = ListState::new();
        l.set_kind(ItemKind::LightPlugin);
        let mut i = item("ann/glow", 2);
        i.kind = ItemKind::LightPlugin;
        assert!(matches!(
            l.act(ListAction::Download(i.clone())),
            Step::AddPlugin(_, false)
        ));
        l.mark_downloaded("ann/glow", 1);
        assert!(matches!(
            l.act(ListAction::Download(i)),
            Step::AddPlugin(_, true)
        ));
    }
}
