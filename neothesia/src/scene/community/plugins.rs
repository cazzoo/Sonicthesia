//! Light plug-ins on the Community page: what a row says, which come first, and the state of
//! the Add and Share dialogs. The drawing is in `plugins_view.rs`.

use crate::community::Request;
use crate::community::share::{ShareItem, light_plugin_meta};
use crate::ui::kit::code_editor::CodeEditorState;
use crate::ui::kit::display::ChipTone;
use crate::ui::kit::text_input::TextInput;
use community_proto::api::ItemSummary;
use devices::{DeviceInfo, DeviceKind, DeviceSettings};
use light_plugins::{Body, LightPlugin, to_code};

/// Said once a plug-in from the community is in the folder.
pub const ADDED_TOAST: &str = "Added. Choose it in Settings > Devices > Light plug-ins";

/// Names of the connected, enabled keyboards a plug-in could light (not the LUMI).
pub fn connected_keyboards(devices: &[(DeviceInfo, DeviceSettings, bool)]) -> Vec<String> {
    devices
        .iter()
        .filter(|(i, s, connected)| i.kind == DeviceKind::Midi && s.enabled && *connected)
        .map(|(i, _, _)| i.name.clone())
        .collect()
}

/// Whether a plug-in made for `keyboard` is for one of `names`: a part of the name, any case.
pub fn made_for(keyboard: &str, names: &[String]) -> bool {
    let keyboard = keyboard.trim().to_lowercase();
    !keyboard.is_empty() && names.iter().any(|n| n.to_lowercase().contains(&keyboard))
}

/// Plug-ins for a connected keyboard first; otherwise the server's order stays.
pub fn matching_first(items: &mut [ItemSummary], keyboards: &[String]) {
    items.sort_by_key(|i| !made_for(&i.subtitle, keyboards));
}

/// A row's second line.
pub fn row_line(item: &ItemSummary) -> String {
    if item.subtitle.trim().is_empty() {
        format!("For any keyboard, by {}", item.uploader)
    } else {
        format!(
            "For \u{201c}{}\u{201d} keyboards, by {}",
            item.subtitle, item.uploader
        )
    }
}

/// The Blocks or Code chip, from the tags the server took from the file.
pub fn kind_chip(tags: &[String]) -> Option<(&'static str, ChipTone)> {
    tags.iter().find_map(|t| match t.as_str() {
        "blocks" => Some(("Blocks", ChipTone::Accent)),
        "code" => Some(("Code", ChipTone::Info)),
        _ => None,
    })
}

/// What a fetched plug-in must be before it can be added: readable, the one asked for, and
/// running in the sandbox. The text is another player's.
pub fn check_text(text: &str, server_id: &str) -> Result<LightPlugin, String> {
    let plugin = LightPlugin::parse(text)?;
    if server_id.split_once('/').map(|(_, id)| id) != Some(plugin.id.as_str()) {
        return Err("The server sent a different plug-in than asked for".into());
    }
    light_plugins::check(&plugin).map_err(|e| format!("This plug-in doesn't work. {e}"))?;
    Ok(plugin)
}

/// The script shown by "See the code": the plug-in's own, or what its blocks turn into.
pub fn plugin_source(plugin: &LightPlugin) -> String {
    match &plugin.body {
        Body::Code { source, .. } => source.clone(),
        Body::Blocks(blocks) => to_code(blocks),
    }
}

#[derive(Debug)]
pub enum Fetched {
    Waiting,
    Ready {
        plugin: Box<LightPlugin>,
        text: String,
    },
    /// Why it can't be added, in plain words.
    Failed(String),
}

/// The "Add" dialog of one shared plug-in.
pub struct AddForm {
    pub item: ItemSummary,
    /// It is already there in an older version.
    pub update: bool,
    pub fetched: Fetched,
    pub show_code: bool,
    pub code: CodeEditorState,
    pub installing: bool,
    /// The last failed install; the dialog stays.
    pub error: Option<String>,
}

impl AddForm {
    pub fn new(item: ItemSummary, update: bool) -> Self {
        Self {
            item,
            update,
            fetched: Fetched::Waiting,
            show_code: false,
            code: CodeEditorState::new(""),
            installing: false,
            error: None,
        }
    }

    pub fn fetch_request(&self) -> Request {
        Request::LightPluginFile {
            id: self.item.id.clone(),
            version: self.item.version,
        }
    }

    /// The file arrived; an answer for another plug-in is dropped.
    pub fn receive(&mut self, id: &str, text: String) {
        if id != self.item.id || !matches!(self.fetched, Fetched::Waiting) {
            return;
        }
        self.fetched = match check_text(&text, id) {
            Ok(plugin) => {
                self.code.set_text(&plugin_source(&plugin));
                Fetched::Ready {
                    plugin: Box::new(plugin),
                    text,
                }
            }
            Err(e) => Fetched::Failed(e),
        };
    }

