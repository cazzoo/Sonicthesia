# Batch 4 mockups: open questions and proposed rulings

These are the boards for batch 4 (Create and Community). They are drawn from the current code in `neothesia/src/scene/create/`, `neothesia/src/scene/community/`, `neothesia/src/community/` and `community-proto/`. Each one shows only data and flows the code supports today, except where a ruling below says otherwise. The rulings are the main session's calls, open to the user's correction. The questions need the user's answer before the plan is written.

## Boards

| Board | Size, theme | Shows |
|---|---|---|
| `Create.dc.html` | 1920, dark | Create landing: record setup, Transcribe audio, Empty roll, My recordings |
| `CreateRail.dc.html` | 1440 rail, light | The same page at 1440, with the "Unsaved recording waiting" banner |
| `CreateEditor.dc.html` | 1920, dark | Piano roll editor: top bar, toolbar, roll with markers, selection and playhead |
| `CreateStates.dc.html` | 1920, dark | Count-in, take running, no input, no recordings, save form (title missing), name clash, discard prompt, toasts |
| `Transcribe.dc.html` | 1920, light | Transcribe page: audio ready, cost and balance, Buy minutes packs |
| `TranscribeStates.dc.html` | 1920, dark | Idle, recording, uploading, queued, running, no account yet, not enough minutes, failed |
| `Community.dc.html` | 1920, dark | Browse songs: tabs, search, sort, rows, paging, Downloading toast |
| `CommunityRail.dc.html` | 1440 rail, high contrast | Browse courses at 1440 |
| `CommunityPlayers.dc.html` | 1920, light | Players tab: Following, player search, activity from people you follow |
| `CommunityProfile.dc.html` | 1920, dark | Player profile: level, streak, followers, following, best songs with ranks |
| `CommunityForms.dc.html` | 1920, dark | Share a song, share a course (sending), nickname taken, recovery code, report, share refused |
| `CommunityStates.dc.html` | 1920, light | Offline, no server in this build, loading, no results, other error, no players, toasts |

The PNGs are in `mockups/`. They are rendered with headless Chrome at 1920×1080, or 1440×1080 for the rail boards. The boards are static HTML with no `sc-for` templates, so they render without `support.js`. Fixtures use public-domain titles and invented nicknames, and the pack prices are made up.

## Proposed rulings

### Create

1. **Create gets a landing page.** The record setup is the main card: Input (Keyboard, Microphone), Tempo, Metre, Metronome and Count-in, then Record. "Transcribe audio" and "Start with an empty roll" sit beside it, and "My recordings" is below. This is the spec's "projects list". A project stays what it is today: a `.mid` file in `recordings/` with its `.edit.ron` sidecar. No new storage.
2. **My recordings rows** show the title, the artist (or "No artist"), the length, the tempo and metre from the sidecar, and the file's modified time. They are read when the scene is built, not in `render()`.
   - "Edit" opens the editor (`ShowCreate{open}`).
   - The overflow menu holds "Share to Community" (the existing `ShareToCommunity`) and "Open in Library".
   - The page shows the 3 most recent (2 at 1440). "Open in Library →" opens the Library on the Recordings source.
