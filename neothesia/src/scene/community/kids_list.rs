//! The "For kids" list: which filter, which page, and what each pack is to the children of
//! this computer. The drawing is in `kids_view.rs`.

use std::collections::HashMap;
use std::path::Path;

use community_proto::api::{ItemSummary, ListPage, ListQuery, Sort};
use kids_pack::{PackKind, Picture};

use crate::community::Request;
use crate::community::client::KidsFilter;
use crate::community::kids::{self, Installed};
use crate::ui::kit::text_input::TextInput;

/// The one filter in use.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum KidsChip {
    #[default]
    All,
    Games,
    Courses,
    Age3,
    Age4,
    Age5,
}

impl KidsChip {
    pub const ALL: [KidsChip; 6] = [
        KidsChip::All,
        KidsChip::Games,
        KidsChip::Courses,
        KidsChip::Age3,
        KidsChip::Age4,
        KidsChip::Age5,
    ];

    pub fn label(self) -> &'static str {
        match self {
            KidsChip::All => "All",
            KidsChip::Games => "Games",
            KidsChip::Courses => "Courses",
            KidsChip::Age3 => "3 and up",
            KidsChip::Age4 => "4 and up",
            KidsChip::Age5 => "5 and up",
        }
    }

    pub fn filter(self) -> KidsFilter {
        let kind = match self {
            KidsChip::Games => Some(PackKind::Game),
            KidsChip::Courses => Some(PackKind::Course),
            _ => None,
        };
        let age = match self {
            KidsChip::Age3 => Some(3),
            KidsChip::Age4 => Some(4),
            KidsChip::Age5 => Some(5),
            _ => None,
        };
        KidsFilter { kind, age }
    }
}

/// What a pack's button says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KidsStatus {
    Add,
    Added,
    Update,
}

/// The picture the server took from the file. An unknown one reads as the first.
pub fn picture_of(tags: &[String]) -> Picture {
    tags.iter()
        .find_map(|t| match t.strip_prefix("pic-")? {
            "moon" => Some(Picture::Moon),
            "star" => Some(Picture::Star),
            "bell" => Some(Picture::Bell),
            "boat" => Some(Picture::Boat),
            "house" => Some(Picture::House),
            "heart" => Some(Picture::Heart),
            "fish" => Some(Picture::Fish),
            "tree" => Some(Picture::Tree),
            _ => None,
        })
        .unwrap_or(Picture::Moon)
}

/// "4 and up", when the item says an age from 3 to 6.
pub fn age_label(tags: &[String]) -> Option<String> {
    tags.iter().find_map(|t| {
        let age: u8 = t.strip_prefix("age-")?.parse().ok()?;
        (3..=6).contains(&age).then(|| format!("{age} and up"))
    })
}

/// "Course, 5 stones, by lina".
pub fn by_line(item: &ItemSummary) -> String {
    format!("{}, by {}", item.subtitle, item.uploader)
}

pub struct KidsList {
    pub chip: KidsChip,
    pub search: TextInput,
    pub sort: Sort,
    pub page: u32,
    pub items: Vec<ItemSummary>,
    pub has_more: bool,
    pub loaded: bool,
    /// By server id. Read from the children's folders on events, never while drawing.
    pub installed: HashMap<String, Installed>,
    pub scroll_top: bool,
    /// What was last asked for: the only answer that is taken.
    sent: Option<(ListQuery, KidsFilter)>,
}

