use community_proto::api::{Account, ApiError, ApiErrorCode, ItemSummary};

use super::*;
use crate::community::CommunityState;
use crate::scene::community::kids_add::tests::{item, pack};

pub(crate) const ID: &str = "frere-jacques-1";

/// A data folder with a finished draft.
pub(crate) fn drafts(title: &str) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    kids_packs::save_draft(dir.path(), &pack(title, 5)).unwrap();
    dir
}

pub(crate) fn signed_in(dir: &Path) -> KidsShareForm {
    KidsShareForm::open(dir, ID, true, Some("moonlit_keys".into()), true).0
}

fn shared(id: &str) -> Response {
    Response::Shared(ItemSummary {
        id: id.into(),
        ..item(1)
    })
}

fn account(recovery_code: Option<&str>) -> Response {
    Response::Account {
        account: Account {
            nickname: "moonlit_keys".into(),
            public_key: "k".into(),
        },
        created: recovery_code.is_some(),
        recovery_code: recovery_code.map(str::to_string),
    }
}

fn refused(code: ApiErrorCode) -> Response {
    Response::Failed {
        op: Op::Share,
        error: ClientError::Api(ApiError {
            code,
            message: "server text".into(),
            existing: None,
        }),
    }
}

#[test]
fn it_opens_on_what_this_computer_has() {
    let dir = drafts("Fr\u{e8}re Jacques");
    let open = |server, nick: Option<&str>, key| {
        KidsShareForm::open(dir.path(), ID, server, nick.map(str::to_string), key)
    };
    assert!(matches!(open(false, None, false).0.step, Step::Stopped(_)));
    let (form, request) = open(true, None, true);
    assert!(matches!(form.step, Step::Checking(None)));
    assert!(matches!(request, Some(Request::LoadAccount)));
    assert!(matches!(open(true, None, false).0.step, Step::Nickname(_)));
    let (form, request) = open(true, Some("ann"), true);
    assert!(matches!(form.step, Step::Form) && request.is_none());
    assert_eq!(
        (form.title.text.as_str(), form.age),
        ("Fr\u{e8}re Jacques", 4)
    );
    let missing = KidsShareForm::open(dir.path(), "no-such-draft", true, None, false).0;
    assert!(matches!(missing.step, Step::Stopped(_)));
}

#[test]
fn the_nickname_comes_first_then_the_recovery_code_then_the_form() {
    let dir = drafts("Fr\u{e8}re Jacques");
    let mut form = KidsShareForm::open(dir.path(), ID, true, None, false).0;
    assert!(form.wants(&account(None)));
    form.apply(account(Some("CODE")));
    assert!(matches!(&form.step, Step::Recovery(c) if c == "CODE"));
    assert!(!form.wants(&account(None)), "no longer waiting");
    form.perform(Act::RecoverySaved);
    assert!(matches!(form.step, Step::Form));
}

#[test]
fn sharing_needs_a_title_and_the_tick_and_saves_both_changes_to_the_draft() {
    let dir = drafts("Fr\u{e8}re Jacques");
    let mut form = signed_in(dir.path());
    assert!(form.perform(Act::Share).0.is_none(), "not ticked");
    form.rights = true;
    form.title.text = "   ".into();
    assert!(form.perform(Act::Share).0.is_none(), "no title");
    form.title.text = " Row your boat ".into();
    form.age = 5;
    let request = form.perform(Act::Share).0;
    assert!(matches!(request, Some(Request::Share { meta, .. }) if meta.rights_confirmed));
    let saved = kids_packs::load_draft(dir.path(), ID).unwrap();
    assert_eq!((saved.title.as_str(), saved.age), ("Row your boat", 5));
    assert!(form.sending && form.perform(Act::Share).0.is_none(), "once");
    assert_eq!(form.perform(Act::Close).1, None, "not closed while sending");
}

#[test]
fn only_its_own_answer_ends_the_sending() {
    let dir = drafts("Fr\u{e8}re Jacques");
    let mut form = signed_in(dir.path());
    assert!(
        !form.wants(&shared("moonlit_keys/frere-jacques-1")),
        "not sent yet"
    );
    form.rights = true;
    form.perform(Act::Share);
    assert!(!form.wants(&shared("moonlit_keys/another-draft")));
    form.apply(refused(ApiErrorCode::Struck));
    assert!(!form.sending);
    assert!(
        form.error
            .as_deref()
            .unwrap()
            .starts_with("This was removed")
    );
    form.perform(Act::Share);
    let answer = shared("moonlit_keys/frere-jacques-1");
    assert!(form.wants(&answer));
    form.apply(answer);
    assert!(matches!(form.step, Step::Shared));
    assert_eq!(form.perform(Act::See).1, Some(KidsShareEnd::SeeInCommunity));
    // The next time it is an update.
    assert!(signed_in(dir.path()).again());
    let other = KidsShareForm::open(dir.path(), ID, true, Some("lina".into()), true).0;
    assert!(!other.again(), "another account has not shared it");
}

#[test]
fn an_unfinished_draft_says_so() {
    let dir = drafts("Fr\u{e8}re Jacques");
    let mut draft = pack("Fr\u{e8}re Jacques", 5);
    draft.stones[0].notes.clear();
    kids_packs::save_draft(dir.path(), &draft).unwrap();
    let mut form = signed_in(dir.path());
    form.rights = true;
    assert!(form.perform(Act::Share).0.is_none());
    assert!(form.error.as_deref().unwrap().contains("not finished"));
    assert_eq!(form.perform(Act::Close).1, Some(KidsShareEnd::Closed));
}

/// What the pictures need to reach each state.
impl KidsShareForm {
    pub(crate) fn tick(&mut self) {
        self.rights = true;
    }

    pub(crate) fn fail(&mut self, message: &str) {
        self.error = Some(message.to_string());
    }

    pub(crate) fn done(&mut self, id: &str) {
        self.sending = true;
        self.apply(shared(id));
    }
}

/// Send a request and give its answers to the form until `done`.
fn settle(
    st: &mut CommunityState,
    form: &mut KidsShareForm,
    done: impl Fn(&KidsShareForm) -> bool,
) {
    let start = std::time::Instant::now();
    while !done(form) {
        assert!(
            start.elapsed().as_secs() < 15,
            "timed out: {:?}",
            form.error
        );
        st.pump();
        for response in st.poll_where(|r| form.wants(r)) {
            form.apply(response);
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
}

/// Share the draft as the editor's dialog does, clicking what a grown-up would: a nickname
/// first when this computer has none, then the age, the rights tick and Share.
pub(crate) fn share_through(st: &mut CommunityState, dir: &Path, id: &str, nick: &str, age: u8) {
    let known = st.account.as_ref().map(|a| a.nickname.clone());
    let (mut form, request) = KidsShareForm::open(dir, id, true, known, st.has_key);
    assert!(request.is_none());
    if let Step::Nickname(nickname) = &mut form.step {
        nickname.nick.type_in(nick, 0);
        let request = form.perform(Act::CreateAccount).0.unwrap();
        st.submit(request);
        settle(st, &mut form, |f| matches!(f.step, Step::Recovery(_)));
        form.perform(Act::RecoverySaved);
    }
    assert!(matches!(form.step, Step::Form));
    form.age = age;
    assert!(form.perform(Act::Share).0.is_none(), "not without the tick");
    form.rights = true;
    st.submit(form.perform(Act::Share).0.unwrap());
    settle(st, &mut form, |f| matches!(f.step, Step::Shared));
    assert_eq!(form.perform(Act::Close).1, Some(KidsShareEnd::Closed));
}
