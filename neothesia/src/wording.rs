//! The words that differ between a computer, where songs come from folders, and a browser,
//! where the player hands over files. Pages take them from [`words`].

use crate::ui::kit::icon::Icon;

pub struct Words {
    /// Where songs come from, as a picture.
    pub source_icon: Icon,
    pub setup_songs_note: &'static str,
    pub bank_delete_body: &'static str,
    pub about_help: &'static str,
    pub export_failed: &'static str,
    pub home_empty_body: &'static str,
    pub home_empty_button: &'static str,
    pub library_empty_body: &'static str,
    pub library_empty_button: &'static str,
    pub setup_songs_intro: &'static str,
    pub setup_songs_button: &'static str,
    pub songs_section: &'static str,
    pub songs_section_help: &'static str,
    pub setup_again_help: &'static str,
    pub chosen_here: &'static str,
    pub scanning: &'static str,
    pub no_bank: &'static str,
    /// What to do after the reason why the microphone cannot be used.
    pub mic_retry: &'static str,
}

const COMPUTER: Words = Words {
    source_icon: Icon::Folder,
    about_help: "Version, licences and where your settings are kept.",
    setup_songs_note: "Any .mid file in a folder you add joins your Library.",
    bank_delete_body: "The file is deleted from your sound banks folder. Your other banks and \
                       settings stay.",
    export_failed: "Couldn't save the copy. Try another folder.",
    home_empty_body: "Add a folder of MIDI songs and they will show up here.",
    home_empty_button: "Add a song folder",
    library_empty_body: "Point Sonicthesia at a folder of MIDI files. Songs in every subfolder \
                         show up here.",
    library_empty_button: "Add a folder",
    setup_songs_intro: "Choose a folder that holds your MIDI files. They show up in your \
                        Library. You can skip this and add songs later.",
    setup_songs_button: "Add folder",
    songs_section: "Song folders",
    songs_section_help: "The folders Sonicthesia looks in for MIDI songs.",
    setup_again_help: "Walk through your keyboard, song folders and sound check again. Nothing \
                       is changed until you choose.",
    chosen_here: "Keyboard, sound and song folders are chosen on each computer, so they stay \
                  as they are here.",
    scanning: "Scanning your folders",
    no_bank: "No sound bank loaded. Import one or add a folder.",
    mic_retry: "Check the connection, then turn the microphone off and on again.",
};

const BROWSER: Words = Words {
    source_icon: Icon::Music,
    about_help: "Version and licences.",
    setup_songs_note: "Any .mid file you add joins your Library.",
    bank_delete_body: "The file is deleted from this browser. Your other banks and settings stay.",
    export_failed: "Couldn't save the copy.",
    home_empty_body: "Add MIDI files and they will show up here.",
    home_empty_button: "Add songs",
    library_empty_body: "Add MIDI files and they will show up here. You can also drop them on \
                         this page.",
    library_empty_button: "Add songs",
    setup_songs_intro: "Choose your MIDI files. They show up in your Library. You can skip \
                        this and add songs later.",
    setup_songs_button: "Add songs",
    songs_section: "Songs",
    songs_section_help: "The MIDI songs you added to this browser.",
    setup_again_help: "Walk through your keyboard, songs and sound check again. Nothing is \
                       changed until you choose.",
    chosen_here: "Keyboard, sound and songs are chosen on each device, so they stay as they \
                  are here.",
    scanning: "Scanning your songs",
    no_bank: "No sound bank loaded. Import one.",
    mic_retry: "Then turn the microphone off and on again.",
};

/// `computer` on a computer, `browser` where the game runs in a page: for a sentence that
/// would mislead there.
pub fn here(computer: &'static str, browser: &'static str) -> &'static str {
    if platform::caps().folders {
        computer
    } else {
        browser
    }
}

pub fn words() -> &'static Words {
    if platform::caps().folders {
        &COMPUTER
    } else {
        &BROWSER
    }
}