impl KidsList {
    pub fn new() -> Self {
        Self {
            chip: KidsChip::All,
            search: TextInput::new(60, "Search games and courses"),
            sort: Sort::New,
            page: 0,
            items: Vec::new(),
            has_more: false,
            loaded: false,
            installed: HashMap::new(),
            scroll_top: false,
            sent: None,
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

    /// The request for the list as it now is, to be sent.
    pub fn request(&mut self) -> Request {
        let (query, filter) = (self.query(), self.chip.filter());
        self.sent = Some((query.clone(), filter));
        Request::ListKidsPacks { query, filter }
    }

    /// Another filter: the first page of it. The old rows are not of it, so they go.
    pub fn set_chip(&mut self, chip: KidsChip) -> bool {
        if self.chip == chip {
            return false;
        }
        self.chip = chip;
        self.page = 0;
        self.items.clear();
        self.loaded = false;
        self.sent = None;
        true
    }

    /// Take a page. One that answers anything but the last request is dropped; what has been
    /// typed in the search field since does not count.
    pub fn apply_page(&mut self, query: &ListQuery, filter: KidsFilter, page: ListPage) -> bool {
        if !self
            .sent
            .as_ref()
            .is_some_and(|(q, f)| q == query && *f == filter)
        {
            return false;
        }
        self.items = page.items;
        self.has_more = page.has_more;
        self.loaded = true;
        self.scroll_top = true;
        true
    }

    /// Ask each child's folder which of the listed packs they have. `root` is the profiles'.
    pub fn read_installed(&mut self, root: &Path) {
        self.installed = self
            .items
            .iter()
            .filter_map(|i| Some((i.id.clone(), kids::installed(root, &i.id)?)))
            .collect();
    }

    pub fn status(&self, item: &ItemSummary) -> KidsStatus {
        match self.installed.get(&item.id) {
            None => KidsStatus::Add,
            Some(i) if i.lowest_version < item.version => KidsStatus::Update,
            Some(_) => KidsStatus::Added,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use community_proto::api::ItemKind;

    pub(crate) fn item(id: &str, version: u32) -> ItemSummary {
        ItemSummary {
            kind: ItemKind::KidsPack,
            id: id.into(),
            title: "Fr\u{e8}re Jacques".into(),
            subtitle: "Course, 5 stones".into(),
            difficulty: 1,
            tags: vec!["course".into(), "age-4".into(), "pic-bell".into()],
            uploader: "moonlit_keys".into(),
            downloads: 0,
            uploaded_at: 0,
            version,
        }
    }

    #[test]
    fn a_row_reads_its_picture_age_and_line_from_the_item() {
        let i = item("a/b", 1);
        assert_eq!(picture_of(&i.tags), Picture::Bell);
        assert_eq!(picture_of(&["pic-dragon".into()]), Picture::Moon);
        assert_eq!(age_label(&i.tags).as_deref(), Some("4 and up"));
        assert_eq!(age_label(&["age-40".into()]), None);
        assert_eq!(by_line(&i), "Course, 5 stones, by moonlit_keys");
    }

    #[test]
    fn a_page_for_another_filter_or_search_is_dropped() {
        let mut l = KidsList::new();
        let Request::ListKidsPacks { query, filter } = l.request() else {
            unreachable!()
        };
        let old = (query, filter);
        assert!(l.set_chip(KidsChip::Games));
        assert!(!l.set_chip(KidsChip::Games));
        let page = ListPage {
            items: vec![item("a/b", 1)],
            page: 0,
            has_more: false,
        };
        assert!(!l.apply_page(&old.0, old.1, page.clone()));
        assert!(!l.loaded && l.items.is_empty());
        l.request();
        let (query, filter) = (l.query(), l.chip.filter());
        l.search.text = "row".into();
        l.request();
        assert!(!l.apply_page(&query, filter, page.clone()));
        let query = l.query();
        assert!(l.apply_page(&query, filter, page));
        assert_eq!(l.items.len(), 1);
    }

    #[test]
    fn typing_in_the_search_field_does_not_drop_the_answer_on_its_way() {
        let mut l = KidsList::new();
        let Request::ListKidsPacks { query, filter } = l.request() else {
            unreachable!()
        };
        l.search.text = "ro".into();
        let page = ListPage {
            items: vec![item("a/b", 1)],
            page: 0,
            has_more: false,
        };
        assert!(l.apply_page(&query, filter, page));
        assert!(l.loaded);
    }

    #[test]
    fn the_button_follows_what_the_children_have() {
        let mut l = KidsList::new();
        let i = item("a/b", 2);
        assert_eq!(l.status(&i), KidsStatus::Add);
        let have = |lowest_version| Installed {
            children: vec!["zoe".into()],
            lowest_version,
        };
        l.installed.insert(i.id.clone(), have(2));
        assert_eq!(l.status(&i), KidsStatus::Added);
        l.installed.insert(i.id.clone(), have(1));
        assert_eq!(l.status(&i), KidsStatus::Update);
    }
}