    pub fn can_add(&self) -> bool {
        matches!(self.fetched, Fetched::Ready { .. }) && !self.installing
    }

    /// The button that shows the script.
    pub fn see_label(&self) -> &'static str {
        match &self.fetched {
            Fetched::Ready { plugin, .. } if !plugin.is_code() => "See the blocks",
            Fetched::Ready { .. } => "See the code",
            _ if kind_chip(&self.item.tags).is_some_and(|c| c.0 == "Blocks") => "See the blocks",
            _ => "See the code",
        }
    }

    /// The request that writes the checked file; `None` while there is nothing to write.
    pub fn take_install(&mut self) -> Option<Request> {
        if !self.can_add() {
            return None;
        }
        let Fetched::Ready { text, .. } = &self.fetched else {
            return None;
        };
        self.installing = true;
        self.error = None;
        Some(Request::InstallLightPlugin {
            id: self.item.id.clone(),
            version: self.item.version,
            text: text.clone(),
        })
    }

    pub fn facts(&self) -> String {
        let n = self.item.downloads;
        format!(
            "By {}, version {}, {} {}",
            self.item.uploader,
            self.item.version,
            crate::scoring::run_summary::group_thousands(n),
            if n == 1 { "download" } else { "downloads" }
        )
    }
}

/// A plug-in that came from the community is kept as `<nick>@<id>`.
pub fn from_community(key: &str) -> bool {
    key.contains('@')
}

/// The Share dialog of one of the player's plug-ins.
pub struct PluginShareForm {
    pub key: String,
    plugin: LightPlugin,
    pub keyboard: TextInput,
    pub rights: bool,
    /// The build has a Community server.
    pub server: bool,
    /// Share was pressed; it goes out as soon as there is an account.
    pub publish_pending: bool,
    pub submitting: bool,
    pub error: Option<String>,
}

impl PluginShareForm {
    pub fn new(key: String, plugin: LightPlugin, server: bool) -> Self {
        Self {
            keyboard: TextInput::new(60, "Keyboard name").with_text(&plugin.keyboard),
            key,
            plugin,
            rights: false,
            server,
            publish_pending: false,
            submitting: false,
            error: None,
        }
    }

    pub fn name(&self) -> &str {
        &self.plugin.name
    }

    pub fn community_copy(&self) -> bool {
        from_community(&self.key)
    }

    pub fn can_share(&self) -> bool {
        self.server && !self.community_copy() && self.rights && !self.submitting
    }

    /// The plug-in with the keyboard words typed in the dialog.
    pub fn edited(&self) -> LightPlugin {
        LightPlugin {
            keyboard: light_plugins::visible_text(&self.keyboard.text)
                .trim()
                .to_string(),
            ..self.plugin.clone()
        }
    }

    /// The plug-in to save when the keyboard words changed.
    pub fn take_changes(&mut self) -> Option<LightPlugin> {
        let edited = self.edited();
        (edited != self.plugin).then(|| {
            self.plugin = edited.clone();
            edited
        })
    }