3. **The draft banner** ("Unsaved recording waiting", with Resume and Discard) sits above the cards, with its current wording.
4. **A take in progress** (count-in, then recording) replaces the record card's content: a large bar:beat counter, the input level for the microphone, and Stop. The sidebar is disabled until Stop, because Escape does nothing during a take today (see Q3).
5. **The editor keeps the sidebar** (the rail under 1600).
   - Top bar: Back, "Create · draft saved N s ago", the title ("Untitled take" until saved), Undo, Redo, Play/Pause and Save.
   - Toolbar: Left hand / Right hand (applies to the selection, and shows the selection's hand), Delete, the Quantize select (1/4, 1/8, 1/16, 1/8 triplet), the Snap toggle, the Tempo stepper, the Metre segmented control, and the status line "Notes n · Start bar x · End: last note".
   - "New" leaves the toolbar, because the Create landing is where a new take starts (see Q4).
6. **Piano roll look.**
   - The right hand is amber and the left hand is blue (note palette). Velocity stays as opacity.
   - The start marker is `success` and the end marker is `danger`, each with a chip on the ruler. Outside the markers is dimmed.
   - The key column is drawn as keys, with a label on each C.
   - A shortcut legend sits under the roll. There are no on-screen zoom buttons today, and none are added.
7. **The roll is a dark stage in every theme**, like the play view (spec decision 9). The chrome around it follows the theme (see Q7).
8. **The save form and discard prompt become kit dialogs** (`Overlays`), and Escape closes them first, as today.
   - "A title is required" shows as the field error, and Save is disabled until a title is set.
   - The name clash shows as a warning inside the save dialog, with "Save as new" and "Replace" (danger).
9. **Transcribe is its own page under Create**, and Back returns to Create.
   - The header has the balance pill and Buy minutes.
   - Step 1 is the audio (Record or Import file, then "Choose other audio"). Step 2 is the cost, the balance and what is left after, then Transcribe.
   - The packs are rows reading `{minutes} min` with the server's `price_label`, as sent.
   - Every progress and failure string stays as in the code. The failures share one card with "Try again" and "Back to recording".
10. **The nickname form inside Transcribe** is the same kit dialog as the one in Community.

### Community

11. **Community gets three tabs: Songs, Courses and Players.** Players replaces today's "Players" button. It holds the Following list (`GET /v1/follows`, already called by the client) and player search. Batch 2 moved "following" here.
12. **Song and course rows** show:
    - the generated cover, the title, and the artist (or the description for a course);
    - the uploader, with an initials avatar;
    - up to two tags (already in `ItemSummary`, not shown today; hidden in the rail layout);
    - difficulty stars and the download count;
    - Download, Downloaded or Update, plus an overflow menu with Report.

    Sort stays Newest / Most downloaded. Paging stays Prev / Page n / Next, and the rights contact stays in the footer.
13. **The header pill shows your nickname** when you are signed in. Otherwise it reads "Sign in" and opens the nickname form.
14. **The player profile** shows:
    - the avatar (initials), nickname, Level and streak ("Streak: n days · best n days");
    - the followers and following counts (in `PlayerProfile`, not drawn today);
    - Follow or Following;
    - Best songs as rank, title and score, in two columns. "A song not on Community" stays for unknown songs.
15. **Leaderboards stay per song**, in Song details, with All and Following. Community gets no global board, because the server has none. The profile's ranks and the Following scope are how friends compare.
16. **Share, nickname, recovery code and report become kit dialogs** over the current page, instead of full-screen replacement screens.
    - The share form's difficulty is a 5-star picker.
    - Refusals ("Already shared by …" and the others) show inline in the dialog.
    - Cancel is disabled while "Sharing..." runs.
17. **Offline and errors.**
    - "Can't reach the server" is an empty state with Retry. Only that error gets Retry, as today.
    - Other errors show an inline banner above whatever list was already loaded.
    - "Community isn't available in this build" is an empty state with no action.
    - Loading uses skeleton rows with "Loading...". "Nothing here yet." and "No players found." are empty states.
18. **Toasts are unchanged**, for example "Downloading..." and "Report sent, thank you". They go through the kit.

## Questions for the user

1. **Managing recordings.** Should Create add Rename and Delete for recordings? They would act on local files only, and nothing like that exists today. *Proposed: not in batch 4 (no workflow changes); add later if wanted.*
2. **Activity from people you follow.** The Players board has a "From people you follow" card built from `GET /v1/feed`. The server and client already have it, but no screen shows it. *Proposed: include it, since it is the "friends" view. Drop it if batch 4 should stick strictly to existing screens.*
3. **Leaving during a take.** Should the sidebar be disabled while a take runs, or should leaving stop the take and keep it as a draft? *Proposed: disabled, which matches Escape doing nothing today.*
4. **The editor's "New" button.** Drop it (Back to Create, then Record or Empty roll), or keep it in the top bar? *Proposed: drop it.*
5. **Followers.** The profile shows a followers count, but no endpoint lists followers. *Proposed: show the count only, not clickable.*
6. **Your shared items.** The server has `DELETE /v1/songs/{id}`, but the app has no "My shared items" view and no unshare. *Proposed: out of scope for batch 4.*
7. **Piano roll in the Light theme.** Keep the roll a dark stage (proposed, as in the play view), or draw a light grid?
8. **The empty-challenges copy on Profile** (carried forward from batch 2) is still open. It is not part of batch 4, and is listed here only so it is not lost.

## What the code constrains

- **Both scenes are still on the old widgets.** Create and Community use the immediate-mode `courses::ui` helpers, `Header`, `TextField` and fixed 1920×1080 coordinates. Neither uses the kit yet, so batch 4 is a full kit rewrite of both scenes, including the save form, discard prompt, transcribe flow, share form and nickname form.
- **Create has no project store.** Recordings are `recordings/<slug>.mid` plus a `<slug>.edit.ron` sidecar. A draft is `.draft.ron`, autosaved every 10 s. There is no rename, delete or export, and no difficulty or tags on recordings.
- **Transcription is server-side and paid.** It is billed in minutes from bought packs (`Pack{id, minutes, price_label}`), needs a Community account, limits audio to 10 minutes, and opens the checkout in the browser.
- **Community is limited.**
  - Friends are a one-way follow. There are no requests and no followers list.
  - There are no avatars (initials only), no global leaderboard and no ratings or play counts.
  - Community is available only when the build has a server URL; there is no user toggle. Only "Can't reach the server" offers Retry, and there is no cache.
- **Escape behaviour today.**
  - Create: Escape closes the save form, then the discard prompt, then goes back. It does nothing during a take.
  - Community: Escape goes back from Browse, finishes from the recovery-code screen, and returns to Browse from every other screen.
