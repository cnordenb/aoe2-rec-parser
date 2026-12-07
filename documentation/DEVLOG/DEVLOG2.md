# Development log, part 2

- [2026-12-06](#2026-12-06)

Part 2 of the development log. It follows [part 1](DEVLOG1.md) and goes on in [part 3](DEVLOG3.md). The
decisions made in the log are listed in [DECISIONS.md](../DECISIONS.md).

## 2026-12-06

### 16:02:48: the questions on the text of a report answered

#### What changed

- **Answers.** Of the questions of [15:56:28](DEVLOG1.md#155628-requirements-drafted-for-the-text-of-a-report):
  - n is the number of matches whose recordings the report includes, and the text says "at least n" (1);
  - with a current win streak, a disconnect abuse report takes only the matches within it (2);
  - without one, the report is made all the same, with no word of a win streak (3);
  - the "win rate" reads 100% whatever the numbers, as the streak claims it (4);
  - "Date:" takes a colon like the other fields (5);
  - no field of a report is "N/A"; a field not known is left out (6);
  - "Elo deflation" is left as it is, its lines included (7);
  - a report asks no server for the win streak: it uses what "Current win streak" read, kept from then (8).
- **Draft.** `documentation/draft_REQUIREMENTS.md` now holds Requirements 189 to 203. Answer 1 was read as one
  number for both places the example had n: the matches included, the disconnects whose recordings are in
  `replay_files.zip`. Answer 6 was read as applying to both choices, so the Steam ID and the name are left out of
  "Reporting player" when not known (189, 190). The win streak is kept while the application runs (198), which is a
  question below.
- **Replaced.** Requirement 183's line for "Disconnect abuse", by Requirement 200; and the "N/A" of a Steam ID not
  yet known, of [15:43:13](DEVLOG1.md#154313-reporting-a-player-built).
- **Tests.** 147, unchanged; no code was changed.
- **Checked.** `bash .github/scripts/check-rules.sh` was run.
- **Documents.** `draft_REQUIREMENTS.md`. `DECISIONS.md`.

#### Not done

- Nothing of the draft is built.

#### Questions

1. **Keeping the win streak.** Read by "Current win streak", it is kept until the application closes. After a
   restart, recordings opened from "Previous downloads" have no win streak known, and the report says nothing of
   one. Keeping it between runs would let it go stale: "They currently have" would then be untrue. Proposal: kept
   while the application runs only (Requirement 198).
2. **The log over 1000 lines.** With this section, `DEVLOG1.md` has over 1000 lines, all of them the day
   2026-12-06, so Rule 18 (at most 1000 lines a part) and Rule 22 (a day never split) cannot both be kept; moving the
   whole day into `DEVLOG2.md` would leave it as long. The day was left whole in `DEVLOG1.md`, and
   `check-rules.sh` fails on it meanwhile. Proposal: Rule 22 lets a day that alone passes 1000 lines go on in the
   next part, split between two sections, the next part starting with the day's date again.

### 16:06:59: a day longer than a part, and the win streak kept while the application runs

#### What changed

- **Answers.** Of the questions of [16:02:48](#160248-the-questions-on-the-text-of-a-report-answered): the win
  streak is not kept between runs of the application, only while it runs (1); Rule 22 was amended so that a day
  that alone passes 1000 lines may be split between parts (2).
- **Log.** `DEVLOG1.md` had 1026 lines, all of 2026-12-06. Its sections up to 15:56:28 stay in it, 987 lines; the
  day goes on in the new `DEVLOG2.md` from 16:02:48. The two parts link to each other, and the link in
  `DECISIONS.md` to 16:02:48 now leads to `DEVLOG2.md`.
- **Check.** `.github/scripts/check-rules.sh` takes a day found at the end of one part and the start of the next as
  one day, and still fails a day found twice otherwise.
- **Procedure.** `.claude/skills/devlog/references/splitting.md` now says how a day that alone passes 1000 lines is
  split, by Rule 22 as amended.
- **Tests.** 147, unchanged; no code was changed.
- **Checked.** `bash .github/scripts/check-rules.sh` passed, with 2026-12-06 in both parts.
- **Documents.** `DEVLOG1.md`, `DEVLOG2.md`. `TERMINOLOGY.md`: "day". `DECISIONS.md`.

#### Not done

- Rule 22 reads "unnless"; `RULES.md` was left as it is, as only the chief developer changes it.

### 16:20:37: the text of a disconnect abuse report built

#### What changed

- **Why.** Requirements 189 to 203 were added to `REQUIREMENTS.md`, and nothing of them was built.
- **How the requirements were read.** `REQUIREMENTS.md` keeps Requirements 182 and 183 for both choices, while the
  draft said that with Requirements 189 to 203 they would apply to "Elo deflation" only; 182 and 183 also clash with
  Requirement 200 for "Disconnect abuse". The draft's reading was taken: 182 and 183 for "Elo deflation", 200 for
  "Disconnect abuse". It is a question below.
- **Streak.** `Streak`, the wins and the span of a win streak, is put in the `Batch` of `fetch_streak`, and kept by
  `Collection::take` in `streaks`, by profile ID, while the application runs. `make_report` is given it, so a
  report asks no server; with it, "Disconnect abuse" takes only the matches within the span.
- **Text.** The new `src/report/text.rs`, `report_text`: the player's line leaves out a name or Steam ID not known;
  for "Disconnect abuse" it goes on with the win streak, if known, and the code of conduct; then the paragraph of
  the disconnects, and a line for each match, "Match: i, Date: ..., Time: ... UTC, Replay: f", the match ID taken
  from a name such as `AgeIIDE_Replay_517632583.aoe2record` and left out when there is none. "Elo deflation" reads
  as before. A Steam ID still being looked up is no longer written as "N/A".
- **Tests.** 158, up from 147. New: Test 129, the win streak kept, in `tests/fetch/win_streak.rs`; Tests 147 to
  156, the report's text, in `tests/report/report_player.rs`. Tests 129 to 145 became 130 to 146, and the rules'
  tests 157 and 158.
- **Checked.** All 11 new tests but Test 150 failed first against stubs; Test 150, no win streak told when none is
  known, passed against them, as they told of none, and failed once the text was made to tell of a streak always,
  which was undone. All 158 tests passed, the 3 on real recordings included, and clippy. A report was made from
  the 86 recordings in `target/debug/downloads` with the win streak read earlier, 8 wins from 2026-10-18 06:59:46
  to 2026-12-05 17:26:47 UTC: 67 disconnects within it, its text as in the example written by hand, which listed 68,
  one of them at 2026-12-05 17:29:34, after the streak's newest win. crapper: every function changed under CRAP 7.
  dryer: only the pair found at 15:43:13. mutator on `text.rs`, `violations.rs`, `src/fetch/streak.rs` and
  `src/load.rs`: 43 killed, none survived. `bash .github/scripts/check-rules.sh` passed.
- **Documents.** `TESTS.md`: the new tests, and the numbers of the rest from Test 129. `MAINTAINER.md`: the table
  of files and "How a report is made". `TERMINOLOGY.md`: "win streak span". `DECISIONS.md`.

#### Not done

- The window was not tried by hand.
- Requirement 199, that a report asks no server, and Requirement 203, no "N/A", have no test of their own:
  `make_report` is given no way to ask a server, and Tests 147, 148 and 156 check each field that could be missing.

#### Questions

1. **Requirements 182 and 183.** They still read as if for both choices. Proposal: they begin "For "Elo deflation","
   in `REQUIREMENTS.md`.
2. **A heading of `REQUIREMENTS.md`.** "## Fields that are not known" is indented by five spaces, so it is shown as
   text, not as a heading. Proposal: the spaces are taken out.

### 16:49:39: requirements drafted for dismissing errors

#### What changed

- **Draft.** `documentation/draft_REQUIREMENTS.md` holds Requirements 204 to 206: a "Dismiss errors" button, shown
  while there is an error message, that removes them. The window shows three kinds of message above the recording
  list: the files that could not be loaded, in red; the recordings skipped for the limit, in yellow; and one
  notice, in red, such as a fetch that failed, a match lost within a win streak or "no violating matches found".
- **Tests.** 158, unchanged; no code was changed.
- **Checked.** `bash .github/scripts/check-rules.sh` was run.
- **Documents.** `draft_REQUIREMENTS.md`. `DECISIONS.md`.

#### Not done

- Nothing of the draft is built.

#### Questions

1. **The yellow warning.** The warning of the recordings skipped for the limit is yellow, not red. Should "Dismiss
   errors" remove it too? Proposal: yes, as it is in the same place and as old (Requirement 206).
2. **Where the button is.** Proposal: beside the first message, above the recording list.
3. **Messages that are not errors.** The red notice also carries warnings that are not errors, such as a match lost
   within a win streak. Proposal: "Dismiss errors" removes them as well, as they are shown alike.

### 16:54:42: errors dismissed

#### What changed

- **Why.** Requirements 204 to 206 were added to `REQUIREMENTS.md`, and nothing of them was built.
- **Answers taken.** Questions 2 and 3 of [16:49:39](#164939-requirements-drafted-for-dismissing-errors) were not
  answered; their proposals were built: the button stands at the top of the messages, above the recording list, and
  it removes the red notice too, whether it is an error or a warning. Question 1 was answered by Requirement 206.
- **Collection.** `has_messages`, true while a file that could not be loaded or a recording skipped is named, and
  `dismiss`, which removes both, in `src/load.rs`.
- **Window.** `dismiss_button` in `src/gui/window.rs` shows "Dismiss errors" while `has_messages` holds or a notice
  is shown; it calls `dismiss` and removes the notice.
- **Tests.** 161, up from 158. New: Tests 96 to 98, in `tests/recordings.rs`. Every test after Test 95 was
  renumbered.
- **Checked.** The 3 new tests failed first against stubs, then passed. All 161 tests passed, the 3 on real
  recordings included, and clippy. crapper: `has_messages` and `dismiss` under CRAP 3; `messages` in the window rose
  to 72 with the button's condition in it, and went back to 20, its score before, once the condition moved to
  `has_messages` and the button to `dismiss_button`, 20, untested like the rest of the window. dryer: only the pair
  found at 15:43:13. mutator on `src/load.rs`: 14 killed, none survived. `bash .github/scripts/check-rules.sh`
  passed.
- **Documents.** `TESTS.md`: Tests 96 to 98, and the numbers of the rest. `DECISIONS.md`.

#### Not done

- The button was not tried by hand.

### 18:02:12: requirements drafted for a report in fields and in parts

#### What changed

- **Why.** The support form takes at most 5 attachments, and one zip of 68 recordings was too big. A report is to
  give its text in two fields to copy, subject and body, not in "report.txt", and its recordings in zip files of at
  most 30.
- **Draft.** `documentation/draft_REQUIREMENTS.md` holds Requirements 207 to 219 and the changes they need of
  Requirements 179 to 203.
- **Found.** The zip of 67 recordings made at 16:20:37 holds 174 MB: the zip is stored without compression, and a
  recording in `target/debug/downloads` holds 3.1 MB on average. A zip of 30 would hold about 92 MB.
- **Tests.** 161, unchanged; no code was changed.
- **Checked.** `bash .github/scripts/check-rules.sh` was run.
- **Documents.** `draft_REQUIREMENTS.md`. `DECISIONS.md`.

#### Not done

- Nothing of the draft is built. The support form's limit on the size of an attachment is not known.

#### Questions

1. **The size of a zip.** It is not known how large an attachment the support form takes; 30 recordings, stored,
   make about 92 MB. Proposal: the recordings are compressed in the zip, with `miniz_oxide`, already a dependency,
   and the form's limit is looked up on the form by hand.
2. **More than 150 matches.** 5 zip files of 30 hold 150. Proposal: past 150, the zip files go on, and the report
   window warns that the form takes 5.
3. **The body's mention of the zip.** Requirement 195 says "You can find their replay files in replay_files.zip."
   Proposal: "in replay_files_1.zip to replay_files_n.zip", or "in replay_files_1.zip" when there is one.
4. **One zip alone.** Proposal: it is named "replay_files_1.zip" too, so the name never depends on the count.
5. **The folder and the web page.** Proposal: "Make report" still opens the folder and the support form
   (Requirements 187 and 188).
6. **Edited text.** Proposal: an edit lasts until the next report is made or the window is closed, and is saved
   nowhere.

### 18:03:48: zip files of 30 confirmed small enough

#### What changed

- **Answers.** Of the questions of 18:02:12, in
  [requirements drafted for a report in fields and in parts](#180212-requirements-drafted-for-a-report-in-fields-and-in-parts):
  a zip file of 30 recordings was tried on the support form and taken, so the recordings stay stored without
  compression (1). Questions 2 to 6 are still open.
- **Tests.** 161, unchanged; no code was changed.
- **Checked.** `bash .github/scripts/check-rules.sh` was run.
- **Documents.** `DECISIONS.md`.

### 18:07:44: answers on a report in fields and in parts

#### What changed

- **Answers.** Of the questions of 18:02:12, in
  [requirements drafted for a report in fields and in parts](#180212-requirements-drafted-for-a-report-in-fields-and-in-parts):
  past 150 matches the zip files go on, and the window warns that the form takes 5 (2); the body says the replay
  files are "in the attached zip files" (3); "Make report" still opens the folder (5); edits are saved nowhere (6).
  The answer to 4, "na", was not understood, and the answer to 5 says the support form does not open.
- **Draft.** Requirement 195's new ending and Requirements 220 to 222 added to `draft_REQUIREMENTS.md`.
- **Found.** `open_all` in `src/gui/dialogs/report.rs` opens the folder and then the support form, each with
  `explorer`, and lets any failure pass unseen. Why the form does not open was not found; it was not tried, as it
  would open a page in the user's browser.
- **Tests.** 161, unchanged; no code was changed.
- **Checked.** `bash .github/scripts/check-rules.sh` was run.
- **Documents.** `draft_REQUIREMENTS.md`. `DECISIONS.md`.

#### Questions

1. **One zip alone.** Is a report with one zip file to name it "replay_files_1.zip" or "replay_files.zip"? Proposal:
   "replay_files_1.zip", as the body no longer names the files.
2. **The support form.** Is it to be opened still, with the fault found and mended, or is Requirement 188 to go?
   Proposal: mended, by opening it with the Windows shell's handler of web addresses, `rundll32
   url.dll,FileProtocolHandler`, in place of `explorer`, tried once by hand.

### 19:32:55: the support form opened in the browser

#### What changed

- **Answers.** Of the questions of 18:07:44, in
  [answers on a report in fields and in parts](#180744-answers-on-a-report-in-fields-and-in-parts): one zip file
  alone is named "replay_files.zip" (1); the support form is still to open, and its fault was to be mended (2).
- **Draft.** Requirement 218 limited to more than one zip file, and Requirement 223, "replay_files.zip", added to
  `draft_REQUIREMENTS.md`.
- **Fault.** Requirement 188 was not met: `explorer`, given the support form's address, opened the Documents folder,
  not the browser. Reproduced by running `explorer` with the address as `open_all` does.
- **Mended.** `open_all` in `src/gui/dialogs/report.rs` opens the address with `rundll32
  url.dll,FileProtocolHandler`, the Windows shell's handler of web addresses, in place of `explorer`. The folder is
  still opened with `explorer`.
- **Tests.** 161, unchanged: no test was written, as one would open a page in the browser on every run, and Rule 25
  allows no test that only checks the name of the program run.
- **Checked.** `rundll32 url.dll,FileProtocolHandler` was run by hand with an address of ageofempires.com holding
  `?` and `&`, and the default browser, Firefox, showed that page. The 158 tests that run by default passed, and
  clippy. `bash .github/scripts/check-rules.sh` passed.
- **Documents.** `MAINTAINER.md`: "How a report is made". `draft_REQUIREMENTS.md`. `DECISIONS.md`.

#### Not done

- "Make report" was not clicked in the application itself; only the command it runs was tried by hand.
- The Documents folder opened by the reproduction was left open.

### 19:47:12: a report in fields to copy and in zip files of 30

#### What changed

- **Why.** Requirements 207 to 223 were added to `REQUIREMENTS.md`, and nothing of them was built.
- **How the requirements were read.** The changes to earlier requirements that the draft listed were not made:
  Requirements 179 and 180 still ask for "report.txt", 185 for one "replay_files.zip", and 195 still names
  "replay_files.zip". The reading that breaks the fewest was built: "report.txt" is still written, its text made of
  the subject and the body; 195's text is unchanged; and where 185 and Requirements 215 to 218 differ, past 30
  matches, the newer 215 to 218 are followed. It is a question below.
- **Report.** `Report` holds `subject` and `body` in place of `text`; `report_text` in `src/report/text.rs` writes
  the body alone. `Report::write` in `src/report/writing.rs` removes the zip files of an earlier report and writes
  the recordings in zip files of at most 30, oldest first, `replay_files.zip` when there is one, `replay_files_1.zip`
  and onwards when more. `Report::warning` gives the warning of Requirement 220 past 5 zip files.
- **Report window.** `src/gui/dialogs/report.rs`: the window stays open after "Make report" and shows the warning,
  "Subject" and "Body" in fields to edit, each with "Copy", which puts its text on the clipboard. Closing the window
  or making the next report drops the edits; nothing is saved.
- **Mended in passing.** The line breaks of `report_text` and of `receive` in `src/gui/window.rs` were written as
  line breaks inside the strings, not as `\n`; they are now `\n`. The text is the same.
- **Tests.** 168, up from 161. New: Tests 150 to 156, in `tests/report/report_player.rs`. The rules' tests became
  167 and 168. Test 149's purpose now names Requirement 223 too.
- **Checked.** Tests 152 to 154 and 156 failed first against stubs, then passed. Tests 150 and 151 passed against
  them, as the fields were the stub, and Test 155, as no numbered zip file was made yet; each failed with its code
  broken on purpose: the subject left empty, the player's line left out of the body, the old zip files not removed;
  each breakage was undone. All 168 tests passed, the 3 on real recordings included, and clippy. A report was made
  twice in the same folder from the 89 recordings in `target/debug/downloads` with the win streak of 8: 67
  disconnects in `replay_files_1.zip` (30, 81 MB), `replay_files_2.zip` (30, 74 MB) and `replay_files_3.zip` (7,
  16 MB), each read whole by Python's `zipfile`, oldest first. crapper: `show` in the report window scored 12,
  untested, and 2 once its two conditions were written as `iter_mut` and `filter`; every other function changed
  under CRAP 8. dryer: only the pair found at 15:43:13. mutator on `writing.rs`, `text.rs` and `violations.rs`: 36
  killed, none survived. `bash .github/scripts/check-rules.sh` passed.
- **Documents.** `TESTS.md`: Tests 150 to 156, Test 149's purpose, and the numbers of the rules' tests.
  `MAINTAINER.md`: the table of files and "How a report is made". `TERMINOLOGY.md`: "report", "report subject", "report body".
  `DECISIONS.md`.

#### Not done

- The report window was not tried by hand: the fields, "Copy" and the warning have no test, as egui is not driven
  by the tests (Requirements 209 to 214, 221 and 222).

#### Questions

1. **The draft's changes to earlier requirements.** Requirements 179, 180 and 185 are to go, 186 and 195 to be
   reworded, and "report.txt" in 181 to 203 to read "the body", as the draft listed. Until then "report.txt" is
   still written. Proposal: those changes are made in `REQUIREMENTS.md`, and "report.txt" is then no longer written.

### 19:50:40: the flickering display found again

#### What changed

- **Why.** The display's frame rate was again found lowered, and the screen flickering, while the application is
  open, after the fix of raw mouse motion; that fix is still in `src/gui/main.rs`.
- **Found.** The graphics card is an NVIDIA GeForce RTX 2070 SUPER, driver 32.0.16.2114, and the main monitor an
  ASUS ROG PG258Q at 240 Hz, a G-SYNC monitor. With G-SYNC on for windowed applications, the monitor's refresh rate
  follows the frames the window in front presents. The application draws a frame only when something changes, at
  times once a second; before the fix of raw mouse motion, about 160 a second. Either would take the monitor off 240
  Hz, and a low, uneven refresh rate is known to flicker on such monitors. This is a likely cause, not a proven one.
- **Tests.** 168, unchanged; no code was changed.
- **Checked.** `bash .github/scripts/check-rules.sh` was run.

#### Not done

- The cause is not confirmed, and nothing is mended.

#### Questions

1. **Only in front?** Does the flickering stop when another window is clicked, with the application left open
   behind it? If so, G-SYNC following the window in front is the cause.
2. **G-SYNC for windows.** In the NVIDIA Control Panel, under "Display", "Set up G-SYNC", is "Enable for windowed
   and full screen mode" chosen?
3. **The mend.** If both are so, which is wanted? Proposal: in the NVIDIA Control Panel, under "Manage 3D settings",
   "Program settings", `aoe2-rec-parser.exe` is added with "Monitor Technology" set to "Fixed Refresh", which
   needs no change to the application. The other way, the application drawing at the monitor's rate always, would
   keep a core of the processor busy while it is open.

### 19:54:54: requirements drafted for the report window and the player of a fetch

#### What changed

- **Why.** The report window was found too small, in a corner and of a fixed size. A player was found not selected
  after a profile ID was given to fetch.
- **Found.** A fetch that brings recordings selects the player of its profile ID (Requirement 158, Test 121), in
  the application running since 19:48:46, built at 19:40:55 from the code of now. A fetch that fails selects no
  one: a profile ID with no current win streak, no ranked 1v1 Random Map matches, or a match list that cannot be
  read ends in an error message alone. Which case was met is not known.
- **Report window.** It opens where egui places it, sized to what it holds: about 660 points wide and 520 high once
  a report is made, as `WIDTH` is 640 and the body's `BODY_HEIGHT` 360. The application's window opens at 1280 by
  720. The report window is drawn inside the application's window, not apart from it on the screen.
- **Draft.** `documentation/draft_REQUIREMENTS.md` holds Requirements 224 to 227.
- **Tests.** 168, unchanged; no code was changed.
- **Checked.** `bash .github/scripts/check-rules.sh` was run.
- **Documents.** `draft_REQUIREMENTS.md`. `DECISIONS.md`.

#### Not done

- Nothing of the draft is built.

#### Questions

1. **The fetch that left no player selected.** Which fetch was it, "Latest matches" or "Current win streak", and
   did it end in a message? Proposal: whenever a profile ID is fetched, its player is selected, even when the fetch
   fails (Requirement 227).
2. **The middle of the screen.** The report window lives inside the application's window. Proposal: centred in the
   application's window (Requirement 224), which is the middle of the screen when the application fills it.
3. **Twice as big.** Twice the size it opens at now, about 1320 by 1040 points, is larger than the application's
   window at its first size, 1280 by 720. Proposal: twice as large, but never larger than the application's window.

### 20:07:05: the report window centred and resizable, and the player of a failed fetch selected

#### What changed

- **Why.** Requirements 224 to 227 were added to `REQUIREMENTS.md`, and nothing of them was built.
- **Answers taken.** Questions 2 and 3 of
  [19:54:54](#195454-requirements-drafted-for-the-report-window-and-the-player-of-a-fetch) were not answered; their
  proposals were built: the report window centred in the application's window, and twice as large but never larger
  than it. Question 1 was answered by Requirement 227.
- **Report window.** `show` in `src/gui/dialogs/report.rs` opens the window centred, resizable, at `OPENED`, 1320 by
  1040 points, twice the about 660 by 520 it held once a report was made, cut to the application's window. The
  fields fill the window's width, and the body its height.
- **Failed fetch.** `Batch::failed` in `src/fetch/fetching.rs` makes, of a fetch that failed, a batch with no
  recordings, the error as its warning and the profile ID's player as `selected`, with no name, as the name is read
  by the fetch. `Wanted::run` in `src/gui/dialogs/profile.rs` uses it, so the error is shown as before and the player
  is selected. As every batch taken, it also clears the files that could not be loaded and the recording selected;
  the recordings held stay.
- **Tests.** 169, up from 168. New: Test 125, in `tests/fetch/fetch_by_profile.rs`. Tests after Test 124 renumbered.
- **Checked.** Test 125 failed first against a stub, then passed. All 169 tests passed, the 3 on real recordings
  included, and clippy. crapper: `Batch::failed` 1; `Wanted::run` in the fetch dialog, untested, scored 12 as before
  with the failed batch in it, and was split into `attempt`, the earlier `run`, 12 as before, `id`, 2, and `run`, 2. dryer:
  only the pair found at 15:43:13. mutator on `src/fetch/fetching.rs`: 4 killed, none survived.
  `bash .github/scripts/check-rules.sh` passed.
- **Documents.** `TESTS.md`: Test 125, and the numbers after it. `MAINTAINER.md`: "How recordings are fetched" and
  "How a report is made". `DECISIONS.md`. The draft moved to `deletion/draft_REQUIREMENTS_224_227.md`.

#### Not done

- The report window was not seen: its size, place and resizing were not tried by hand, and the size it held before,
  660 by 520, is reckoned from the code, not measured.
- The flickering display of [19:50:40](#195040-the-flickering-display-found-again) is not mended: G-SYNC was
  confirmed as the cause, and the fix is to be made in the application; the monitor's refreshes per second were not
  yet logged with the application in front.

#### Questions

1. **The name of a failed fetch's player.** The card shows "N/A" as the name. Proposal: it stays so, as reading the
   name asks the server again after a fetch that failed.

### 20:10:41: requirements drafted for zip files of at most 50 MB

#### What changed

- **Why.** The support form was found to take attachments of at most 50 MB, not zip files of 30 recordings, which
  hold about 70 MB. Zip files of 20 recordings were asked for.
- **Found.** The 67 recordings of the report made at 19:47:12 hold 2.54 MB on average, 5.00 MB at most. In zip files
  of 20 they make 54.3, 54.2, 46.0 and 15.7 MB, two over 50 MB; of 18, 46.4, 50.3, 47.8 and 25.8 MB; of 17, 41.6,
  47.8, 47.6 and 33.2 MB; of 15, 37.0, 43.9, 41.6, 32.1 and 15.7 MB. 20 recordings in a row hold up to 57.8 MB. No
  number of recordings keeps every zip file under 50 MB, as a recording's size follows the game's length.
- **Draft.** `documentation/draft_REQUIREMENTS.md` holds Requirements 228 and 229, zip files filled up to 50 MB in
  place of 30 recordings: 4 zip files of the 67.
- **Tests.** 169, unchanged; no code was changed.
- **Checked.** The sizes were read with Python's `zipfile` from the zip files written at 19:47:12.
  `bash .github/scripts/check-rules.sh` was run.
- **Documents.** `draft_REQUIREMENTS.md`. `DECISIONS.md`.

#### Not done

- Nothing of the draft is built. Whether the form counts 50 MB as 50 000 000 bytes or as 52 428 800 is not known;
  the draft takes the smaller.

#### Questions

1. **By size or by number.** Proposal: zip files filled up to 50 MB (Requirements 228 and 229), as 20 recordings
   would pass 50 MB for this player. Otherwise, a number that keeps under 50 MB here, 17, would still pass it for a
   player of longer games.

### 20:20:09: zip files of at most 50 MB

#### What changed

- **Why.** Requirements 228 and 229 were added to `REQUIREMENTS.md`, and Requirement 216, 30 recordings to a zip
  file, rescinded. The answer to the question of
  [20:10:41](#201041-requirements-drafted-for-zip-files-of-at-most-50-mb): zip files filled up to 50 MB.
- **Zip files.** `Report::write` in `src/report/writing.rs` fills each zip file while the next recording fits under
  `MOST_BYTES`, 50 000 000 bytes, in `parts_of`. The size of a zip file is reckoned from the files' sizes, read from
  the disk without reading the files: `entry_bytes`, 76 bytes and the name twice for each recording, and `END_BYTES`,
  22. `write` returns a `Written`, the folder and the number of zip files, and the warning of more than 5 is
  `Written::warning`, in place of `Report::warning`.
- **Tests.** 170, up from 169. Tests 163 to 168, in `tests/report/report_player.rs`, now share 3 recordings made
  once and lengthened on the disk to 17 000 000 bytes each, about 51 MB, so that a report of them makes 2 zip files;
  each run writes about 150 MB. Test 164, a zip file of at most 30 recordings, became Test 164, no zip file larger
  than 50 000 000 bytes, and Test 165, a zip file takes recordings while they fit, is new. Test 168, the warning, is
  made on a `Written` of 6 zip files, not on 151 recordings. The rules' tests became 169 and 170.
- **Checked.** Tests 163 to 166 failed first, with the split of 30 left in, then passed. Tests 167 and 168 passed
  against it; each failed with its code broken on purpose, the old zip files not removed and the warning moved past
  6, and the breakage was undone. The zip files of the tests hold 34 000 230 and 17 000 126 bytes, as reckoned. All
  170 tests passed, the 3 on real recordings included, and clippy. The report of 67 disconnects from
  `target/debug/downloads` made 4 zip files of 19, 18, 19 and 11 recordings, 49 929 763, 48 248 695, 49 057 328 and
  23 016 524 bytes, each read whole by Python's `zipfile`. crapper: `write` 8, `parts_of` 4. dryer: only the pair
  found at 15:43:13. mutator on `writing.rs`: 31 killed, none survived. `bash .github/scripts/check-rules.sh` passed.
- **Documents.** `TESTS.md`: Tests 163 to 168, and the numbers of the rules' tests. `MAINTAINER.md`: "How a report is
  made". `DECISIONS.md`.

#### Not done

- The zip files were not sent through the support form.
- Whether the form counts 50 MB as 50 000 000 bytes or 52 428 800 is still not known; the smaller is used.

### 22:38:32: requirements drafted for resizing and moving the report window

#### What changed

- **Why.** Resizing the report window was found to lag, the corner opposite the one dragged was found to move, and
  the report window cannot leave the application's window.
- **Found.** The report window is placed by its centre, `pivot(Align2::CENTER_CENTER)` in
  `src/gui/dialogs/report.rs`. egui sets a dragged window's top left corner from its size of the frame before, and
  keeps the centre where it was, so the window grows on both sides and the dragged corner trails the pointer by a
  frame (`resize_response` and `AreaState::set_left_top_pos` in egui 0.38). An egui window is drawn inside the
  application's window; to leave it, the report window has to be a window of its own, an egui viewport.
- **Draft.** `documentation/draft_REQUIREMENTS.md` holds Requirements 230 to 232: the dragged corner stays under the
  pointer, the opposite corner stays where it was, and the report window can be moved outside the application's
  window. The lag is drafted as Requirement 230, as a requirement may not be non-functional (Rule 30).
- **Tests.** 170, unchanged; no code was changed.
- **Checked.** egui 0.38's code of a window's resizing was read. `bash .github/scripts/check-rules.sh` was run.
- **Documents.** `draft_REQUIREMENTS.md`. `DECISIONS.md`.

#### Not done

- Nothing of the draft is built. The lag was not measured; its cause was read from egui's code.

#### Questions

1. **A window of its own.** Proposal: the report window becomes a window of its own, opened centred on the
   application's window (Requirement 224), so that Windows moves and resizes it and Requirements 230 to 232 follow.
   It then shows in the taskbar as a second window. Otherwise, placed by its top left corner, it meets 230 and 231
   but stays inside the application's window.

### 22:40:34: the report window in the Win32 API, and the progress of a report drafted

#### What changed

- **Answers.** Of the question of 22:38:32, in
  [requirements drafted for resizing and moving the report window](#223832-requirements-drafted-for-resizing-and-moving-the-report-window):
  the report window is to be made with the Win32 API in place of egui (1).
- **Why.** The user was found to wait after "Make report" with nothing saying so: the report is made on the GUI
  thread, writing up to hundreds of megabytes of zip files, and "Make report" is greyed out without a word while the
  Steam ID is looked up. It was asked that the user never wait without being told so, and that "Make report" show its
  progress in three steps.
- **Draft.** `documentation/draft_REQUIREMENTS.md` now holds Requirements 230 to 242: 233, no wait without a
  message; 234, the wait for the Steam ID; 235 to 242, the progress window and its three lines, each ending in a
  green checkmark when its step is done.
- **Tests.** 170, unchanged; no code was changed.
- **Checked.** `bash .github/scripts/check-rules.sh` was run.
- **Documents.** `draft_REQUIREMENTS.md`. `DECISIONS.md`.

#### Not done

- Nothing of the draft is built.

#### Questions

1. **What is made in the Win32 API.** Proposal: the report window is a Win32 window with Windows' own controls, the
   radio buttons, "Make report", the "Subject" and "Body" fields and their "Copy" buttons, through the
   `windows-sys` crate, which `winit` already uses; the rest of the application stays in egui. Otherwise it is an
   egui viewport, a window of its own drawn by egui, which would keep egui's resizing.
2. **The progress window.** Proposal: a Win32 window of its own, centred on the report window, the report made on a
   thread of its own meanwhile. It closes by itself once the third checkmark has been shown for a second.
3. **A step that fails.** Proposal: the step's "..." is replaced by a red cross and the error is shown under the
   lines, in place of the error in the application's window; the window then stays open until closed.
4. **Requirement 233 elsewhere.** Loading and fetching already show "Parsing n/m" and "Fetching n/m". Proposal: no
   other wait is changed now than those of Requirements 234 to 242; any other wait found later is mended as a bug
   of 233.

### 22:43:26: egui kept, and every wait to be shown

#### What changed

- **Answers.** Of the questions of 22:40:34, in
  [the report window in the Win32 API, and the progress of a report drafted](#224034-the-report-window-in-the-win32-api-and-the-progress-of-a-report-drafted):
  egui is kept for now, and the report window is not made in the Win32 API (1); every wait of the user is to say
  that the application is working, so that it is not taken for hung (4). Questions 2 and 3 are still open.
- **Replaced.** The decision of 22:40:34 to make the report window in the Win32 API.
- **Found.** A fetch shows "Fetching 0/50" while it reads the match list and the player's name, and a win streak
  fetch "Fetching 0/0" while it reads ageofempires.com and up to 100 pages of aoe2companion: both look stopped.
- **Draft.** `documentation/draft_REQUIREMENTS.md` now holds Requirements 230 to 245: 243 and 244, the two waits of a
  fetch named, and 245, a spinner beside every message of a wait.
- **Tests.** 170, unchanged; no code was changed.
- **Checked.** `bash .github/scripts/check-rules.sh` was run.
- **Documents.** `draft_REQUIREMENTS.md`. `DECISIONS.md`.

#### Not done

- Nothing of the draft is built.

#### Questions

1. **The report window outside the application's window.** In egui, Requirement 232 needs an egui viewport, a
   window of its own that egui draws and Windows moves and resizes; it shows in the taskbar as a second window.
   Proposal: so.
2. **The progress window.** Proposal: an egui modal over the report window, the report made on a thread of its own
   meanwhile; it closes by itself once the third checkmark has been shown for a second.
3. **A step that fails.** Proposal: the step's "..." is replaced by a red cross and the error is shown under the
   lines, in place of the error in the application's window; the progress window then stays open until closed.

### 23:01:34: the report window a window of its own, and every wait shown

#### What changed

- **Why.** Requirements 230 to 245 were added to `REQUIREMENTS.md`. Questions 1 to 3 of
  [22:43:26](#224326-egui-kept-and-every-wait-to-be-shown) were not answered; their proposals were carried out, as
  the readings that break the fewest rules and requirements.
- **The report window.** `src/gui/dialogs/report.rs` shows it as an egui viewport, a window of its own
  (`show_viewport_immediate`), in place of an `egui::Window` placed by its centre: Windows moves and resizes it, so a
  dragged corner follows the pointer, the opposite corner stays, and it can leave the application's window
  (Requirements 230 to 232). It opens centred on the application's window, 1320 by 1040 points or the screen if
  smaller, placed once while it is open. While the Steam ID is looked up, a spinner and "Looking up the Steam ID..."
  stand beside "Make report" (234).
- **The steps of a report.** `make_in_steps`, in the new `src/report/steps.rs`, makes a report in three `Step`s and
  reports each when done: `Finding`, `choose` in `violations.rs`; `Aggregating`, `write_zips` in `writing.rs`; and
  `Generating`, the subject, body and `report.txt`. `make_report` became `choose` and `Chosen::draft`, and
  `Report::write` became `write_text` and `write_zips`, so that each step is written once.
- **The progress window.** The new `src/gui/dialogs/progress.rs` runs `make_in_steps` on a thread of its own, so the
  window no longer stops while the zip files are written, and shows an egui `Modal` over the report window: each line
  `Step::working`, with a spinner on the step under way, turned into its name and a green checkmark when done
  (235 to 242). It closes 1 second after the last checkmark. A step that fails shows a red cross, the error under the
  lines and a "Close" button; the error is no longer shown in the application's window.
- **The waits of a fetch.** `Stage` in `src/load.rs` has `Listing`, shown "Reading the match list...", and
  `ReadingStreak`, "Reading the win streak...", reported by `fetch` and `fetch_streak` before their first request
  and shown from the start by `fetching` in `profile.rs` (243, 244). The application's window shows a spinner beside
  each progress (245).
- **Tests.** 179, up from 170. New: Test 126, the match list's message; Test 135, the win streak's; Tests 171 to 177,
  in the new `tests/report/report_steps.rs`, a test target of its own, `report_steps`: the three lines, their order,
  and that each step is reported done when its work is. Tests 126 to 168 became 127 to 170 but 135, and the rules'
  tests 178 and 179.
- **Checked.** The 9 new tests failed first, against stubs. Tests 175 to 177 then failed again with the steps
  reported out of order on purpose, and passed with the order restored; as the tests' folders outlive a run, Tests 176
  and 177 look at the time a file was written, not only that it is there. All 179 tests passed, the 3 on real
  recordings included, and clippy. crapper: every changed function of the library at most 7; the new GUI functions,
  which no test runs, at most 2, the looks of the progress lines being kept in a table, `Look`. dryer: no duplicates.
  mutator on the changed files of the library: 81 killed, none survived, none uncovered.
  `bash .github/scripts/check-rules.sh` was run.
- **Documents.** `TESTS.md`: Tests 126, 135 and 171 to 177, and the numbers of the rest. `MAINTAINER.md`: the table of
  files, "How recordings are fetched" and "How a report is made". `TERMINOLOGY.md`: "report window", "report step" and
  "progress window". `DECISIONS.md`.

#### Not done

- The application was not tried by hand: the report window as a window of its own, its resizing without lag, the
  progress window and the spinners were not seen. The application running at the time held
  `target/debug/aoe2-rec-parser.exe`, so the tests were built in another folder.
- A report still being made when the report window is closed goes on, but its folder and the support form open only
  when the report window is opened again.
- "Reading the match list..." also stands while the player's name is read, before "Fetching 0/n".
- The window of its own shows in the taskbar as a second window.

#### Questions

1. **Questions 2 and 3 of 22:43:26.** The progress window closes by itself 1 second after the last checkmark, and a
   failed step shows its error in the progress window until closed. Proposal: kept so.
