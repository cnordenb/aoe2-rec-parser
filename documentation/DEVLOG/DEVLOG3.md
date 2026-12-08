# Development log, part 3

- [2026-12-07](#2026-12-07)
- [2026-12-08](#2026-12-08)
- [2026-12-09](#2026-12-09)

Part 3 of the development log. It follows [part 2](DEVLOG2.md). The decisions made in the log are listed in
[DECISIONS.md](../DECISIONS.md).

## 2026-12-07

### 16:42:11: requirement drafted for the names of the zip files in the report text

#### What changed

- **Found.** The text of Requirement 195 names "replay_files.zip" even when a report makes several zip files, as
  `src/report/text.rs` always writes "replay_files.zip"; the files are then named "replay_files_1.zip" and so on
  (Requirement 218).
- **Draft.** The new `documentation/draft_REQUIREMENTS.md` holds Requirements 223 to 246: 223 unchanged; 224, new,
  that with more than one zip file the text of Requirement 195 names "replay_files_1.zip", "replay_files_2.zip", and
  so on; and Requirements 224 to 245 of `REQUIREMENTS.md` renumbered 225 to 246, with the references between them
  renumbered too. The new 227 refers to Requirements 165 to 224, in place of 165 to 223, so that the new 224 is among
  the requirements that came before the report window's size.
- **Reading.** "The report text" was read as the text of Requirement 195, the only place in the text of a report that
  names a zip file.
- **Release build.** `cargo build --release` built `target/release/aoe2-rec-parser.exe` for trying by hand.
- **Tests.** 179, unchanged; no code was changed.
- **Checked.** `bash .github/scripts/check-rules.sh` was run.
- **Documents.** `draft_REQUIREMENTS.md`. `DECISIONS.md`.

#### Not done

- Nothing of the draft is built.
- Once the draft is copied into `REQUIREMENTS.md`, `TESTS.md`, `DECISIONS.md`, the log's later sections and the code's
  tests that name Requirements 224 to 245 by number need those numbers raised by one.

#### Questions

1. **Renumbering.** The draft raises the numbers of Requirements 224 to 245 by one, so older references to them in
   the log and `DECISIONS.md` keep the old numbers. Proposal: renumber as drafted, and number the new requirement
   247 instead if old numbers are to be kept.
2. **The text of a single zip file.** With one zip file the text keeps "replay_files.zip", as Requirement 223 names
   it. Proposal: so.

### 16:52:17: the report text names each zip file

#### What changed

- **Why.** The draft of 16:42:11 was copied into `REQUIREMENTS.md` as Requirements 223 to 246, so Requirement 224 is
  in force: with more than one zip file, the text of Requirement 195 names each of them.
- **Answers.** Of the questions of 16:42:11, in
  [requirement drafted for the names of the zip files in the report text](#164211-requirement-drafted-for-the-names-of-the-zip-files-in-the-report-text):
  the requirements are renumbered as drafted (1). Question 2 is still open.
- **Zip names.** `zip_names` in `src/report/writing.rs` lists every zip file's name from the count of zip files,
  through `zip_name`, so that the names are decided in one place. `zip_count` reckons the count from the recordings'
  sizes before any zip file is written.
- **The text.** `following` in `src/report/text.rs` takes those names and lists them, as "replay_files_1.zip and
  replay_files_2.zip", or "a, b and c" with three or more, by `listed`; with one zip file the text is as before.
  `report_text` and `Chosen::draft` take the count of zip files: `make_in_steps` gives the count `write_zips`
  returned, and `make_report` the count of `zip_count`.
- **`make_report`.** It returns `Result<Report, String>` in place of `Result<Report, NoViolations>`, as reckoning the
  count reads the recordings' sizes, which can fail; its errors read as those of `make_in_steps`, whose `failed` it
  now shares.
- **Found and mended.** Tests 176 and 177 of `report_steps`, now 177 and 178, failed before this change: they
  compared a file's time of writing with `SystemTime::now()`, and Windows stamps files from a coarser clock, so a file
  written during the test could carry a time before its start. Each run of them now writes into a folder of its own,
  named after the time it starts, and they check that the file is there.
- **Tests.** 180, up from 179. New: Test 171, in `tests/report/report_player.rs`, that a disconnect abuse report of 2
  zip files names both. Tests 171 to 179 became 172 to 180. Tests 177 and 178 changed as above.
- **Checked.** Test 171 failed first, the text naming "replay_files.zip", and passed once the names were listed; with
  `following` made to name "replay_files.zip" again on purpose it failed, and the breakage was undone. Tests 177 and
  178 passed three runs in a row, and failed with `done` called before the zip files and `report.txt` were written on
  purpose; the breakage was undone. All 180 tests passed, the 3 on real recordings included, and clippy. crapper:
  every changed function at most 7. dryer: no duplicates. mutator on the four files of `src/report/`: 48 killed,
  none survived, none uncovered. `bash .github/scripts/check-rules.sh` passed.
- **Documents.** `TESTS.md`: Test 171, the numbers of Tests 172 to 180, the assertions of 177 and 178, and the
  requirements 224 to 245 renumbered 225 to 246. `MAINTAINER.md`: "How a report is made". `DECISIONS.md`: the
  requirements renumbered, and the decisions of this section.

#### Not done

- The application was not tried by hand. `cargo build --release` was run again, so the release build holds this
  change.
- No test makes a report of three or more zip files, so the text's "a, b and c" is checked by no test.
- `failed` in `src/report/steps.rs`, the message of a report that could not be made, is run by no test, as before.

#### Questions

1. **Question 2 of 16:42:11.** With one zip file the text keeps "replay_files.zip". Proposal: so.
2. **Three or more zip files.** They are listed as "replay_files_1.zip, replay_files_2.zip and replay_files_3.zip".
   Proposal: so.

### 19:07:00: requirements drafted for where fetched recordings are saved

#### What changed

- **Why.** The folder where fetched recordings are saved is to be chosen in the Options window, with the same three
  places as "Open": the savegame folder, "downloads" beside the program file, or a folder of the user's own.
- **Draft.** The new `documentation/draft_REQUIREMENTS.md` holds Requirements 247 to 257: the setting "Save fetched
  recordings in" (247), its choices "Local", "Downloads" and "Custom" (248), where each saves (249 to 251), the
  folder dialog of "Custom" and its folder shown (252 to 254), "Downloads" when nothing is saved (255), and a fetch
  with "Local" set and no savegame folder (256, 257). Requirement 249 says what Requirement 105 says now, so 105 is
  proposed rescinded.
- **Reading.** "Downloads" was taken as the setting when none is saved, so that the application does what it does now
  until the user chooses otherwise.
- **Tests.** 180, unchanged; no code was changed.
- **Checked.** `bash .github/scripts/check-rules.sh` was run.
- **Documents.** `draft_REQUIREMENTS.md`.

#### Not done

- Nothing of the draft is built.

#### Questions

1. **The names of the choices.** "Open" offers "Local", "Previous downloads" and "Explore...". The draft names the
   choices of saving "Local", "Downloads" and "Custom". Proposal: so, as "Previous downloads" and "Explore..." read
   as actions, not places.
2. **"Previous downloads" in "Open".** Requirement 122 opens the file dialog in "downloads". With another folder set,
   should it open the folder the setting chooses? Proposal: yes, so that it shows the recordings fetched.
3. **A custom folder that is gone.** When the folder of "Custom" no longer exists at a fetch, should it be made, or
   should the fetch show a message and fetch nothing? Proposal: made, as "downloads" is made now.
4. **The savegame folder of several accounts.** "Local" saves in the savegame folder that "Open" uses: of several,
   the one holding the newest file. Proposal: so.
5. **Recordings already fetched.** Changing the setting moves no recording already saved. Proposal: so.

### 19:07:23: requirements drafted for too few violating matches

#### What changed

- **Why.** A report is not to be made from fewer than 5 violating matches, as there is not enough data.
- **Draft.** `documentation/draft_REQUIREMENTS.md` now holds Requirements 258 and 259 as well: with 1 to 4 matches
  included, "Make report" shows "not enough data" (258) and makes no report (259).
- **Reading.** With no match included, Requirements 174 and 175 still hold: "no violating matches found".
- **Tests.** 180, unchanged; no code was changed.
- **Checked.** `bash .github/scripts/check-rules.sh` was run.
- **Documents.** `draft_REQUIREMENTS.md`.

#### Not done

- Nothing of the draft is built.

#### Questions

1. **No match at all.** Should "no violating matches found" stay for no match, and "not enough data" be shown only for
   1 to 4? Proposal: so, as it tells the user more.
2. **Where the message is shown.** "Make report" now opens the progress window first. Proposal: "not enough data" is
   shown there as the step "Finding violating matches" failing, as "no violating matches found" is now.
3. **Both violations.** Proposal: the least of 5 holds for "Elo deflation" and "Disconnect abuse" alike.

### 19:09:13: requirements drafted for the player card cleared

#### What changed

- **Why.** The player card is to be cleared whenever recordings are opened, all are cleared, or recordings are
  fetched, so that it never shows a player of recordings no longer meant.
- **Draft.** `documentation/draft_REQUIREMENTS.md` now holds Requirements 260 to 262: no selected player once
  recordings are opened by drop or "Open" (260), once "Clear" is chosen (261), and once a fetch by profile ID starts
  (262). With no selected player, the card shows "No player selected" (Requirement 156).
- **Reading.** Requirements 158 and 228 select the player of the profile ID once a fetch ends, well or badly. So that
  the new requirements break neither, the card is cleared when a fetch starts, and then filled by 158 or 228 when it
  ends.
- **Tests.** 180, unchanged; no code was changed.
- **Checked.** `bash .github/scripts/check-rules.sh` was run.
- **Documents.** `draft_REQUIREMENTS.md`. `DECISIONS.md`.

#### Not done

- Nothing of the draft is built.

#### Questions

1. **A fetch and Requirement 158.** After a fetch, should the card show the player of the profile ID fetched, as
   Requirements 158 and 228 say, or stay empty? Proposal: the player of the profile ID, as drafted; if it is to stay
   empty, 158 and 228 are to be rescinded.
2. **Opening with "add" set.** With the setting of Requirement 12 on "added", recordings opened are added to those
   held, and the selected player may still be in them. Proposal: cleared all the same, as asked.
3. **Removing recordings.** "Remove" and "Remove selected" are not named. Proposal: the card is left as it is.
4. **A "Current win streak" fetch.** Proposal: it counts as a fetch, and clears the card as well.

### 19:17:08: the wait after too many requests not known

#### What changed

- **Asked.** How long a server wants the application to wait after it answers HTTP status 429, before the matches
  not fetched can be fetched.
- **Found.** It is not known. Nothing in the project records it: `src/fetch/http.rs` reads only the status of an
  answer, not its headers, so a `Retry-After` header, if a server sends one, is never read. Only the made-up server
  of the tests has ever answered 429 (as noted at 15:07:25 on 2026-12-06). Two servers are asked: aoe2companion
  for the match list, and `api.ageofempires.com` for each recording.
- **Tests.** 180, unchanged; no code was changed.
- **Documents.** None but this log.

#### Not done

- Nothing was looked up or measured.

#### Questions

1. **The wait after a 429.** Proposal: the message of Requirement 149 names the wait a server gives in its
   `Retry-After` header, when it gives one, so that the next real 429 tells it; meanwhile the documentation of
   aoe2companion and of `api.ageofempires.com` can be searched for a limit on requests.

### 19:21:51: requirements drafted for waiting and retrying after too many requests

#### What changed

- **Answers.** Of the question of 19:17:08, in
  [the wait after too many requests not known](#191708-the-wait-after-too-many-requests-not-known): the wait is not to
  be shown only, but waited out: after a 429 the matches not yet fetched are fetched again once the wait given by the
  server's `Retry-After` header is over, or 30 seconds when it gives none, as a checkbox chooses, ticked by default.
- **Draft.** `documentation/draft_REQUIREMENTS.md` now holds Requirements 263 to 269: the checkbox (263), ticked when
  nothing is saved (264), the wait and the retry (265), its length (266, 267), the seconds left shown (268, so that
  Requirement 234 holds), and Requirements 148 to 151 kept for when the checkbox is unticked (269).
- **Reading.** The checkbox was put in the Options window, as the setting of Requirement 247 was, so that the
  settings kept between runs stand together.
- **Tests.** 180, unchanged; no code was changed.
- **Checked.** `bash .github/scripts/check-rules.sh` was run.
- **Documents.** `draft_REQUIREMENTS.md`. `DECISIONS.md`.

#### Not done

- Nothing of the draft is built.

#### Questions

1. **Where the checkbox stands.** Options window, or the "Fetch by profile ID" window? Proposal: the Options window.
2. **A 429 again after the wait.** Proposal: wait and retry again, with no limit on how often, as the user can untick
   the checkbox or close the application; or, if a limit is wanted, stop as Requirements 148 to 151 say after the
   third 429 in a row.
3. **Stopping the wait.** Can the user stop a fetch while it waits? No requirement lets a fetch be stopped now.
   Proposal: not for now.
4. **The match list and the win streak.** A 429 can also come for the match list, or the pages read for "Current win
   streak". Proposal: the same wait and retry for every request of a fetch, not only for recordings.
5. **"Retry-After" as a date.** The header may give seconds or a date. Proposal: both are read; a date already past
   is a wait of 0 seconds.
6. **The label.** The checkbox reads as asked, with "recs" and a full stop. Proposal: kept so; or "recordings", the
   project's word.

### 19:27:02: the questions on waiting and retrying answered

#### What changed

- **Answers.** Of the questions of 19:21:51, in
  [requirements drafted for waiting and retrying after too many requests](#192151-requirements-drafted-for-waiting-and-retrying-after-too-many-requests):
  - the checkbox stands in the Options window (1);
  - when the first request after a wait is answered with 429 again, fetching stops; otherwise each 429 is waited out
    and retried until every recording is fetched (2);
  - the wait shows "Retrying in n seconds..." and a button "Cancel Fetch" (3);
  - every request of a fetch is waited out and retried, the match list and the win streak included (4);
  - a "Retry-After" date is read as well, and the message of a fetch stopped shows the date and time it gave (5).
  Question 6 was asked back: which label it meant.
- **Draft.** Requirements 263 to 269 of `documentation/draft_REQUIREMENTS.md` were written again as 263 to 276: the
  request answered with 429 made again (265), for every request of a fetch (266), the wait of a number of seconds or
  until a date (267, 268), or 30 seconds (269), "Retrying in n seconds..." (270), "Cancel Fetch" (271 to 273), the
  stop after a 429 that answers the first request after a wait (274, 275) and the date of "Retry-After" in its
  message (276).
- **Reading.** "Cancel Fetch" keeps the recordings fetched before it, as a 429 does (Requirement 150).
- **Tests.** 180, unchanged; no code was changed.
- **Checked.** `bash .github/scripts/check-rules.sh` was run.
- **Documents.** `draft_REQUIREMENTS.md`. `DECISIONS.md`.

#### Not done

- Nothing of the draft is built.

#### Questions

1. **Question 6 of 19:21:51, the label.** It is the text beside the checkbox, "Automatically wait and retry fetch for
   remaining recs after HTTP 429.": the project's documents and the application say "recordings", not "recs", and
   no other label in the application ends in a full stop. Proposal: "Automatically wait and retry fetch for remaining
   recordings after HTTP 429", or kept as asked.
2. **A "Retry-After" of seconds in the message.** Requirement 276 shows the date only when the header gave a date.
   Proposal: when it gave seconds, the message shows the date and time the wait would have ended, in the same form.

### 19:28:40: the label of the checkbox and the time of a "Retry-After" of seconds

#### What changed

- **Answers.** Of the questions of 19:27:02, in
  [the questions on waiting and retrying answered](#192702-the-questions-on-waiting-and-retrying-answered): the
  proposals were accepted. The checkbox reads "Automatically wait and retry fetch for remaining recordings after HTTP
  429" (1); a "Retry-After" of seconds is shown in the message as the date and time the wait would have ended (2).
- **Reading.** The answer "suggestion accepted" was read as accepting both proposals of the section.
- **Draft.** In `documentation/draft_REQUIREMENTS.md`, Requirement 263 has the new label, and Requirement 277 is new:
  the date and time of a "Retry-After" of seconds in the message of Requirement 149.
- **Tests.** 180, unchanged; no code was changed.
- **Checked.** `bash .github/scripts/check-rules.sh` was run.
- **Documents.** `draft_REQUIREMENTS.md`. `DECISIONS.md`.

#### Not done

- Nothing of the draft is built.

### 19:50:57: the save folder, too few matches, the player card cleared, and the retry wait

#### What changed

- **Why.** Requirements 247 to 277 were added to `REQUIREMENTS.md` as drafted. Requirement 105 was kept; it was
  read as the "Downloads" choice of Requirement 249, and Requirement 122 as still opening `downloads`. The questions
  of 19:07:00, 19:07:23 and 19:09:13 were not answered; their proposals were carried out.
- **The player card cleared** (260 to 262). `Collection::accept_up_to` in `src/load.rs` leaves no player selected,
  so every open does, also one that loads nothing; `clear` does, and the new `start_fetch`, called by
  `Window::fetch`. `take` then selects the batch's player, so a fetch still selects its profile ID's (158, 228).
- **Too few matches** (258, 259). `make_in_steps` in `src/report/steps.rs` stops with "not enough data" when fewer
  than `LEAST_INCLUDED`, 5, matches are included, before any file is written; no match at all is still "no violating
  matches found". `make_report`, used by the tests of the text, has no such least.
- **The save folder** (247 to 257). `SaveIn` in `src/load.rs`, `Local`, `Downloads` (the default) or `Custom` with
  its folder, so that "Custom" cannot be without one. `SaveIn::folder` gives the folder, or "savegame folder cannot
  be found". The Options window shows the three choices; "Custom" shows the Windows folder dialog, keeps the earlier
  choice when it is closed without a folder, and shows the folder chosen. `Window::fetch` shows the message and does
  not fetch when there is no folder. `home()` in `src/gui/loader.rs` is now the one place that reads `USERPROFILE`.
- **The retry wait** (263 to 277). `Failure::TooMany` holds a `RetryAt`, the time to retry at and the seconds to
  wait, which `status_failure` in `src/fetch/http.rs` reads from a `Retry-After` header of seconds or of an HTTP date.
  So that the header can be read, ureq no longer turns a status into an error, and `checked` maps the status.
  `retrying` wraps the function that downloads: with `AutoRetry` ticked, the default, a 429 is waited out, 30
  seconds without the header, and the request made once again; a 429 for that request goes on as before, so fetching
  stops (274, 275). As every request of a fetch goes through it, the match list and the win streak are retried too.
  `Stage::Retrying` shows "Retrying in n seconds..."; the window shows "Cancel Fetch" beside it, which ends the wait
  as `Failure::Cancelled`, stopping `fetch_all` as a 429 does, the recordings fetched kept. The message of a 429
  names the time of its `RetryAt`. The Options window has the checkbox; a `Job` is now handed the cancel flag.
- **Tests.** 202, up from 180. New: Tests 99 to 106 in `tests/recordings.rs`, the player card cleared and the save
  folder; Tests 135 to 146 in `tests/fetch/fetch_by_profile.rs`, the retry wait; Tests 199 and 200 in
  `tests/report/report_steps.rs`, too few matches. Test 124, now 132, calls `status_failure` with its new arguments.
  The step tests' fixture now makes 5 disconnects. The rest were renumbered by a script that lists the tests in the
  order they run and reckons each test's lines from the code.
- **Checked.** Each new test failed first against a stub, but three: Tests 142 to 144, the cancelled wait, the second
  429 and the unticked checkbox, passed against a stub that never retried, and so were each shown to fail with the
  retry broken on purpose; the breakage was undone. All 202 tests passed, the 3 on real recordings included, and
  clippy. crapper: every changed library function under 10; `send`, `Window::messages`, `save_in` and `waited` were
  split to bring them there, though no test runs them. dryer: no duplicates. mutator on the five changed files of the
  library: 31 killed, none survived, none uncovered. `cargo fmt` with the guide's settings. `bash
  .github/scripts/check-rules.sh` passed. `cargo build --release` was run.
- **Documents.** `TESTS.md`: Tests 99 to 106, 135 to 146, 199 and 200, and the numbers and lines of the rest.
  `MAINTAINER.md`: "How recordings are fetched", "How a report is made" and "Tests". `TERMINOLOGY.md`: "save folder"
  and "retry wait" added, "downloads" changed. `DECISIONS.md`.

#### Not done

- The application was not tried by hand: the Options window, the folder dialog, the countdown and "Cancel Fetch"
  were not seen, and no real server was made to answer 429.
- After a retry wait, "Retrying in 1 seconds..." and "Cancel Fetch" stay shown until the request made again is
  answered; "Cancel Fetch" then does nothing.
- A fetch cancelled while reading the match list or the win streak is shown as an error of that read, "the fetch
  was cancelled".
- Requirements 247, 248, 252 to 254, 263 and 271 are met in the window's code only.

#### Questions

1. **Requirement 105.** It still says every recording fetched is saved in "downloads", against 250 and 251.
   Proposal: rescind 105, as 249 says the same for "Downloads".
2. **Requirement 122.** "Previous downloads" opens `downloads` as before, whatever the save folder. Proposal: question 2
   of 19:07:00, that it opens the save folder; it needs 122 changed.
3. **The questions of 19:07:00, 19:07:23 and 19:09:13** are still open; their proposals were built.

### 20:03:07: a retry wait of 60 seconds asked for

#### What changed

- **Found.** A retry wait of 30 seconds was found too short when tried; 60 seconds is to be tried in its place.
- **Not changed.** Requirement 269 says 30 seconds, so the code was left as it is until the requirement is changed.
- **Tests.** 202, unchanged; no code was changed.

#### Not done

- The wait without a `Retry-After` header is still 30 seconds.

#### Questions

1. **Requirement 269.** Proposal: "When the answer has no "Retry-After" header, the wait of Requirement 265 will last
   60 seconds."; then `WAIT_WITHOUT_HEADER` in `src/fetch/http.rs` and Test 140 change to 60.

### 20:05:01: a retry wait of 60 seconds

#### What changed

- **Answers.** Of the question of 20:03:07, in
  [a retry wait of 60 seconds asked for](#200307-a-retry-wait-of-60-seconds-asked-for): Requirement 269 was changed in
  `REQUIREMENTS.md` to 60 seconds.
- **The wait.** `WAIT_WITHOUT_HEADER` in `src/fetch/http.rs` is 60 seconds, in place of 30.
- **Tests.** 202, unchanged. Test 140 expects a wait of 60 seconds, and its name says so.
- **Checked.** Test 140 failed first, the wait being 30, and passed once it was 60. All 202 tests passed, the 3 on
  real recordings included, and clippy. crapper, dryer and mutator were not run, for a change of one constant that
  Test 140 pins. `bash .github/scripts/check-rules.sh` passed. `cargo build --release` was run.
- **Documents.** `TESTS.md`, `MAINTAINER.md`, `TERMINOLOGY.md` ("retry wait") and `DECISIONS.md`: 60 seconds. The
  log was split: the day 2026-12-07 moved whole from `DEVLOG2.md` to the new `DEVLOG3.md`, as it would have taken
  part 2 past 1000 lines, and the links to its sections in `DECISIONS.md` were mended.

#### Not done

- The application was not tried by hand.

### 20:22:10: requirements drafted for the Help menu

#### What changed

- **Why.** A third menu, "Help", is to offer "Support", "Donate" and "About".
- **Draft.** The new `documentation/draft_REQUIREMENTS.md` holds Requirements 278 to 287: the menu and its items
  (278, 279), the text of "Support" (280), the Ko-fi page of "Donate" (281), the three lines of "About" in order
  (282 to 285), the link of "Game Content Usage Rules" (286), and the version shown being the program's (287).
- **Reading.** The text asked for "About" is split into its three lines, one requirement each (Rule 27). Requirement
  287 was added so that the version is kept in one place, `Cargo.toml`, and cannot differ from the program's.
- **Tests.** 202, unchanged; no code was changed.
- **Checked.** `bash .github/scripts/check-rules.sh` was run.
- **Documents.** `draft_REQUIREMENTS.md`.

#### Not done

- Nothing of the draft is built.

#### Questions

1. **The version.** `Cargo.toml` says 0.1.0. Proposal: it becomes 26.12.0, and "About" shows the version of
   `Cargo.toml`, as Requirement 287 drafts; or 287 is dropped and "26.12.0" is written into "About" as it stands.
2. **nordenbrink.fi/contact in "Support".** Proposal: a link that opens https://nordenbrink.fi/contact in the default
   web browser, as "Game Content Usage Rules" does in "About"; it needs a requirement of its own.
3. **"hjoerleif" on Discord.** Proposal: plain text, as Discord has no address that opens a user's messages.
4. **The windows.** Proposal: "Support" and "About" are small windows over the application's window, titled as their
   items, each closed by its own close button, as the "Options" window is.
5. **"using assets".** The application holds no picture, sound or other file of the game; it reads only the user's
   recordings, and shows the game's names of maps and civilizations. Proposal: the text is kept as asked.

### 20:24:12: the questions on the Help menu answered

#### What changed

- **Answers.** Of the questions of 20:22:10, in
  [requirements drafted for the Help menu](#202210-requirements-drafted-for-the-help-menu):
  - the version becomes 26.12.0, and `Cargo.toml` is the one place it is written; "About" shows whatever it says (1);
  - "nordenbrink.fi/contact" is a link (2);
  - "hjoerleif" on Discord stays plain text (3);
  - "Support" and "About" are windows titled as their items, each with a button that closes it (4);
  - the wording of "About" is kept as asked (5).
- **Draft.** `documentation/draft_REQUIREMENTS.md` was written again as Requirements 278 to 292: the link of
  "Support" (281), the titles and close buttons of both windows (282, 283, 291, 292), and the rest renumbered.
- **Tests.** 202, unchanged; no code was changed.
- **Checked.** `bash .github/scripts/check-rules.sh` was run.
- **Documents.** `draft_REQUIREMENTS.md`. `DECISIONS.md`.

#### Not done

- Nothing of the draft is built, and `Cargo.toml` still says 0.1.0; it is to change when the draft is built.

### 20:26:01: requirements drafted for the program's icon

#### What changed

- **Found.** `src/gui/aoe2-rec-parser.ico` was added, to be the program's icon. It holds one image of 32 by 32
  pixels, stored as PNG. No requirement names an icon yet.
- **Found.** With it, `src/gui/` holds 8 files, one more than Rule 14 allows; `check-rules.sh` fails on it.
- **Draft.** `documentation/draft_REQUIREMENTS.md` now holds Requirements 293 to 296 as well: the icon of the program
  file (293), of the window's title bar (294) and of the taskbar (295), and of the report window (296).
- **Tests.** 202, unchanged; no code was changed.
- **Checked.** `bash .github/scripts/check-rules.sh` was run, and failed for Rule 14 only.
- **Documents.** `draft_REQUIREMENTS.md`.

#### Not done

- The icon is not built in; the file was not moved.

#### Questions

1. **Where the icon is kept.** Proposal: a new folder `assets/`, holding `assets/aoe2-rec-parser.ico`, as no folder of
   code may take another file and the icon is not code.
2. **The sizes.** Windows shows a program's icon at 16, 24, 32, 48 and 256 pixels; an icon of 32 alone is scaled, and
   looks blurred at 48 and 256. Proposal: the icon is given those sizes too, or is kept as it is if that is enough.
3. **How the icon gets into the program file.** It takes a build script, `build.rs`, and a crate that writes Windows
   resources, such as `winresource`. Proposal: `winresource`, a build dependency only.
4. **The report window.** It is a window of its own, and has an icon of its own. Proposal: the same icon, as drafted
   in Requirement 296.

### 20:27:40: the icon moved to assets

#### What changed

- **Answers.** Of the questions of 20:26:01, in
  [requirements drafted for the program's icon](#202601-requirements-drafted-for-the-programs-icon): the icon is kept
  in a new folder `assets/` (1); it keeps its one size of 32 pixels (2); `winresource` puts it into the program file,
  through `build.rs` (3); the report window shows it too (4).
- **Moved.** `src/gui/aoe2-rec-parser.ico` to `assets/aoe2-rec-parser.ico`, so that `src/gui/` holds 7 files again
  (Rule 14).
- **Tests.** 202, unchanged; no code was changed.
- **Checked.** `bash .github/scripts/check-rules.sh` passed.
- **Documents.** `MAINTAINER.md`: `assets/` in the table of files. `DECISIONS.md`.

#### Not done

- The icon is not built in: Requirements 278 to 296 are not yet in `REQUIREMENTS.md`.

### 20:28:39: requirement drafted for the icon of external links

#### What changed

- **Why.** Whatever opens a page outside the application, such as "Donate", is to show `assets/external.ico`, so that
  the user knows it leads to an external page. The icon was added, one image of 32 by 32 pixels, stored as PNG.
- **Draft.** `documentation/draft_REQUIREMENTS.md` now holds Requirement 297: every menu item, button or link that
  opens a page in the default web browser shows "external.ico" right after its text.
- **Reading.** Taken together with the draft, that is "Donate" (284), "nordenbrink.fi/contact" (281) and "Game Content
  Usage Rules" (289). No link of the application opens a page now: the support form of Requirement 188 is opened by
  "Make report" itself, not by a link.
- **Tests.** 202, unchanged; no code was changed.
- **Checked.** `bash .github/scripts/check-rules.sh` was run.
- **Documents.** `draft_REQUIREMENTS.md`.

#### Not done

- Nothing of the draft is built.

#### Questions

1. **Where the icon stands.** Proposal: right after the text, as drafted, at the height of the text.
2. **"Make report".** It opens the support form in the browser as well as making the report. Proposal: it shows no
   external icon, as its first work is the report; or it shows one, if every opening of a page is to be marked.

### 20:39:33: the Help menu, the icons, and a smaller report window

#### What changed

- **Why.** Requirements 278 to 297 were added to `REQUIREMENTS.md` as drafted. The report window was asked to open
  smaller, as in a picture given of it, some 800 by 650 points.
- **Answers taken.** The two questions of 20:28:39 were not answered; their proposals were carried out: the external
  icon stands right after the text, at the height of the text, and "Make report" shows none.
- **The version.** `Cargo.toml` says 26.12.0, the one place the version is written; "About" shows
  `CARGO_PKG_VERSION`, which Cargo takes from it.
- **The texts.** `SUPPORT`, `USAGE_RULES`, `DONATE` and `about()` in `src/lib.rs`. A line with a link is a `Linked`:
  the text before the link, the link's text and address, and the text after it, so that the words and the address
  are written once and both the window and the tests read them.
- **The Help menu.** The new `src/gui/dialogs/help.rs`: the menu, after "Options", with "Support", "Donate", which
  opens Ko-fi, and "About"; and the windows "Support" and "About", each titled as its item and closed by its close
  button, their links opened by egui in the default browser.
- **The icons.** The new `src/gui/dialogs/icons.rs` reads the PNG image held in each `.ico` of `assets/`: the
  program's icon for the window and the report window, and the external icon, shown after "Donate" and after each
  link. The new `build/resources.rs`, Cargo's build script, puts the program's icon into the program file with
  `winresource`, a build dependency; it is not in the main folder, which holds 8 files already (Rule 14).
- **The report window.** `OPENED` in `src/gui/dialogs/report.rs` is 800 by 650 points, in place of 1320 by 1040.
- **Tests.** 210, up from 202. New: Tests 17 to 24, in the new `tests/help/help_menu.rs`, the test target `help`:
  the texts and links of "Support", "Donate" and "About", and the version. Tests 17 to 202 became 25 to 210.
- **Checked.** The 8 new tests failed first against stubs; Test 20 failed again, with the version still 0.1.0, until
  `Cargo.toml` said 26.12.0. All 210 tests passed, the 3 on real recordings included, and clippy. The program's icon
  was found inside `aoe2-rec-parser.exe`, and the release build was started and showed its window. crapper: the new
  functions at most 6, once `Window::help_menu` was split from `Window::menu`. dryer: no duplicates. mutator on
  `src/lib.rs`: 15 killed, none survived; the new functions have no sites; 2 uncovered in `Selected::is`, untouched.
  `cargo fmt` with the guide's settings. `bash .github/scripts/check-rules.sh` passed. `cargo build --release`.
- **Documents.** `TESTS.md`: Tests 17 to 24, and the numbers and lines of the rest. `MAINTAINER.md`: the release
  steps, now with 26.12.0; the table of files, with `build/`, `help.rs`, `icons.rs` and `external.ico`; the report
  window's size. `TERMINOLOGY.md`: "Help menu" and "external icon". `DECISIONS.md`.

#### Not done

- The Help menu, its windows, the links, the icons in the title bars and the taskbar and the report window's size were
  not looked at; only the start of the program was. Requirements 278, 279, 282, 283, 291 to 297 are met in the
  window's code only.
- Requirement 288, the order of the lines of "About", has no test of its own: Tests 20 to 22 check each line by its
  place.

#### Questions

1. **Requirement 227.** It says the report window opens twice as wide and twice as high as it once did, which was
   1320 by 1040 points; it now opens at 800 by 650, as asked. Proposal: 227 becomes "The report window will open 800
   points wide and 650 points high."
2. **The version's form.** 26.12.0 reads as year, month and a number. Proposal: each release is numbered so, the
   next of December 2026 being 26.12.1, as the guide now shows.

### 21:04:37: the external icon a quarter of its size, raised like an apostrophe

#### What changed

- **Why.** The external icon was found too large; it is to be a quarter of its size, and to stand high, like an
  apostrophe. No requirement was asked for: the size and place of the icon are left to the code.
- **The icon.** `external` in `src/gui/dialogs/icons.rs` pads the icon's texture below with clear space,
  `EXTERNAL_SHRUNK`, 4, times its height, and has egui make it smaller with mipmaps, so that it stays legible. `marker`
  in `help.rs` draws it as wide as a quarter of the text's height and as high as the text, so that the icon fills
  the top quarter: a quarter of its size, at the top of the line.
- **Tests.** 210, unchanged; no test runs the window.
- **Checked.** All 210 tests passed and clippy; the release build was started and showed its window. `bash
  .github/scripts/check-rules.sh` passed. `cargo build --release` was run.
- **Documents.** `DECISIONS.md`.

#### Not done

- The icon was not looked at; whether it reads well at a quarter of the text's height is to be seen in the program.

### 21:11:34: the external icon a third of its size, and the thanks of "About" drafted

#### What changed

- **The icon.** A quarter was found too small: `EXTERNAL_SHRUNK` is 3, so the external icon is a third of its first
  size, at the top of the line.
- **Draft.** `documentation/draft_REQUIREMENTS.md` holds Requirements 298 to 302: the line of the source code with
  its link (298, 299), the line of thanks (300), their place after the Microsoft line (301), and a link for aoc-mgz
  (302).
- **Reading.** The thanks to Dennis Keil were asked for "the API we're using". That is aoe2companion's API, at
  `data.aoe2companion.com`, which gives the match lists and the Steam IDs; aoe2companion was taken to be Dennis
  Keil's, from what is known of it, not from a source in the project. The draft names it "the aoe2companion API".
- **Tests.** 210, unchanged.
- **Checked.** All 210 tests passed. `bash .github/scripts/check-rules.sh` passed. `cargo build --release` was run.
- **Documents.** `draft_REQUIREMENTS.md`. `DECISIONS.md`.

#### Not done

- Nothing of the draft is built. The icon was not looked at.

#### Questions

1. **"free and open software".** The usual words are "free and open-source software". Proposal: kept as asked, or
   "free and open-source software".
2. **Dennis Keil.** Proposal: the line is checked against aoe2companion's own page, that it is his.
3. **The aoc-mgz link.** Proposal: a link, as drafted in Requirement 302, with the external icon; or plain text.
4. **The place of the new lines.** Proposal: after the Microsoft line, as drafted in Requirement 301.

### 21:13:59: the questions on the thanks of "About" answered

#### What changed

- **Answers.** Of the questions of 21:11:34, in
  [the external icon a third of its size, and the thanks of "About" drafted](#211134-the-external-icon-a-third-of-its-size-and-the-thanks-of-about-drafted):
  the wording of "free and open software" was mended by hand (1); aoe2companion is Dennis Keil's (2); aoc-mgz is a
  link (3); the new lines follow the Microsoft line (4). "aoe2companion API" is to be a link too, to where the API was
  found.
- **Found.** The API was found and is used at `https://data.aoe2companion.com/api`, which has no page of its own:
  opened, it answers HTTP 403 with a page of the host's blocking. `https://www.aoe2companion.com`, the site the
  README links, answers 200.
- **Draft.** `documentation/draft_REQUIREMENTS.md` now holds Requirement 303: "aoe2companion API" links
  `https://www.aoe2companion.com`.
- **Tests.** 210, unchanged; no code was changed.
- **Checked.** `bash .github/scripts/check-rules.sh` was run.
- **Documents.** `draft_REQUIREMENTS.md`.

#### Not done

- Nothing of the draft is built. The draft still reads "free and open software"; the mended wording was not seen in
  it.

#### Questions

1. **The link of "aoe2companion API".** Proposal: the site, `https://www.aoe2companion.com`, as drafted, as the API's
   own address shows only a page of blocking; or the API's address, if that is wanted all the same.
2. **"free and open software".** Proposal: the mended wording is written into Requirement 298 as it is copied.

### 21:14:53: the aoe2companion API linked to its repository

#### What changed

- **Answers.** Of question 1 of 21:13:59, in
  [the questions on the thanks of "About" answered](#211359-the-questions-on-the-thanks-of-about-answered): the link
  is to be https://github.com/denniske/aoe2companion-api.
- **Found.** That repository is `denniske`'s, last pushed to on 2026-10-31. It holds a collection of Bruno requests for
  the API: its environment `prod` sets the host `https://data.aoe2companion.com`, and its request `matches` is
  `/api/matches?profile_ids=...&page=1`, the one the application makes. It has no README.
- **Draft.** Requirement 303 in `documentation/draft_REQUIREMENTS.md` links that repository, in place of
  `https://www.aoe2companion.com`.
- **Tests.** 210, unchanged; no code was changed.
- **Checked.** `bash .github/scripts/check-rules.sh` was run.
- **Documents.** `draft_REQUIREMENTS.md`.

#### Not done

- Nothing of the draft is built.

### 21:57:16: the source and the thanks in "About"

#### What changed

- **Why.** Requirements 298 to 302 were added to `REQUIREMENTS.md`, with "free and open source software" in 298.
  Requirement 303, the link of "aoe2companion API", was not among them, but that link was asked for at 21:13:59 and
  21:14:53, and is built.
- **The texts.** `SOURCE` and `THANKS` in `src/lib.rs`. `about()` gives five lines: the source fourth, the thanks
  fifth (Requirement 301). The thanks line has two links, so `THANKS` is two `Linked` parts written as one line.
- **The window.** `linked` in `src/gui/dialogs/help.rs` draws a line of one or more `Linked` parts, each link with the
  external icon after it; "About" draws the Microsoft line, the source and the thanks with it.
- **Tests.** 214, up from 210. New: Tests 25 to 28: the source line and its link, the thanks line, and the link of
  aoc-mgz. Test 22 was renamed `test_022_about_shows_the_game_content_usage_rules_third`, as the Microsoft line is no
  longer the last. Tests 25 to 210 became 29 to 214. The link of "aoe2companion API" has no test, as no requirement
  holds it yet.
- **Checked.** The 4 new tests failed first against empty stubs, then passed. All 214 tests passed, the 3 on real
  recordings included, and clippy. crapper: the new and changed functions at most 6. dryer: no duplicates. mutator on
  `src/lib.rs`: 15 killed, none survived, no sites in the new code. `bash .github/scripts/check-rules.sh` passed.
  `cargo build --release` was run, and the program was started and showed its window.
- **Documents.** `TESTS.md`: Tests 25 to 28, Test 22's purpose, and the numbers and lines of the rest.
  `draft_REQUIREMENTS.md`: only Requirement 303 is left in it. `DECISIONS.md`.

#### Not done

- The window of "About" was not looked at; Requirements 299, 302 and the link of 303 are met in the window's code only.

#### Questions

1. **Requirement 303.** It is built but not in `REQUIREMENTS.md`. Proposal: it is copied in from
   `draft_REQUIREMENTS.md`, and a test of the link is added then.

## 2026-12-08

### 14:15:59: no text overlapping in the Help windows

#### What changed

- **Why.** In "About", "aoe2companion API" was drawn over "the", at the start of the last row of the thanks.
- **Cause.** The thanks are two `Linked` parts; the text before the second link is empty. `linked` drew it as an empty
  label after the label " and to Dennis Keil for the ", which had wrapped onto a new row, and the empty label put the
  next link back at the start of that row, over "the".
- **Fix.** `words` in `src/gui/dialogs/help.rs` draws a text only when it is not empty; `linked` draws each part's text
  before and after its link with it. The fields of `Help` are public, so that a test can open its windows.
- **Tests.** 215, up from 214. New: Test 29, in `tests/help/help_menu.rs`, which takes in `help.rs` and `icons.rs`
  from `src/gui/dialogs/`, draws "Support" and "About" with egui and no screen, one at a time at 1280 by 720, and
  checks that no two rows of text overlap: every text of the windows, not only the thanks. Tests 29 to 214 became 30
  to 215.
- **Checked.** Test 29 failed before the fix, naming two rows at the same place on the last row of "About", and passed
  after it. An earlier run of it failed on every label that continues a row, as the text's leading space was measured;
  rows are measured without it. All 215 tests passed, the 3 on real recordings included, and clippy. crapper: `words`
  6. dryer: no duplicates. `bash .github/scripts/check-rules.sh` passed. `cargo build --release` was run, and the
  program was started and showed its window.
- **Documents.** `TESTS.md`: Test 29, and the numbers and lines of the rest. `DECISIONS.md`.

#### Not done

- The window was not looked at after the fix; Test 29 stands for that.
- crapper and mutator count `help.rs` as uncovered, as the test builds the file from its own place and not from
  `src/`; its functions were not mutated.

### 23:42:55: a "Contact Support" link in the report window, and the version written in Cargo.toml alone

#### What changed

- **Why.** The support form does not always open by itself when a report is made; the report window now offers a
  link to it.
- **The link.** Once a report is made, the row of "Make report" shows "Contact Support" at its right end, with the
  icon "external.ico" after it (Requirement 297). It opens the same address as Requirement 188. It is drawn by
  `contact` in `src/gui/dialogs/report.rs`; `ReportWindow` loads the icon the first time it is drawn. `marker` in
  `src/gui/dialogs/help.rs` is public, so that both windows draw the icon the same way.
- **The version.** `Cargo.toml` says 26.12.1. Test 20 compared the first line of "About" with "AoE2 Rec Parser,
  version 26.12.0", copied from Requirement 285, and so failed at every new version, though the version is written in
  `Cargo.toml` alone. It now checks only that the line starts with "AoE2 Rec Parser, version "; Test 24 checks the
  version itself (Requirement 290).
- **Tests.** 215, unchanged. Test 20 changed.
- **Checked.** All tests passed, and `bash .github/scripts/check-rules.sh`. `cargo build --release` made
  `target/release/aoe2-rec-parser.exe`, version 26.12.1.
- **Documents.** `TESTS.md`: the expectation of Test 20. `DECISIONS.md`.

#### Not done

- No requirement covers the link, so no test checks it (Rule 25).
- Requirement 285 still names version 26.12.0; only the chief developer may change it (Rule 2).
- The release binary was not started, and the link was not seen in the window.
- The tag and the release on GitHub are not made: they need a commit (Rule 0).

#### Questions

1. **A requirement for the link.** Proposal: 'When the report is made, the report window will show a link "Contact
   Support" at the right end of the row of "Make report", that opens the address of Requirement 188 in the default
   web browser.'
2. **Requirement 285.** It names version 26.12.0, against the decision that the version is written in `Cargo.toml`
   alone. Proposal: '"About" will show a window whose first line is "AoE2 Rec Parser, version v", with v the version
   of Requirement 290.'
3. **The link's place.** It stands at the right end of the row; the picture given put it a little in from the edge.
   Proposal: kept at the right end.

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
