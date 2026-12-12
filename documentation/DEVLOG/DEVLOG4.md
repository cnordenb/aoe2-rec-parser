# Development log, part 4

- [2026-12-09](#2026-12-09)

Part 4 of the development log. It follows [part 3](DEVLOG3.md) and goes on in [part 5](DEVLOG5.md). The decisions made in the log are listed in
[DECISIONS.md](../DECISIONS.md).

## 2026-12-09

### 00:05:19: why the release workflow failed

#### What changed

- **Why.** Both runs of `.github/workflows/release.yml`, for the tags `v26.12.0` and `v26.12.1`, failed. The workflow
  is to be removed, as releases are made by hand for now; the cause is recorded here.
- **Found.** In both runs the steps "Get the code", "Install the Rust toolchain", "Run the tests" and "Build the
  application" passed, and "Publish the release" failed with exit code 1.
- **Cause.** Each release was published by hand on GitHub, which made its tag; the tag started the workflow two
  seconds later (v26.12.0: published 20:37:04 UTC, run started 20:37:06; v26.12.1: 21:46:25 and 21:46:27). When the
  workflow reached `gh release create` 22 and 7 minutes later, a release for the tag already existed, and
  `gh release create` does not add to a release that exists. Both releases on GitHub hold the `aoe2-rec-parser.exe`
  uploaded by hand; the workflow changed neither.
- **How it was found.** From GitHub's public API: the runs, their jobs and steps with their times, the annotations
  ("Process completed with exit code 1.") and the times of the releases.
- **Tests.** 215, unchanged; no code was changed.
- **Documents.** None but this log.

#### Not done

- The log of the failed step was not read: GitHub serves it only when signed in, and `gh` is not installed here. That
  `gh release create` failed because the release existed is inferred from the times, not read from the log.
- `MAINTAINER.md` still describes releases made by the workflow, in its first chapter, "Publish a release", and its
  table of files names `release.yml`. Both are to change when the workflow is removed (Rules 7 and 8).

#### Questions

1. **The steps of a release by hand.** Proposal for the first chapter of `MAINTAINER.md`: raise the version in
   `Cargo.toml`, run `cargo test` and `cargo build --release`, commit and push, then on GitHub draft a new release
   with a new tag `v<version>`, attach `target/release/aoe2-rec-parser.exe`, and publish it.

### 09:59:04: releases made by hand

#### What changed

- **Why.** `.github/workflows/release.yml` was removed; releases are made by hand.
- **Answers.** Of the questions of 00:05:19, in
  [why the release workflow failed](#000519-why-the-release-workflow-failed): the steps of a release by hand
  are those proposed (1).
- **Documents.** `MAINTAINER.md`: its first chapter, "Publish a release", now gives the steps of a release by hand:
  raise the version, run the tests, build with `cargo build --release`, commit and push, draft a GitHub Release with a
  new tag `v<version>`, attach `aoe2-rec-parser.exe`, and publish; the row of `release.yml` left its table of files.
  `DECISIONS.md`: "Releases by hand" replaces "Releases".
- **Replaced.** Releases built and published by CI when a tag `v*` was pushed,
  [2026-12-06 00:03:51](DEVLOG1.md#000351-the-project-set-up-and-its-requirements-drafted).
- **Tests.** 215, unchanged; no code was changed.

#### Not done

- The new steps were not followed through to a release; they were written from the proposal and GitHub's release form.

### 10:18:17: README.md tells how to compile

#### What changed

- **Compilation.** `README.md` has a new chapter, "Compilation", after "Usage" and before "Contributing": what is
  needed (Windows, Git, stable Rust), then three steps: clone the repository, run `cargo test`, and build with
  `cargo build --release`, which writes `target/release/aoe2-rec-parser.exe`.
- **Tests.** 215, unchanged; no code was changed.
- **Documents.** `README.md`. `DECISIONS.md`: "README.md tells how to compile".

#### Not done

- The steps were not run from a fresh clone; they are the commands `MAINTAINER.md` already uses.

#### Questions

1. **The chapter's place.** It was asked for between "Usage" and "Maintaining", where "Contributing" already stands.
   It was put right after "Usage". Proposal: keep it there, as building comes before contributing.

### 10:22:58: requirements drafted for the kind of matches to fetch

#### What changed

- **Why.** A choice was asked for in the "Fetch by profile ID" window between fetching any matches and fetching
  ranked 1v1 matches only, for "Fetch" and not for "Current win streak", as a pair of radio buttons to the right of
  "Current win streak", on its row (the place marked in `temp/image.png`).
- **Draft.** Requirements were drafted for `REQUIREMENTS.md`, which is read-only here (Rule 2); they are to be added
  by hand, numbered from 303:
  - 303. The "Fetch by profile ID" window will have the radio buttons "Any" and "Ranked 1v1".
  - 304. The radio buttons of Requirement 303 will stand to the right of the "Current win streak" button, on its row.
  - 305. "Ranked 1v1" will be chosen when no choice has been saved.
  - 306. The application will keep the choice of Requirement 303 between runs.
  - 307. When "Any" is chosen, "Fetch" will fetch the recordings of the latest matches of every kind in the match
    list of the profile ID entered, as many as the number of matches to fetch.
  - 308. The choice of Requirement 303 will not change which matches "Current win streak" fetches.
  - 309. When "Any" is chosen and the match list of the profile ID is empty, the message of Requirement 104 will say
    that the profile ID has no matches.
  - Requirement 96 to start with: 'When "Ranked 1v1" is chosen, '.
- **Tests.** 215, unchanged; no code was changed.
- **Documents.** None but this log.

#### Not done

- Nothing was implemented: the requirements are not yet in `REQUIREMENTS.md`, and the questions below decide what
  "Any" fetches.

#### Questions

1. **What "Any" includes.** The match list from the aoe2companion API is now asked only for the leaderboard
   `rm_1v1`. "Any" could take every leaderboard (team Random Map, Empire Wars, Return of Rome and others) and unranked
   lobbies too. Whether ageofempires.com serves recordings of unranked lobbies is not known; such matches would end in
   the message of Requirement 99. Proposal: every match in the match list, ranked or not.
2. **What "Ranked 1v1" includes.** Requirement 96 says ranked 1v1 Random Map. Proposal: keep it so, and leave out
   ranked 1v1 Empire Wars.
3. **The default and keeping the choice.** Proposal: "Ranked 1v1" by default, as now, kept between runs like the
   number of matches to fetch (Requirements 305 and 306).
4. **Reports.** "Report player" judges the matches held. A report for "Elo deflation" includes only ranked matches
   (Requirement 170), so ranked team games fetched with "Any" would count; no requirement limits "Disconnect abuse"
   to 1v1. Proposal: both kinds of report count ranked 1v1 Random Map matches only, as a new requirement.

### 10:23:49: requirements drafted for tooltips on buttons

#### What changed

- **Why.** Every button is to have a tooltip: one simple sentence, starting with a verb in the imperative, that says
  what the button does.
- **Draft.** Requirements were drafted for `REQUIREMENTS.md`, to be added by hand (Rule 2), numbered after the draft of
  [10:22:58](#102258-requirements-drafted-for-the-kind-of-matches-to-fetch), from 310:
  - 310. Every button will show a tooltip while the pointer rests on it.
  - 311. A button's tooltip will be one sentence.
  - 312. A button's tooltip will start with a verb in the imperative.
  - 313. A button's tooltip will say what the button does.
  - 314. A disabled button will show its tooltip as well.
- **Tests.** 215, unchanged; no code was changed.
- **Documents.** None but this log.

#### Not done

- Nothing was implemented: the requirements are not yet in `REQUIREMENTS.md`.

#### Questions

1. **What counts as a button.** The code has push buttons, the menu items of "File" and "Help", the menus "File" and
   "Help" themselves, the column headings of the recording list (which sort it), radio buttons and checkboxes.
   Proposal: push buttons, menu items and column headings; not menus, radio buttons nor checkboxes. The close button
   in a window's title bar is drawn by egui, not by the project, and is left out.
2. **Requirement 313 is hard to judge yes or no (Rule 29).** Proposal: fix each text as a requirement of its own,
   such as '"Clear" will have the tooltip "Remove every recording from the list."', from a list confirmed first.
3. **Disabled buttons.** Proposal: they show their tooltip too (Requirement 314), so the user learns what they do.

### 10:30:27: the kind of matches to fetch answered, and a custom report drafted

#### What changed

- **Answers.** Of [10:22:58](#102258-requirements-drafted-for-the-kind-of-matches-to-fetch):
  "Any" fetches every publicly available match that the match list's sources can find (1); "Ranked 1v1" fetches
  ranked 1v1 Random Map matches (2); reports for "Elo deflation" and "Disconnect abuse" include ranked matches only,
  of any team size (4). Question 3, the default choice and whether it is kept between runs, is still open.
- **Draft changed.** Requirement 307 of that draft now reads: 307. When "Any" is chosen, "Fetch" will fetch the
  recordings of the latest publicly available matches of every kind in the match list of the profile ID entered, as
  many as the number of matches to fetch.
- **Draft.** New requirements for `REQUIREMENTS.md`, to be added by hand (Rule 2), numbered after the draft of
  [10:23:49](#102349-requirements-drafted-for-tooltips-on-buttons), from 315:
  - 315. A report for "Disconnect abuse" will include only ranked matches.
  - Requirement 167 to read: "Report player" will show a window with a choice of "Elo deflation", "Disconnect
    abuse" and "Custom".
  - 316. A report for "Custom" will include only the ticked recordings.
  - 317. After the line of Requirement 181 and a blank line, "report.txt" for "Custom" will go on with "The following
    concerned matches are attached in z.", with z the names of the zip files as Requirement 224 gives them.
  - 318. After a blank line, "report.txt" for "Custom" will have one line for each match included, as Requirement 200
    gives it.
  - 319. Requirements 258 and 259 will not apply to a report for "Custom".
  - 320. When no ticked recording has the selected player, "Make report" for "Custom" will show the message "no
    ticked matches with the selected player".
- **Readings.** "The matches the user selected" was read as the ticked recordings, those that "Remove selected"
  removes; "list the recs as usual" as the line of each match of "Disconnect abuse" (Requirement 200).
- **Tests.** 215, unchanged; no code was changed.
- **Documents.** `DECISIONS.md`: the kinds of matches to fetch, and reports of ranked matches only.

#### Not done

- Nothing was implemented: the requirements are not yet in `REQUIREMENTS.md`.

#### Questions

1. **"Selected" matches.** Read as the ticked recordings. Proposal: keep that reading (Requirement 316).
2. **The list of matches.** Read as the lines of Requirement 200 ("Match: i, Date: ..., Time: ... UTC, Replay: f"),
   not the bare dates of an "Elo deflation" report. Proposal: keep that reading (Requirement 318).
3. **Fewer than five matches.** Requirements 258 and 259 make no report from 1 to 4 matches. Proposal: a "Custom"
   report is made from any number of matches, 1 or more (Requirement 319).
4. **The subject.** Requirement 180 makes the subject the choice, so a "Custom" report's subject would be "Custom".
   Proposal: keep it, as the user edits "Subject" anyway (Requirement 209).
5. **No ticked match.** Requirement 174's "no violating matches found" fits badly. Proposal: the message of
   Requirement 320.

### 10:32:46: the custom report answered, and the drafts in draft_REQUIREMENTS.md

#### What changed

- **Answers.** Of [10:30:27](#103027-the-kind-of-matches-to-fetch-answered-and-a-custom-report-drafted): the
  ticked recordings are the matches of a "Custom" report (1); its matches are listed as in Requirement 200 (2); it is
  made from any number of matches, 1 or more (3); its subject is empty, in "report.txt" and in the text field
  "Subject" (4); with no ticked match of the selected player, it shows "no ticked matches with the selected player"
  (5).
- **Draft.** Requirement 180 is to change, and Requirements 321 and 322 were added, for the empty subject.
- **draft_REQUIREMENTS.md.** A new file, `documentation/draft_REQUIREMENTS.md`, holds every requirement drafted and
  not yet in `REQUIREMENTS.md`: the changes to Requirements 96, 167 and 180, and Requirements 303 to 322, with the
  open questions marked. A requirement moved to `REQUIREMENTS.md` is taken out of it.
- **Tests.** 215, unchanged; no code was changed.
- **Documents.** `draft_REQUIREMENTS.md`, new. `MAINTAINER.md`: the row of `documentation/` names it.
  `DECISIONS.md`: the custom report, and the file of drafts.

#### Not done

- Nothing was implemented: the requirements are not yet in `REQUIREMENTS.md`.
- Still open: question 3 of [10:22:58](#102258-requirements-drafted-for-the-kind-of-matches-to-fetch), and the three
  questions of [10:23:49](#102349-requirements-drafted-for-tooltips-on-buttons).

### 10:36:11: tooltips drafted for the choices of a report

#### What changed

- **Why.** The three choices of the report window are each to have a tooltip that says which matches it reports.
- **Draft.** Requirements 323 to 325 were added to `draft_REQUIREMENTS.md`: "Elo deflation", ranked matches shorter
  than 10 minutes that the reported player lost; "Disconnect abuse", every ranked match found with no recorded
  winner in which the reported player played; "Custom", the ticked matches in which the reported player played.
  Each starts with a verb in the imperative, as drafted Requirement 312 asks of buttons.
- **Readings.** "Discovered disconnect matches" was read as the matches held that have no recorded winner
  (Requirement 173), ranked only (drafted Requirement 315); "any selection of the user" as the ticked recordings.
- **Tests.** 215, unchanged; no code was changed.
- **Documents.** `draft_REQUIREMENTS.md`: Requirements 323 to 325.

#### Not done

- Nothing was implemented, as asked: the requirements are not yet in `REQUIREMENTS.md`.
- `TERMINOLOGY.md` still defines "Disconnect abuse" without "ranked", and has no term for the "Custom" report; both
  are to change when the requirements are built.

### 10:38:50: the fetch choice kept with the options, and what a button is

#### What changed

- **Answers.** Of [10:22:58](#102258-requirements-drafted-for-the-kind-of-matches-to-fetch), question 3: the choice
  of "Any" or "Ranked 1v1" is to be kept between runs without a file of its own. It can be: the options, among them
  the number of matches to fetch, are already kept by eframe in one file under `%APPDATA%\aoe2-rec-parser`, and the
  choice becomes one more field of `Options` in `src/gui/dialogs/options.rs`. The default "Ranked 1v1" was not
  answered and stays as proposed. Of [10:23:49](#102349-requirements-drafted-for-tooltips-on-buttons): a disabled
  button shows no tooltip (3); a button is what performs an action, such as "Fetch"; what only opens a menu, such
  as "File" or "Open", is not one (1).
- **Draft.** In `draft_REQUIREMENTS.md`, Requirement 306 keeps the choice in the file that keeps the number of matches
  to fetch; Requirement 310 is limited to enabled buttons; Requirement 314 now reads "A disabled button will show no
  tooltip."
- **Tests.** 215, unchanged; no code was changed.
- **Documents.** `TERMINOLOGY.md`: the terms "button" and "tooltip". `draft_REQUIREMENTS.md`. `DECISIONS.md`.
  `DEVLOG4.md`, a new part: this day moved to it whole, as `DEVLOG3.md` would have passed 1000 lines (Rule 22).

#### Not done

- Nothing was implemented: the requirements are not yet in `REQUIREMENTS.md`.

#### Questions

1. **What opens a window.** "Fetch by profile ID", "Options", "Report player", "Support" and "About" open a window
   rather than a menu. Proposal: they are buttons, as opening a window is an action, and get tooltips.
2. **The texts of the tooltips.** Question 2 of 10:23:49 is still open: fix each tooltip's text as a requirement of
   its own, from the list given then, without those of "Open" and "Local", "Previous downloads" and "Explore...".
3. **The default choice.** Proposal: "Ranked 1v1" when no choice has been saved, as fetching does now
   (Requirement 305).

### 10:41:54: the default fetch choice, and the text of each tooltip drafted

#### What changed

- **Answers.** Of [10:38:50](#103850-the-fetch-choice-kept-with-the-options-and-what-a-button-is): on first use the
  choice is "Ranked 1v1", and once changed the user's choice is kept (3), as Requirements 305 and 306 draft; each
  tooltip's text is a requirement of its own, one simple sentence starting with a verb in the imperative (2).
- **Draft.** In `draft_REQUIREMENTS.md`, Requirement 313 now gives each button the text of Requirements 326 to 344,
  which were added: one each for "Export recordings", "Export players", "Clear", "Exit", "Donate", "-", "+",
  "Fetch", "Current win streak", "Remove selected", "Remove", the column headings, "Make report", the two "Copy",
  "Close" in the progress window, "Cancel Fetch", "Dismiss errors", and "Cancel" in the message of Requirement 118.
- **Tests.** 215, unchanged; no code was changed.
- **Documents.** `draft_REQUIREMENTS.md`. `DECISIONS.md`.

#### Not done

- Nothing was implemented: the requirements are not yet in `REQUIREMENTS.md`.
- No text was drafted for what opens a window or a dialog, as question 1 of 10:38:50 is still open.

#### Questions

1. **What opens a window or a dialog.** Still open from 10:38:50: "Fetch by profile ID", "Options", "Report player",
   "Support" and "About" open a window; "Local", "Previous downloads" and both "Explore..." open the file dialog.
   Proposal: they are buttons, with the tooltips "Fetch a player's recorded games by their profile ID.", "Choose
   where recordings are saved and how new ones are added.", "Report the selected player to the game's support.",
   "Show where to send questions and feedback.", "Show the version, the licences and the thanks.", "Open
   recordings from the game's savegame folder.", "Open recordings fetched before." and "Open recordings from any
   folder.".
2. **"Contact Support".** It is a link, not a button, and opens the support form. Proposal: no tooltip.

### 10:43:32: two requirements for tooltips

#### What changed

- **Why.** No requirement is to be drafted for the tooltip of each button; two requirements cover them all.
- **Draft.** In `draft_REQUIREMENTS.md`, the drafted Requirements 310 to 314 and 326 to 344 were replaced by:
  - 310. A button will have a tooltip when the mouse cursor hovers over it.
  - 311. A tooltip will be a simple sentence starting with a verb in imperative.
- **Renumbered.** The drafted Requirements 315 to 325 are now 312 to 322, so that the drafts run without a gap: the
  reports of ranked matches and the "Custom" report 312 to 319, the tooltips of the choices of a report 320 to 322.
- **Replaced.** Each button's tooltip text as a requirement of its own,
  [10:41:54](#104154-the-default-fetch-choice-and-the-text-of-each-tooltip-drafted).
- **Tests.** 215, unchanged; no code was changed.
- **Documents.** `draft_REQUIREMENTS.md`. `DECISIONS.md`.

#### Not done

- Nothing was implemented: the requirements are not yet in `REQUIREMENTS.md`.

#### Questions

1. **The choices of a report.** Requirements 320 to 322 give "Elo deflation", "Disconnect abuse" and "Custom" their
   own tooltip texts, as asked at 10:36:11. They are radio buttons, not buttons. Proposal: keep them.
2. **Disabled buttons.** It was decided at 10:38:50 that a disabled button shows no tooltip, and Requirement 310 does
   not say so. Proposal: keep that decision without a requirement of its own.
3. **What opens a window or a dialog.** Still open from 10:38:50. With Requirement 310, a button needs no text of its
   own drafted. Proposal: "Fetch by profile ID", "Options", "Report player", "Support", "About", "Local", "Previous
   downloads" and "Explore..." are buttons, and have tooltips.

### 10:54:52: the kind of matches to fetch, the custom report and tooltips built

#### What changed

- **Why.** The drafted requirements in `draft_REQUIREMENTS.md` were to be built, with a release binary to try, though
  they are not yet in `REQUIREMENTS.md`. They were built as drafted, and the tests name them "Draft Req.".
- **Readings.** The questions still open were built as proposed: what opens a window or a dialog is a button and has a
  tooltip (question 3 of [10:43:32](#104332-two-requirements-for-tooltips)); the choices of a report keep their own
  tooltips (1); a disabled button shows none (2); "Contact Support", a link, has none.
- **The kind of matches to fetch.** `FetchKind` in `src/fetch/sources.rs`, `Ranked1v1` by default or `Any`. `list_url`
  asks for `leaderboard_ids=rm_1v1` only with `Ranked1v1`, and `matches` keeps only those; `Any` keeps every match
  listed. `fetch` takes `(FetchCount, FetchKind)`. `FetchError::Empty` carries the kind: "Profile ID n has no
  matches." with `Any`. "Current win streak" always reads `Ranked1v1`. The Options file keeps it as `fetch_kind`. The
  "Fetch by profile ID" window shows the radio buttons "Any" and "Ranked 1v1" right of "Current win streak".
- **The custom report.** `Violation::Custom` in `src/report/violations.rs` takes the ticked recordings in which the
  selected player played, from 1 up (`least_included`), with an empty subject; `report_text` in `text.rs` writes
  "The following concerned matches are attached in z." and the lines of each match as "Disconnect abuse" does. With
  none, "no ticked matches with the selected player" (`NoViolations` now carries the violation). `LEAST_INCLUDED`
  moved from `steps.rs` to `violations.rs`.
- **Ranked only.** "Disconnect abuse" takes only ranked matches.
- **Tooltips.** Every button has one, by `on_hover_text`, and each choice of a report has `Violation::tooltip`. "File",
  "Help" and "Open" have none.
- **Tests.** 231, up from 215: Tests 214 to 224 in `tests/report/custom_report.rs` and 225 to 229 in
  `tests/fetch/kinds_of_matches.rs`, two new test targets in `Cargo.toml`, `reported_custom` and `requested_kinds`,
  which run after `report_steps`. The rules' Tests 214 and 215 are now 230 and 231. Three calls of `fetch` in
  `tests/fetch/fetch_by_profile.rs` pass the kind.
- **Checked.** All 228 tests passed, 3 ignored for want of real recordings. Each new behaviour was broken on purpose,
  one at a time, and its test failed: the ranked check of "Disconnect abuse", the tick of "Custom", its sentence, its
  lines, its least of 1, its message, its empty subject, the default kind, the leaderboard of "Any" and its message;
  each breakage was undone. crapper scored every function of `src/report/` and the two changed fetch files under 10,
  7.0 the highest. dryer found one pair at 1.00, `Step::name` and `Violation::name`, two `match` blocks of names of
  different things, left as they are. `bash .github/scripts/check-rules.sh` passed. `cargo build --release` built
  `target/release/aoe2-rec-parser.exe`, which was started and ran.
- **Documents.** `TESTS.md`: Tests 214 to 231, and the lines of the tests of `fetch_by_profile.rs`. `MAINTAINER.md`:
  how recordings are fetched, how a report is made, the test files, and a rule for tooltips. `TERMINOLOGY.md`: "kind
  of matches to fetch" and "Custom", added; "Disconnect abuse" and "report subject", changed. `DECISIONS.md`.

#### Not done

- The requirements are still drafts: they are to be moved to `REQUIREMENTS.md` by hand, and the tests' "Draft Req."
  numbers changed if they get other numbers.
- mutator was not run: each of its mutants runs `cargo test`, too long here; the breakages above were made by hand.
- The window was not tried by hand: the radio buttons' place, the tooltips, a "Custom" report and a fetch with "Any"
  against the real servers. Whether ageofempires.com serves recordings of unranked lobbies is still not known.
- No test checks the tooltips of buttons (Draft Req. 310, 311) nor where the radio buttons stand (Draft Req. 304):
  egui's drawing is not tested in this project.
- The version in `Cargo.toml` was not raised; the binary is to be tried, not released.

### 12:46:37: a player listed with profile ID -1 is passed over

#### What changed

- **Why.** A fetch of the last 100 matches with "Any" stopped with "Could not read the match list: invalid value:
  integer `-1`, expected u32". The match list of aoe2companion.com can give a player the profile ID -1, which was
  read as a `u32`. Ranked 1v1 lists had never shown one.
- **Reading the list.** In `src/fetch/sources.rs`, `real_profile` reads a player's `profileId` as any integer and keeps
  only one that fits a `u32`; any other, such as -1, is read as no profile ID, as a missing one already was. Such a
  player is left out of the match's profile IDs.
- **Tests.** 232, up from 231: Test 230, a regression test in `tests/fetch/kinds_of_matches.rs`, fetches with "Any" a
  match whose list gives a player profile ID -1. The rule tests are renumbered from 230 and 231 to 231 and 232.
- **Checked.** Test 230 failed before the change with the same message as the fetch, and passed after it. All 229
  tests that run without the real recordings passed; 3 are ignored.
- **Documents.** `TESTS.md`: Test 230, and Tests 231 and 232. `DECISIONS.md`.

#### Not done

- What a profile ID of -1 stands for is not known; an AI player or an empty slot is likely, but was not checked.
- The fetch was not tried again against the real servers with the profile ID that failed; a new release binary was
  built for that.

### 12:59:26: a taunt shown as its text in brackets after its number

#### What changed

- **Why.** Requirement 74 was amended: a taunt is shown as its text in brackets after its number, e.g. "1 (Yes)" for
  taunt 1. Before, only its text was shown.
- **Chat.** `message` in `src/parse/chat.rs` writes a taunt as `{number} ({text})`. A taunt number with no known text
  still shows the chat line's own message, as before.
- **Tests.** 232, as before: Test 65 is renamed to `test_065_a_taunt_is_shown_as_its_text_in_brackets_after_its_number`
  and now expects `14 (Start the Game Already)` for taunt 14.
- **Checked.** Test 65 failed before the change, showing `Start the Game Already`, and passed after it. All 229 tests
  that run without the real recordings passed, and the 3 ignored tests of the real recordings in `temp/` passed.
  crapper gives `message` 5.0.
- **Documents.** `TESTS.md`: Test 65. `TERMINOLOGY.md`: the example of taunt. `DECISIONS.md`.

#### Not done

- The window was not tried by hand.
- mutator was not run; Test 65 failing on the old code stands in for it.

### 13:07:26: "Cancel Fetch" shown for the whole fetch

#### What changed

- **Why.** "Cancel Fetch" was shown only during the wait after an answer of HTTP status 429 (Requirement 271). It is
  now to be shown for the whole fetch; a click stops the fetch, and the recordings fetched before it go into the list
  of recordings.
- **Requirements.** `draft_REQUIREMENTS.md` was made again, as it had been taken away when its earlier drafts went
  into `REQUIREMENTS.md`. It drafts Requirements 323 and 324, which replace Requirement 271.
- **Stopping.** `cancellable` in `src/fetch/http.rs` wraps the function that downloads: once "Cancel Fetch" was
  clicked, it answers every request with `Failure::Cancelled` without sending it. `fetching` in
  `src/gui/dialogs/profile.rs` wraps `retrying` in it. `fetch_all` already stopped on `Failure::Cancelled`, kept
  the recordings fetched and named the matches not fetched in a warning.
- **The button.** `Loader::waiting` in `src/gui/loader.rs` became `Loader::fetching`, true for every stage but
  `Stage::Parsing`; `progress_row` in `src/gui/window.rs` shows "Cancel Fetch" while it is true.
- **Tests.** 234, up from 232: Tests 231 and 232 in the new `tests/fetch/cancelled_fetch.rs`, Cargo target
  "requests_cancelled", cancel a fetch of 3 matches after match 1 is downloaded. Test 231 checks that match 1 is kept,
  Test 232 that match 2 is never asked for. The rule tests are renumbered to 233 and 234.
- **Checked.** The new tests did not build before `cancellable` existed. With the check of the cancel taken out of
  `cancellable`, both failed; it was put back. All 231 tests that run without the real recordings passed; 3 are
  ignored.
- **Formatting undone.** `cargo fmt` was run by mistake and rewrote every `.rs` file at 100 columns. Every `.rs`
  file was written back from the last commit and the changes since it made again by hand; `git diff` then showed only
  those changes.
- **Documents.** `TESTS.md`: Tests 231 to 234, and "Draft Req." made "Req." in Tests 214 to 229, now that those
  drafts are in `REQUIREMENTS.md`. `MAINTAINER.md`: "Cancel Fetch" and `cancellable` in the fetch section, and the
  new test file. `draft_REQUIREMENTS.md`. `DECISIONS.md`.

#### Not done

- The window was not tried by hand, and no test checks that "Cancel Fetch" is shown: the GUI's drawing is not tested.
- A download already under way when "Cancel Fetch" is clicked is not broken off; it ends, and its recording is kept.
- Cancelled while the match list or the win streak is read, the fetch ends with "Could not read the match list: the
  fetch was cancelled." or "Could not read the current win streak: the fetch was cancelled.", and nothing is loaded.
- mutator was not run; the hand-made breakage above stands in for it.

#### Questions

1. **A cancel before any recording.** Cancelled while the match list is read, the message says the list could not be
   read. Should it say only that the fetch was cancelled? Proposal: say "The fetch was cancelled." with no other words.

### 13:10:39: each line of RULES.md a line of its own when shown

#### What changed

- **Why.** Shown as Markdown, the lines of a rule written over two or more lines ran together into one.
- **RULES.md.** Every line of text, all but the title, ends in two spaces, which Markdown shows as a line break. No
  word was changed: `git diff -w` shows nothing.
- **Checked.** `bash .github/scripts/check-rules.sh` passed.
- **Documents.** `RULES.md`.

#### Not done

- The look of `RULES.md` on GitHub was not checked.

### 13:36:42: every function under CRAP 10, the window drawn by the tests

#### What changed

- **Why.** Rule 25 was amended: a test may now be written to keep a function's CRAP score under 10, or its DRY score
  under 0.8. 25 functions scored 10 or more, all but two of them in `src/gui/`, the highest `Window::file_menu` at 56.
- **The cause.** The window was a module of the program, not of the library. Test 29 took `help.rs` in by a path
  under `tests/`, which `cargo llvm-cov` leaves out, so no line of the window counted as run by a test.
- **The window in the library.** `src/lib.rs` now holds the module `gui`, the files of `src/gui/`, and
  `src/gui/main.rs` alone is the program. In those files `aoe2_rec_parser::` became `crate::`, and `crate::`
  became `crate::gui::`. Test 29 uses `aoe2_rec_parser::gui::dialogs` instead of its own paths; at once crapper
  counted `help.rs` as run. `Window::draw` holds what `eframe::App::ui` did, so that a test can draw the window.
- **The window driver.** `tests/gui/driver.rs` draws `Window::draw` with egui and no screen, drops files on it,
  clicks a text shown, presses keys and reads back the texts shown and their places. Each frame lets a tenth of a
  second pass.
- **Split.** Where a test would open a native file dialog or reach the network, the function was split instead:
  - `Window::file_menu` draws the table `FILE_ITEMS`, one `Item` with its label, tooltip and action for each item.
  - `open::choices` draws the table `SOURCES`; `explore` takes its label and tooltip from it.
  - `Window::fetch` sets the notice from the folder's error and fetches only with a folder.
  - `Making::finish` and `Wanted::attempt` lost their `match`.
  - `http::send` hands the answer to the new `read`; `answer` chooses with `if let`.
  - `main` builds the event loop and hands it to the new `run`.
  The program works as before.
- **Tests.** 249, up from 234: Tests 233 to 247, in the new `tests/gui/window_drawn.rs`, Cargo target
  "reviewed_window", click through the window: "Clear", "Open", "Fetch by profile ID", "+", "-", a heading once and
  twice, "Remove", a checkbox with "Remove selected", a row, a file that cannot be loaded, "Dismiss errors", Ctrl+O,
  "Options" and the player picker. The rule tests are renumbered from 233 and 234 to 248 and 249.
- **Checked.** All 246 tests that run without the real recordings passed; 3 are ignored. clippy found nothing.
  crapper scores no function of 330 at 10 or more; the highest is `parse::body::operation`, 9.1. With "Clear" made
  to do nothing, Test 233 failed; with sorting made to do nothing, Tests 238 and 239 failed; with "Dismiss errors"
  made to keep the notice, Test 244 failed. Each breakage was undone. `bash .github/scripts/check-rules.sh` passed.
- **Documents.** `TESTS.md`: Tests 233 to 249, and the lines of Tests 17 to 29, as `tests/help/help_menu.rs` lost
  8 lines. `MAINTAINER.md`: the two parts of the package, the row of `src/gui/main.rs` and of `tests/`, the window
  driver, and a rule on CRAP scores. `TERMINOLOGY.md`: CRAP score, window driver. `DECISIONS.md`.

#### Not done

- mutator was not run; the three breakages above stand in for it.
- dryer still finds `Step::name` and `Violation::name` alike, at 1.00; they were left, as decided before.
- No window test clicks "Export recordings", "Export players", "Exit", "Local", "Previous downloads", "Explore...",
  "Custom", "Fetch", "Current win streak" or a player in the detail pane, as each opens a native file dialog, closes
  the window or reaches the network.
- A file `tests/gui/zz_debug.rs`, used to look at the drawn texts while writing the driver, was moved to
  `deletion/`.