    /// The upload, once: only for a plug-in that runs, with the rights box ticked.
    pub fn take_request(&mut self) -> Option<Request> {
        self.publish_pending = false;
        if !self.can_share() {
            return None;
        }
        let plugin = self.edited();
        if let Err(e) = light_plugins::check(&plugin) {
            self.error = Some(format!("This plug-in doesn't work. {e}"));
            return None;
        }
        self.submitting = true;
        self.error = None;
        Some(Request::Share {
            item: ShareItem::LightPlugin(plugin.to_text().into_bytes()),
            meta: light_plugin_meta(true),
        })
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use community_proto::api::ItemKind;
    use light_plugins::Template;

    pub fn plugin(id: &str, name: &str, keyboard: &str, code: bool) -> LightPlugin {
        let blocks = Template::SeveralColours.blocks();
        LightPlugin {
            format: 1,
            id: id.into(),
            name: name.into(),
            keyboard: keyboard.into(),
            body: if code {
                Body::Code {
                    source: to_code(&blocks),
                    blocks: None,
                }
            } else {
                Body::Blocks(blocks)
            },
            rules: light_plugins::default_rules(),
        }
    }

    pub fn item(id: &str, title: &str, keyboard: &str, by: &str, tag: &str) -> ItemSummary {
        ItemSummary {
            kind: ItemKind::LightPlugin,
            id: format!("{by}/{id}"),
            title: title.into(),
            subtitle: keyboard.into(),
            difficulty: 1,
            tags: vec![tag.into()],
            uploader: by.into(),
            downloads: 48,
            uploaded_at: 0,
            version: 2,
        }
    }

    #[test]
    fn plug_ins_for_a_connected_keyboard_come_first_in_the_servers_order() {
        let mut items = vec![
            item("a", "A", "Glow", "ann", "blocks"),
            item("b", "B", "", "ann", "blocks"),
            item("c", "C", "colour keys", "ann", "code"),
            item("d", "D", "GLOW", "ann", "code"),
        ];
        matching_first(&mut items, &["My Colour Keys 61".into(), "glow 2".into()]);
        let ids: Vec<&str> = items.iter().map(|i| i.title.as_str()).collect();
        assert_eq!(ids, ["A", "C", "D", "B"]);
        matching_first(&mut items, &[]);
        assert_eq!(items[0].title, "A");
    }

    #[test]
    fn rows_say_the_keyboard_the_uploader_and_blocks_or_code() {
        let i = item("a", "A", "Light Keys", "lina", "blocks");
        assert_eq!(
            row_line(&i),
            "For \u{201c}Light Keys\u{201d} keyboards, by lina"
        );
        assert_eq!(
            row_line(&item("a", "A", " ", "lina", "code")),
            "For any keyboard, by lina"
        );
        assert_eq!(kind_chip(&i.tags).map(|c| c.0), Some("Blocks"));
        assert_eq!(kind_chip(&["code".into()]).map(|c| c.0), Some("Code"));
        assert_eq!(kind_chip(&["other".into()]), None);
    }

    #[test]
    fn only_a_readable_working_plug_in_that_was_asked_for_can_be_added() {
        let good = plugin("glow", "Glow", "", false).to_text();
        let mut form = AddForm::new(item("glow", "Glow", "", "lina", "blocks"), false);
        assert!(!form.can_add() && form.take_install().is_none());
        form.receive("someone/else", "junk".into());
        assert!(matches!(form.fetched, Fetched::Waiting), "not ours");
        form.receive("lina/glow", good.clone());
        assert!(form.can_add());
        form.receive("lina/glow", "junk".into());
        assert!(form.can_add(), "fetched once: a second answer is dropped");
        assert_eq!(form.see_label(), "See the blocks");
        assert!(form.code.text.contains("fn light(key, colour)"));
        assert!(matches!(
            form.take_install(),
            Some(Request::InstallLightPlugin { version: 2, text, .. }) if text == good
        ));
        assert!(!form.can_add(), "not twice");

        for (text, say) in [
            ("junk".to_string(), "Not a light plug-in"),
            (good.replace("\"glow\"", "\"other\""), "different plug-in"),
        ] {
            let mut form = AddForm::new(item("glow", "Glow", "", "lina", "code"), false);
            form.receive("lina/glow", text);
            let Fetched::Failed(m) = &form.fetched else {
                panic!("accepted")
            };
            assert!(m.contains(say), "{m}");
            assert!(!form.can_add());
        }
        let mut broken = plugin("glow", "Glow", "", true);
        broken.body = Body::Code {
            source: "fn light(key, colour) { loop {} }\nfn dark(key) {}".into(),
            blocks: None,
        };
        let mut form = AddForm::new(item("glow", "Glow", "", "lina", "code"), false);
        form.receive("lina/glow", broken.to_text());
        let Fetched::Failed(m) = &form.fetched else {
            panic!("an endless loop was accepted")
        };
        assert!(m.contains("This takes too long"), "{m}");
    }

    #[test]
    fn sharing_needs_the_rights_tick_a_server_and_an_own_plug_in() {
        let p = plugin("mine", "Mine", "Glow", false);
        let mut f = PluginShareForm::new("mine".into(), p.clone(), true);
        assert!(!f.can_share() && f.take_request().is_none());
        f.rights = true;
        f.keyboard.text = " Colour Keys ".into();
        let Some(Request::Share { item, meta }) = f.take_request() else {
            panic!("no upload")
        };
        assert!(meta.rights_confirmed);
        let ShareItem::LightPlugin(bytes) = item else {
            panic!("not a plug-in")
        };
        let sent = LightPlugin::parse(std::str::from_utf8(&bytes).unwrap()).unwrap();
        assert_eq!(sent.keyboard, "Colour Keys");
        assert!(f.take_request().is_none(), "not twice");
        assert_eq!(f.take_changes().unwrap().keyboard, "Colour Keys");
        assert!(f.take_changes().is_none(), "saved once");

        for (key, server) in [("lina@mine", true), ("mine", false)] {
            let mut f = PluginShareForm::new(key.into(), p.clone(), server);
            f.rights = true;
            assert!(!f.can_share() && f.take_request().is_none(), "{key}");
        }
    }
}
