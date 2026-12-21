# Development log, part 7

- [2026-12-20](#2026-12-20)

Part 7 of the development log. It follows [part 6](DEVLOG6.md) and goes on in [part 8](DEVLOG8.md). The
decisions made in the log are listed in [DECISIONS.md](../DECISIONS.md).

## 2026-12-20

### 13:12:12: old mutator results moved to deletion

#### What changed

- **Answers.** Of the question of 22:02:48, in
  [coverage build output moved to deletion](DEVLOG6.md#220248-coverage-build-output-moved-to-deletion): the old
  results of mutator are moved as well (1).
- **Moved.** `.metrics/mutate` is now in `deletion/mutator_results_2026-12-06/`. `.metrics/` keeps `crap.edn` and
  `dry.edn`.
- **Checked.** No test was run; Git ignores `.metrics/`, so no file that Git follows was moved.
- **Documents.** `DECISIONS.md`.

### 13:18:02: draft requirements for loading at startup, no folder "downloads" and a column "Match ID"

#### What changed

- **Drafts.** `documentation/draft_REQUIREMENTS.md` was made again, with drafts 609 to 626: the recordings of the
  savegame folder loaded when the application starts, with a checkbox "Open local recs on app startup" in the
  "Global" tab (609 to 615); no folder "downloads", so no "Previous downloads" in "Open" and no "Downloads" in
  "Save fetched recordings in", which starts as "Local" (616 to 622); a column "Match ID" (623 to 626).
- **Checked.** `check-rules.sh` passed. No code was changed and no test was run.

#### Not done

- Nothing of the drafts was built.

#### Questions

1. **The drafts.** Eleven questions stand at the end of `draft_REQUIREMENTS.md`: which recordings are loaded at
   startup, requests to ageofempires.com at startup, a missing savegame folder, the header of the checkbox, files
   already in "downloads", the reading of "Custom" and "Explore...", several savegame folders, and the heading,
   place, empty value and first showing of "Match ID".

### 13:20:49: draft requirements for a report without zip files

#### What changed

- **Drafts.** `documentation/draft_REQUIREMENTS.md` gained drafts 627 to 634: a checkbox "Skip compression when
  possible" in the report window, unticked at first, with which a report of 5 or fewer matches included holds
  the recordings themselves and no zip file.
- **Checked.** `check-rules.sh` passed. No code was changed and no test was run.

#### Not done

- Nothing of the drafts was built.

#### Questions

1. **The drafts.** Questions 12 to 16 at the end of `draft_REQUIREMENTS.md`: the sentence of "report.txt" that
   names the zip files, the progress line, whether the choice is kept between runs, a size limit for a recording
   on its own, and the names of the files.

### 13:38:47: draft requirements for one row a match, raw text from the menu and a waiting "Drop/Disconnect"

#### What changed

- **Drafts.** `documentation/draft_REQUIREMENTS.md`, found moved to `temp/`, was made again with drafts 635 to
  644: at most one row for a match (635 to 637), "Export raw text" in the menu of a recording (638 to 640), and
  a recording opened from disk shown before ageofempires.com has answered, with a spinner in "Drop/Disconnect"
  meanwhile (641 to 644).
- **Checked.** `check-rules.sh` passed. No code was changed and no test was run.

#### Not done

- Nothing of the drafts was built.

#### Questions

1. **The drafts.** Questions 1 to 10 at the end of `draft_REQUIREMENTS.md`: what makes two recordings the
   same match, which of them stays, whether it is told, the place of the menu item, and what "Winner", sorting,
   reports and exports do while an answer is awaited.

### 13:44:02: "Chat messages" tells a player without chat from chat left unticked

#### What changed

- **Why.** "Make report" for "Chat messages" showed "no chat messages ticked" also for a selected player who had
  sent no chat message at all, where nothing can be ticked.
- **The message.** `NoViolations` in `src/report/violations.rs` is now an enum of four cases, chosen by
  `NoViolations::of`. For "Chat messages" it is `Chat`, "no chat messages available for selected player",
  when `chat_log` gives no match for the selected player, and `TickedChat`, "no chat messages ticked"
  (Requirement 594), otherwise. The other two messages are as before.
- **Tests.** 521, up from 520: Test 519 checks the new message; the two rule tests are now 520 and 521.
- **Checked.** 517 tests passed and 4 were ignored; clippy gave no warning; `check-rules.sh` passed. Test 519
  was not seen to fail first, and the code was not broken on purpose.
- **Documents.** `TESTS.md`: Test 519, and the numbers of Tests 520 and 521. `DECISIONS.md`.

#### Not done

- The program was not tried by hand.
- No requirement names the new message; `REQUIREMENTS.md` was left as it is (Rule 2).

### 13:47:03: startup drafted to load the 100 newest recordings and to ask ageofempires.com nothing

#### What changed

- **Answers.** Of the questions of 13:18:02, kept in `documentation/draft_REQUIREMENTS_a.md`: startup loads the
  100 newest recordings (1), and sends no request by itself (2). Question 3 was found to need a requirement
  looked up, and was to be asked again so that it can be answered as it stands.
- **Drafts.** In `draft_REQUIREMENTS_a.md`, draft 609 now names the 100 newest recordings, and draft 645 was
  added: no request to ageofempires.com for a recording loaded at startup.
- **Questions rewritten.** Every question of that file now says what it means in full, without a requirement to
  look up. Two were added: by what "newest" is measured, and what "Drop/Disconnect" shows after startup.
- **Checked.** `check-rules.sh` passed. No code was changed and no test was run.

#### Not done

- Nothing of the drafts was built.

#### Questions

1. **The drafts.** The 16 questions at the end of `draft_REQUIREMENTS_a.md`.

### 13:57:43: the drafts on startup, the folder "downloads", "Match ID" and reports without zip files redrafted

#### What changed

- **Answers.** Of the 16 questions at the end of `documentation/draft_REQUIREMENTS_a.md`, questions 3 to 16 were
  answered: nothing is loaded and nothing is said when no savegame folder is found (3); the checkbox stands
  under a new header "Startup" at the top of the "Global" tab (4); nothing is moved out of the folder
  "downloads", and the application moves no file (5); "Custom" and "Explore..." both stay (6); with several
  accounts the first start asks which to use, by player name (7); the column is headed "Match ID" (8), stands
  left of "Date played" (9), shows "N/A" without a match ID (10) and is hidden at first, as "Game version" is
  to be (11); without zip files the report says "You can find their replay files as attachments." (12) and the
  progress line reads "Aggregating files of replays..." (13); the checkbox is kept between runs (14); a
  recording over 50 MB is zipped on its own, with a warning when the zip is still over 50 MB (15); recordings
  not zipped keep their file names (16). Questions 1 and 2 are still open.
- **Drafts.** `draft_REQUIREMENTS_a.md` was written anew as drafts 609 to 649, with the answers listed and 11
  questions. The drafts of `draft_REQUIREMENTS.md` were renumbered from 635 to 644 to 650 to 659, so that no
  number stands in both files.
- **Checked.** `check-rules.sh` failed on Rule 14 only: `documentation/` holds 8 files, as both draft files
  lie there. No code was changed and no test was run.
- **Documents.** The log has a new part, `DEVLOG7.md`, which holds 2026-12-20 whole; `DEVLOG6.md` had passed
  1000 lines. The links of `DECISIONS.md` to that day were mended.

#### Not done

- Nothing of the drafts was built.
- The two draft files were not merged; that is asked.

#### Questions

1. **The drafts.** The 11 questions at the end of `draft_REQUIREMENTS_a.md` and the 10 at the end of
   `draft_REQUIREMENTS.md`.
2. **Two draft files.** Should the drafts of `draft_REQUIREMENTS.md` be put into `draft_REQUIREMENTS_a.md`
   and the emptied file moved to `deletion/`, so that `documentation/` holds 7 files again?

### 14:01:41: duplicates drafted by date played and players, with a column "POV"

#### What changed

- **Answers.** Of the questions at the end of `documentation/draft_REQUIREMENTS.md`: a recording is a duplicate
  of another when both have the same date played and the same players (1); two players' recordings of one match
  get a column "POV" with the name of the player who saved the recording, and a checkbox "Allow duplicate
  matches in the table", unticked at first (2). Question 3, which of two duplicates stays, was found unclear
  and is asked again.
- **Drafts.** Drafts 650 to 652 were rewritten and drafts 660 to 663 added; the draft that told a match by its
  match ID was taken out. Every question of the file now says what it means in full.
- **Checked.** `check-rules.sh` failed on Rule 14 only, as before. No code was changed and no test was run.

#### Not done

- Nothing of the drafts was built.
- Whether a recording says which player saved it was not looked up in a sample; the code does not read it.

#### Questions

1. **The drafts.** The 13 questions at the end of `draft_REQUIREMENTS.md`, among them where "POV" comes from.

### 14:03:09: the questions of the draft keep their numbers

#### What changed

- **Why.** In the section before this one the open questions of `documentation/draft_REQUIREMENTS.md` were
  numbered anew from 1, so that the question asked as 3 stood as 1. That section's count of "13 questions" is
  corrected here.
- **Questions.** The questions have their first numbers again: 1 and 2 are marked answered, 3 to 10 are as
  first asked, and the five that came later are 11 to 15. A question keeps its number for good.
- **Checked.** `check-rules.sh` failed on Rule 14 only, as before.

### 14:13:19: the drafts in one file

#### What changed

- **Drafts.** Drafts 609 to 649 were put into `documentation/draft_REQUIREMENTS.md`, before drafts 650 to 663,
  with what was answered on them. No draft and no question was renumbered: the file has two lists of questions,
  "on drafts 609 to 649" (1 to 11) and "on drafts 650 to 663" (1 to 15).
- **Moved.** `draft_REQUIREMENTS_a.md` is now in `deletion/draft_merged_2026-12-20/`.
- **Answers.** Of the questions of the section "the drafts on startup, the folder "downloads", "Match ID" and
  reports without zip files redrafted": the two draft files are made one (2).
- **Checked.** `check-rules.sh` passed; `documentation/` holds 7 files again.

### 14:19:54: duplicates replaced, raw text only by right-click, and the winner by the recording first, drafted

#### What changed

- **Answers.** Of the questions on drafts 650 to 663 in `documentation/draft_REQUIREMENTS.md`: a recording
  opened takes the place of its duplicate in the table, and of two duplicates opened together one is dropped
  (3); nothing is said about a duplicate (4); a fetch downloads the match and the download takes the place of
  its duplicate (5); "Export raw text" leaves the "File" menu and stands only in the menu of a right-click (6);
  the winner comes from the recording first, and ageofempires.com is asked only when the recording holds none,
  apart from the loading, with a spinner meanwhile (7); a row with a spinner is sorted as "N/A" (8); reports and
  exports take a waiting recording as "N/A" (9). Question 10 was found unclear and is asked again under its
  number.
- **Drafts.** Drafts 655, 658 and 660 were reworded and drafts 664 to 676 added. Drafts 671 to 676 would replace
  the order decided on 2026-12-15, by which the result of ageofempires.com comes before the recording's.
- **Questions.** Questions 3 to 9 are marked answered under their numbers; questions 16 to 19 were added.
- **Checked.** `check-rules.sh` passed. No code was changed and no test was run.

#### Not done

- Nothing of the drafts was built.

#### Questions

1. **The drafts.** Questions 10 to 19 on drafts 650 to 676, and the 11 questions on drafts 609 to 649, at the
   end of `draft_REQUIREMENTS.md`.

### 14:23:19: no column "POV", and a fetched recording drafted to be shown at once

#### What changed

- **Answers.** Of the questions on drafts 650 to 676 in `documentation/draft_REQUIREMENTS.md`: a fetched
  recording gets its row as soon as it is downloaded, with a spinner under "Drop/Disconnect" (10); there will
  be no column "POV" (11), so question 12 fell away; while duplicates are allowed, every duplicate gets a row
  (13).
- **Drafts.** Drafts 662 and 663 were withdrawn, their numbers left unused, and draft 677 was added.
- **Checked.** `check-rules.sh` passed. No code was changed and no test was run.

#### Not done

- Nothing of the drafts was built.

#### Questions

1. **The drafts.** Questions 14 to 19 on drafts 650 to 677, and the 11 questions on drafts 609 to 649, at the
   end of `draft_REQUIREMENTS.md`.

### 14:24:28: the draft file tidied: drafts first, open questions last

#### What changed

- **Why.** Drafts 668 to 676 had been put among the questions of `documentation/draft_REQUIREMENTS.md` by
  mistake, and answered questions stood between the open ones.
- **Drafts.** All drafts now stand before the questions, each under the heading it belongs to. No draft was
  reworded or renumbered; 67 drafts stand there, 609 to 677 without 662 and 663.
- **Questions.** Only the open questions are left, under their first numbers: 1 to 11 on drafts 609 to 649, and
  14 to 19 on drafts 650 to 677. The lists of what was answered were taken out; the answers stand in the drafts
  and in the sections above.
- **Checked.** `check-rules.sh` passed.

### 14:29:58: the 100 played last, a button "Check for drops" and names by Steam ID, drafted

#### What changed

- **Answers.** Of the questions on drafts 609 to 649 in `documentation/draft_REQUIREMENTS.md`: the 100 newest
  recordings are the 100 played last (1); a button "Check for drops" asks ageofempires.com about each match in
  the table (2); the number that names an account's folder is its Steam ID, and the player name is fetched by
  it (3).
- **Drafts.** Draft 609 was reworded and drafts 678 to 680 added.
- **Questions.** Questions 1 to 3 were taken out as answered, and questions 12 to 17 added to that list.
- **Checked.** `check-rules.sh` passed. No code was changed and no test was run.

#### Not done

- Nothing of the drafts was built.
- No way is known to find the match ID of a recording that the game itself saved; it is asked as question 14.

#### Questions

1. **The drafts.** Questions 4 to 17 on drafts 609 to 649 and 678 to 680, and 14 to 19 on drafts 650 to 677.

### 14:30:30: the player name of an account drafted to come from aoe2companion.com

#### What changed

- **Answers.** Of the questions on drafts 609 to 649 and 678 to 680 in `documentation/draft_REQUIREMENTS.md`:
  the player name is fetched from aoe2companion.com, which finds a player by Steam ID (16).
- **Drafts.** Draft 678 names aoe2companion.com. Question 16 was taken out as answered.
- **Checked.** `check-rules.sh` passed. No code was changed and no test was run.

#### Not done

- Nothing of the drafts was built.
- The address and the form of the request to aoe2companion.com were not looked up.

### 14:32:18: the drafts checked against what was answered

#### What changed

- **Checked.** Each draft of `documentation/draft_REQUIREMENTS.md` was read against the wishes and answers
  given for it. No withdrawn draft was found left: no draft or question names a column "POV". No draft was
  found to say other than what was answered.
- **Gaps mended.** Drafts 681 to 685 were added: what "Outcome" and "Winner" show once ageofempires.com has
  answered, and that a spinner under "Winner" is sorted, reported and exported as "N/A", as was answered for
  "Drop/Disconnect".
- **What is replaced.** The note on which requirements the drafts would replace, lost when the file was tidied,
  was put back and widened: Requirements 105, 115, 122, 248, 249, 255, 521, 522 and 525 to 528.
- **Not answered, but drafted.** Three drafts hold a choice that was not said and is still asked: the checkbox
  "Allow duplicate matches in the table" stands in the "Table" tab (651), "Export raw text" stands last in the
  menu (654), and the warning of 50 MB is shown in the report window (649).
- `check-rules.sh` passed. No code was changed and no test was run.

### 14:44:59: three new sample recordings read: a disconnect, a quit in an unranked lobby game, a 4v4 ended by resignations

#### What was found

- **How it was looked.** A probe, now in `deletion/examples_probe_2026-12-20/`, parsed every recording in
  `temp/`, wrote its raw text outside the project, and searched the header and the body for a lobby name and a
  match ID. ageofempires.com was asked once, about match 528363364.
- **A team that lost a player to resignation gets no winner.** In `ranked_resignation.aoe2record`, a ranked 4v4,
  five players resigned: one of the one team at 00:14:45, then all four of the other team, the last at
  00:19:08. `winners` in `src/parse/players.rs` gives a winner only when exactly one team has no resigned
  player, so this recording has no recorded winner, though one team resigned whole.
- **A recording ends when the player who saved it resigns.** The last entry of that recording is the resignation
  of the player who saved it, followed by the postgame block. What the others did after is not in the file.
- **The postgame block is missing where the recording was cut off.** Of the 13 recordings in `temp/`, 9 end
  with a postgame block. The 4 without are `confirmed_disconnect`, `261217a` (the game closed without
  resigning), `sample` and `test_261209` (length 00:00:00). None of the 4 holds a resignation. The block
  holds leaderboard ratings; no winner was found in it.
- **The lobby name stands in the header.** In `261217a` the text "lobby name" stands at byte 2194 of the
  inflated header, after 16 bytes that look like an identifier and the bytes `60 0a` with a length of two
  bytes.
- **No match ID in the file.** The number 528363364 stands nowhere in `261217a`, neither as text nor as a
  number of four bytes, in the header or the body.
- **ageofempires.com answers HTTP 204 for the unranked lobby game.** Match 528363364 was unranked, against an
  AI, and ended by closing the game. The answer was HTTP 204 with no content, as for a disconnect.

#### Not done

- Nothing was changed in the code, the tests or the requirements.
- `confirmed_disconnect` and `ranked_resignation` could not be asked about: their match IDs are not known.
- The empty folder `examples/`, made for the probe, was removed again after the probe was moved out.

#### Questions

1. **The winner of a team game.** Should the team win in which not every player resigned, when every other team
   resigned whole? Now a team that lost one player to a resignation can never be the recorded winner.
2. **HTTP 204 for an unranked game.** The sample was at once unranked, against an AI and closed without
   resigning, so it does not tell which of these gave HTTP 204. Should an unranked match with HTTP 204 still be
   shown as "Yes" under "Drop/Disconnect"?
3. **The match IDs.** What are the match IDs of `confirmed_disconnect` and `ranked_resignation`? With them
   ageofempires.com can be asked about a known disconnect and a team game.
4. **Who was disconnected.** In `confirmed_disconnect`, was it the player who saved the recording or the
   opponent? It decides what the missing postgame block means.

### 16:30:11: the winner of a team game drafted; a known disconnect and a team game asked about

#### What changed

- **Answers.** Of the questions of 14:44:59, in
  [three new sample recordings read](#144459-three-new-sample-recordings-read-a-disconnect-a-quit-in-an-unranked-lobby-game-a-4v4-ended-by-resignations):
  the team in which not every player resigned wins when every other team resigned whole (1); an unranked match
  answered with HTTP 204 stays "Yes" under "Drop/Disconnect" (2); the match IDs are 514511878 for
  `confirmed_disconnect` and 529016672 for `ranked_resignation` (3); the recording `confirmed_disconnect` was
  saved by neither player, and the disconnected player is player 2 (4).
- **Draft 686.** `draft_REQUIREMENTS.md` has a new section, "The winner of a team game", with one draft: when
  every player of every team but one has resigned, that one team is the winner the recording holds. It is not
  built.
- **A known disconnect gives HTTP 204.** ageofempires.com was asked once about match 514511878: HTTP 204 with no
  content. It is the first match of which it is known that a player was disconnected, and it agrees with
  Requirement 566.
- **A team game gives a result for each of eight players.** ageofempires.com was asked once about match
  529016672: HTTP 200, with a list of eight players. The four of the team that resigned whole have "Loss", the
  four of the other team "Win", the one who resigned at 00:14:45 too. This agrees with draft 686, and with
  `decide` in `src/parse/players.rs`, which gives every player of the winning team "Won".
- **A recording saved by neither player lacks the postgame block too.** `confirmed_disconnect` has none, and
  holds no resignation, though the one who saved it was not disconnected.
- **Documents.** `draft_REQUIREMENTS.md`: draft 686. `DECISIONS.md`.

#### Not done

- Draft 686 is not built: `winners` in `src/parse/players.rs` is as it was.
- Nothing was changed for answer 2: the program already shows "Yes" for HTTP 204, ranked or not.
- The program was not run on `ranked_resignation` under its match ID. It was only seen that the eight `userId`
  of the answer, by which `decide_by_site` finds the players, are the eight profile IDs of the recording.

### 17:01:19: six of the twelve new features built; the rest waits for disk space

#### What changed

- **Why.** Requirements 609 to 686 stand in `REQUIREMENTS.md`. They were built one feature at a time, the smallest
  first. Six features are built; six are not, see Not done.
- **Answers.** The drafts were adopted as Requirements 609 to 686, so the open questions on them were settled by
  the readings below, each again a question where it is a choice.
- **The winner of a team game (Requirement 686).** `winners` in `src/parse/players.rs` gives the win to the one
  team with no resignation, as before, or else to the one team of which not every player resigned.
- **"Match ID" (Requirements 631 to 636).** `Column::MatchId` stands first in `Column::ALL`, before "Date played".
  Its value is `Recording::match_id`, a new field that `load_held` reads from the file name. `Options::default`
  hides "Match ID" and "Game version". The CSV of "Export recordings" has the column too.
- **"Export raw text" (Requirements 653 to 655, 667).** The item left `FILE_ITEMS` of `window.rs` and is the last
  item of `row_menu.rs`. `list.rs` reports it as `Choice::ExportRaw` with the row, and `Collection::raw_export`
  takes that row.
- **No folder "downloads" (Requirements 623 to 630).** `SaveIn` lost `Downloads`; `Local` is the default and a
  saved "Downloads" is read as `Local`. "Open" offers "Local" and "Explore..."; `loader::downloads` is gone, and
  with it the only place that made the folder. Nothing in the code moved a file before, and nothing does now.
- **Duplicates (Requirements 650 to 652, 660, 661, 664 to 666).** `Recording::duplicates` and `Collection::single`
  in `src/load.rs`; `Collection::place` puts a recording in the place of its duplicate, for files opened and for
  recordings fetched alike. The "Table" tab has the checkbox, kept in `Options::duplicates`.
- **"Skip compression when possible" (Requirements 637 to 649).** `Packing`, `pack`, `loose` and `deflated_zip` in
  `src/report/writing.rs`; `found` in `text.rs`; `Step::name_for`; the checkbox in `report.rs`, kept in
  `Options::skip_compression`. `make_in_steps` takes whether compression is skipped and tells the `Packing` with
  each step. The zip writer's checksum now uses a table, some eight times quicker.
- **Options.** `Options` has a `Default` written out, and four new fields: `duplicates`, `skip_compression`, and
  `startup` and `account` for features not built yet. `Window::with` makes a window with given options.
- **Tests.** 549, up from 521. New: Tests 520 to 547. Changed in place for the requirements that replaced theirs:
  Tests 15, 96, 115, 118, 234, 245, 290, 296, 331, 440 to 443. The two rule tests are now Tests 548 and 549. The
  window driver allows duplicates unless given other options, as most tests drop recordings of one date played.
- **Checked.** After the first five features every test passed. After "Skip compression when possible" its own 12
  tests passed and every test file compiled; the whole suite was then not run again, as the disk was full. Test
  520 was seen to fail first, with "N/A" for "Team 1". No other new test was seen to fail first, and no code was
  broken on purpose. `check-rules.sh` passed. clippy was not run.
- **Documents.** `TESTS.md`: the tests above. `MAINTAINER.md`: the table of files, the winner, the columns,
  duplicates, where fetched recordings are saved, reports without compression, the raw text, the tests.
  `TERMINOLOGY.md`: "recorded winner" changed; "duplicate" and "match ID" added. `DECISIONS.md`.
- **Build.** `Cargo.toml` builds `miniz_oxide` optimised in test builds too; the two tests that compress 50 MB
  took 14 seconds without it and 3.5 with it.

#### How the requirements were read

- **One resignation in a team game.** Requirement 686 says who wins once every other team resigned whole. It was
  not read as taking the win away where one player of a team resigned and nobody else: Test 75 still holds.
- **Requirement 379 against 635 and 636.** Every checkbox of "Table" was ticked at first; two are now unticked. The
  newer requirements were followed, and Test 296 now tests Requirement 636.
- **Saved settings.** "Hidden when no setting has been saved" was read by the letter: where options were saved
  before, "Match ID" is shown and "Game version" stays as it was.
- **No date played.** Two recordings whose date played is not known are never duplicates of each other.
- **The zip file of one large recording** is named as the recording with `.zip` after it, and is compressed, as
  the other zip files of a report are not.
- **A report with loose files and one such zip file** still says "You can find their replay files as attachments."
- **"Custom" without zip files.** Its sentence "The following concerned matches are attached in ..." is the
  sentence that names the zip files, so it is replaced by "You can find their replay files as attachments."
- **What "Make report" removes.** Every recording, and every zip file of one recording, in the report's folder,
  save a file the report itself reads from.
- **Requirements 629 and 630** have no test: nothing in the code makes the folder or moves a file, and a test
  could only search the code for that.
- **Requirements 637 and 640,** the checkbox of the report window and its tooltip, have no test: the report
  window opens only by a click that looks up a Steam ID on the network.

#### Not done

- **Not built:** recordings loaded at startup (Requirements 609 to 618), "Check for drops" (679, 680), several
  accounts (619 to 622, 678), "Drop/Disconnect" asked for after loading with a spinner (656 to 659, 668 to 670,
  677), and the winner by the recording first (671 to 676, 681 to 685).
- **The disk is full.** The build folder `target/` grew to 18 GB and the disk had 115 MB left, so nothing more
  could be compiled. Some 9 GB wait in `deletion/`.
- crapper, dryer and mutator were not run: there is no room for a coverage build.
- The address by which aoe2companion.com gives a player name for a Steam ID was found, for the feature not built:
  `https://data.aoe2companion.com/api/profiles?steam_id=` and the Steam ID, whose answer holds `profiles` with a
  `name`.

#### Questions

1. **Disk space.** `deletion/` (9 GB) and `target/` (18 GB, rebuilt by Cargo when missing) can both be deleted.
   Without that the rest cannot be built.
2. **One resignation in a team game.** In a 2v2 where one player resigned and nobody else did, the other team is
   shown as the winner, as before. Should it stay so, or should there be no winner until a team resigned whole?
   Proposal: no winner, as a recording ends when the player who saved it resigns, and the match may go on.
3. **"Custom" without zip files.** Is "You can find their replay files as attachments." right in place of "The
   following concerned matches are attached in replay_files.zip."?
4. **Saved settings.** Should "Match ID" also be hidden for a user who saved options before, and "Game version"
   be hidden for them once? Now only a user with no saved options has the two hidden.

### 17:27:04: the other six features built: startup, accounts, "Check for drops", asking after loading, the winner

#### What changed

- **Why.** The disk was freed, so what
  [was left at 17:01:19](#170119-six-of-the-twelve-new-features-built-the-rest-waits-for-disk-space) could be
  built. Every requirement from 609 to 686 is now built.
- **Asking after loading (Requirements 656 to 659, 668 to 670, 677).** `Query`, `Verdict`, `Held::await_site`,
  `Recording::answer`, `Collection::due`, `answered` and `check_drops` in `src/fetch/results/match_result.rs`; the
  new `src/fetch/results/site_asker.rs` with `Asker`, a thread that asks one match after another.
  `Recording::awaited` is new. `loader.rs` no longer asks while parsing, and `keep` in `fetching.rs` no longer asks
  while fetching: both only mark the recording as awaited. `list.rs` draws a spinner where `Column::awaits` says so.
- **The winner by the recording first (Requirements 671 to 676, 681 to 685).** `Recording::answer` gives the site
  results as outcomes only where the recording holds no winner, and then makes the players who won the
  `recorded_winner`. `detail.rs` draws a spinner for "Winner" meanwhile. `decide_by_site` is gone.
- **"Check for drops" (Requirements 679, 680).** A button after "Filter" in `window.rs`.
- **Startup (Requirements 609 to 618).** `played_last`, which reads only the header of each file for its date
  played, in `src/load.rs`; `loader::startup`; the header "Startup" and its checkbox in `options.rs`.
- **Accounts (Requirements 619 to 622, 678).** `accounts` and `savegame_of` in `src/load.rs`, `account_name` in
  `src/fetch/steam.rs`, and the new `src/gui/starting/startup.rs` with the question. `SaveIn::folder` now takes
  the savegame folder, and "Local" of "Open" asks `savegame_of`.
- **Tests.** 581, up from 549. New: Tests 548 to 579. Changed in place: Tests 481, 483 and 484, whose requirements
  were replaced. The two rule tests are now Tests 580 and 581.
- **Checked.** All 581 tests: 577 passed and 4, which need real recordings, were left out as before. clippy gave
  no warning, dryer found no duplicate, `check-rules.sh` passed. Four behaviours were broken on purpose, each
  undone after: outcomes of the site given though the recording holds a winner, and Test 484 failed; a recording
  loaded at startup marked as awaited, and Test 574 failed; duplicates never replaced, and Tests 527, 529 and 531
  failed; the spinner not drawn, and no test failed, so Test 549 was changed to read the drawn window, after which
  it failed.
- **Documents.** `TESTS.md`. `MAINTAINER.md`: the table of files, the diagram, how the winner and
  "Drop/Disconnect" are asked for, the new chapter "What happens at startup", the tests. `TERMINOLOGY.md`:
  "winner", "awaited" and "account" added, "site result" changed. `DECISIONS.md`.

#### How the requirements were read

- **The 100 played last** are picked by the date played inside each file, as was answered.
- **"Check for drops"** stands after "Filter". It asks only about recordings with a match ID and a profile ID; the
  same answer gives the winner where the recording holds none.
- **A winner of the site counts as the winner everywhere:** "Winner", "Outcome" and the win rate. Tests 483 and
  484, which tested the opposite, now test Requirements 676 and 671.
- **Requests after loading are not paced.** They leave the fetch's own waiting and retrying; an answer of HTTP 429
  shows as "N/A".
- **The question of which account** cannot be closed without a choice. It is asked when no account is saved and
  more than one is found, also while "Open local recs on app startup" is unticked. An account whose name cannot be
  fetched is shown by its Steam ID.
- **The chosen account** also decides "Local" of "Open" and of "Save fetched recordings in". With one account, or
  none chosen, the savegame folder with the newest file is used, as before.
- **No setting changes the account later.**
- **Unticking "Allow duplicate matches in the table"** leaves the duplicates already held.
- **Of two duplicates opened together** the one opened last is kept.
- **Requirements 673 and 656** are tested as one: a recording is shown before any answer.

#### Not done

- crapper and mutator were not run: a coverage build needs some 9 GB, and 3.4 GB were free.
- The program itself was not started; the account question, the spinners and the startup were only drawn by the
  window driver.
- The spinners of "Outcome" and "Winner" are tested by what decides them, not by the drawn window.
- Tests 572 and 573 would also pass if startup did nothing.
- `window.rs` has 389 lines of code, of the 400 allowed.

#### Questions

1. **One resignation in a team game.** Still open from 17:01:19: should a 2v2 in which one player resigned and
   nobody else did show the other team as winner, as now, or no winner?
2. **"Custom" without zip files.** Still open from 17:01:19: is "You can find their replay files as attachments."
   right there?
3. **Saved settings.** Still open from 17:01:19: should "Match ID" and "Game version" be hidden once for a user
   with saved options too?
4. **Changing the account.** Should the Options window have a setting for the account, for a user who chose the
   wrong one?
5. **The win rate.** A winner known only from ageofempires.com now counts in the win rate. Is that right?

### 17:42:04: events in the chat and a raw text without syncs and view locks drafted

#### What changed

- **Drafts 687 to 695.** `draft_REQUIREMENTS.md` was made anew, as the earlier drafts were adopted. Drafts 687 to
  693: the chat of the detail pane shows an event when a player advanced to a new age and when a player resigned.
  Drafts 694 and 695: the raw text has no line for a sync or a view lock; they would replace Requirements 535,
  537, 543 and 545. Nothing was built.
- **What the recordings hold.** An advance is a chat operation with `<player_id,` in its text, which is not shown
  now; in the 13 sample recordings it is the only such notice, 53 times in English and 8 in Chinese. A
  resignation is an action, kind 11, and no chat operation.
- **Documents.** `draft_REQUIREMENTS.md`.

#### Questions

1. **How an event reads.** `[00:14:58] Bob advanced to the Castle Age.` and `[00:19:08] Bob resigned.` are
   proposed.
2. **The language of an advance.** As the recording holds it, or always in English?
3. **Events and "Has chats".** Proposal: events do not make "Has chats" "Yes".
4. **Events in the "Chat messages" report.** Proposal: not listed there.
5. **How an event looks.** Proposal: grey.
6. **Other events.** Should any other be shown, such as a winning cheat code typed?

### 18:00:27: "Skip compression when possible" stands at the top right of the report window

#### What changed

- **Why.** The checkbox stood between the last choice and "Make report", as if it were one of the choices.
- **The checkbox.** `contents` in `src/gui/dialogs/report.rs` draws it on the row of the first choice, "Elo
  deflation", against the right edge of the window. Its label and tooltip are as before.
- **Tests.** 581, unchanged. No test covers the place: the report window opens only by a click that looks up a
  Steam ID on the network.
- **Checked.** All tests passed, clippy gave no warning and `check-rules.sh` passed. The window was not looked at.

### 18:13:32: the wording, language and colour of events drafted

#### What changed

- **Answers.** Of the questions of 17:42:04, in
  [events in the chat and a raw text without syncs and view locks drafted](#174204-events-in-the-chat-and-a-raw-text-without-syncs-and-view-locks-drafted):
  the proposed wording stands (1); an advance is always written in English (2); events do not make "Has chats"
  "Yes" (3); events are not listed in the report window (4); an event is not grey: its text after the time is in
  the player's colour, and the name of a chat message's sender is in the sender's colour (5); no other event is
  shown (6).
- **Drafts 696 to 705** in `draft_REQUIREMENTS.md` hold these answers. Draft 700 names the age by counting from
  the starting age, so that a notice in any language can be written in English. Nothing was built.
- **Documents.** `draft_REQUIREMENTS.md`, `DECISIONS.md`.

#### Questions

7. **The player a chat message was sent to.** Should that name be in its player's colour too? Proposal: yes.
8. **A player with no known colour.** Proposal: the colour of other text.
9. **Colours that are hard to read.** The exact colours of the swatches, or lighter ones where needed? Proposal:
   the exact colours.

### 18:20:38: the colour of names in the chat drafted to the end

#### What changed

- **Answers.** Of the questions of 18:13:32, in
  [the wording, language and colour of events drafted](#181332-the-wording-language-and-colour-of-events-drafted):
  the name of the player a chat message was sent to is in that player's colour too (7); a player always has a
  colour, so nothing is drafted for a player without one (8); the exact colours of the swatches are used (9).
- **Drafts 706 and 707** in `draft_REQUIREMENTS.md`. No question on the drafts is open. Nothing was built.
- **Documents.** `draft_REQUIREMENTS.md`, `DECISIONS.md`.

#### Not done

- `Player::colour` in `src/lib.rs` can still be without a value, for a colour number the names table does not
  know. It was not changed.

### 18:31:21: the fifth colour is named Cyan, and the swatches are the pictures of `assets/ui/colours/`

#### What changed

- **Why.** The fifth player colour was named "Teal"; the game names it Cyan. The swatch of the player table was
  a square filled by the program, and pictures of the eight colours now lie in `assets/ui/colours/`.
- **The name.** `COLOURS` in `src/names/tables.rs` has "Cyan" for "Teal". The name shows in the player table and
  in "Export players".
- **The swatch.** `Icon::of_colour` in `src/table/pictures.rs` finds the picture by the colour's name, as
  `5_cyan.png` for "Cyan"; the eight pictures are built into the program. `swatch` in `src/gui/detail.rs` draws
  the picture, as high as a line of text, with the colour's name as its tooltip.
- **Tests.** 583, up from 581. Test 580 is new: the fifth colour is named Cyan. Test 581 is new: each of the eight
  colours has its picture. The two rule tests are now Tests 582 and 583.
- **Checked.** Test 580 failed with "Teal" before the name was changed. All 583 tests: 579 passed and 4, which
  need real recordings, were left out as before. clippy gave no warning and `check-rules.sh` passed.
- **Documents.** `TESTS.md`: Tests 580 to 583. `MAINTAINER.md`: where the pictures of the colours are found.

#### Not done

- The window was not looked at, so how the pictures look in the player table was not seen.
- Test 581 was not seen to fail.
- The colours of names and events in the chat, drafts 703 to 707, are not built. Draft 707 says the colour of
  the swatch; a picture has no single colour, so the colour of `COLOURS` would be used there.

### 18:41:10: a player colour is the one colour of `player_colours.csv`

#### What changed

- **Answers.** Of the question asked with 18:31:21, which colour the chat is to use now that a swatch is a
  picture: a player colour is one colour only, and `assets/ui/colours/player_colours.csv` says which.
- **The colours.** `COLOURS` in `src/names/tables.rs` holds the eight values of the file: 3E58F6, FB0000, 00FB00,
  FDFD00, 00FCFD, FC56B1, 787878 and FC9500. Before, it held other values, such as 0000FF for blue. Nothing drawn
  uses them yet; the chat of drafts 703 to 707 will.
- **Draft 707** now names the file in place of the swatch. Nothing of the drafts was built.
- **Tests.** 583, unchanged. Test 51 now expects blue to be 3E58F6.
- **Checked.** All tests were run, and `check-rules.sh`.
- **Documents.** `TESTS.md`: Test 51. `MAINTAINER.md`: where the colours are. `TERMINOLOGY.md`: "player colour".
  `draft_REQUIREMENTS.md`. `DECISIONS.md`.

#### Not done

- The values stand in two places, the file and `COLOURS`; the program does not read the file.

### 19:02:50: the chat shows advances and resignations, in the players' colours; the raw text has no sync or view lock lines

#### What changed

- **Why.** Requirements 687 to 707 were added.
- **Events (Requirements 687 to 693, 696 to 700).** `Recording::events` is new, a list of `Event`, each an
  advance or a resignation with its in-game time and player, in the new `src/events.rs`. `events` in
  `src/parse/chat.rs` makes them: a resignation from each resign action, whose time `body.rs` now keeps; an
  advance from each notice of the game, a chat operation holding `<player_id,`. The text of a notice is not
  read: a player's first notice is the advance to the age after the starting age, and so on, so the event is in
  English whatever the language of the notice.
- **Apart from chat messages (Requirements 701, 702).** Events are not in `Recording::chat`, so "Has chats" and
  the chat messages of the report window are as before.
- **Colours (Requirements 703 to 707).** `Recording::chat_lines` gives each line of the chat as spans of text,
  each with a player colour or none: an event's text after the time, the sender of a chat message, and the player
  a message was sent to. `chat` in `src/gui/detail.rs` draws a line as one label of several colours.
- **Raw text (Requirements 694, 695).** `line` in `src/raw/listing.rs` gives no line for a sync or a view lock;
  syncs still move the game time. `Operation::Sync` and `Operation::ViewLock` no longer carry bytes nothing reads.
- **Tests.** 597, up from 583. New: Tests 582 to 595, in `tests/events/chat_events.rs`. Changed in place: Tests
  450, 451, 452, 458 and 460 of the raw text, of which 458 and 460 tested the lines that are gone. The two rule
  tests are now Tests 596 and 597. Test 594 reads `player_colours.csv` and so fails when `COLOURS` differs from
  it.
- **Checked.** All 597 tests: 593 passed and 4, which need real recordings, were left out as before. clippy gave
  no warning after one was mended, dryer found no duplicate, `check-rules.sh` passed. Nine pieces of the new
  code were broken on purpose, each undone after: events left out of the lines; no colour for a name; the lines
  not ordered (Test 584 failed); every advance counted as the first (586); the starting age not heeded (587);
  the detail pane drawing no lines (595); the name a message was sent to not coloured (593); a line written for
  a sync (458) and for a view lock (460). Each was noticed.
- **Where the file lies.** `events.rs` was moved to the new folder `src/chat/`, as `src/` may hold 7 files
  (Rule 14).
- **Documents.** `TESTS.md`. `MAINTAINER.md`: the new chapter "The chat of the detail pane", the table of files,
  the layout of a chat operation, the raw text, the tests. `TERMINOLOGY.md`: "advance" and "event" added, "raw
  text" changed. `DECISIONS.md`.

#### How the requirements were read

- **Every notice of the game is taken as an advance.** The 13 sample recordings hold no other notice. Another
  kind of notice, if the game writes one, would be shown as an advance.
- **A notice counts as chat does:** not at in-game time 0 and not with an empty `messageAGP`. One sample holds
  such a notice at 00:00:00, of an advance that the same recording gives again later.
- **With an unknown starting age no advance is shown,** and none past the Imperial Age.
- **A player is found by name** for the colour, so two players of one name get the colour of the first.
- **Of an event and a chat message of one in-game time** the chat message stands first.
- **Requirements 535, 537, 543 and 545 still stand in `REQUIREMENTS.md`** and say that a sync and a view lock
  have lines. Requirements 694 and 695, the newer, were followed.

#### Not done

- The tests were written together with the code, not before it; the breaking on purpose stands in for that.
- crapper with coverage and mutator were not run. 59 GB were free, but mutator filled the disk once before.
  crapper without coverage gives no function of the changed files a complexity over 6.
- The window was not looked at, so the colours were not seen. Blue, 3E58F6, may be dim on the dark window.

#### Questions

1. **Requirements 535, 537, 543 and 545.** Should they be struck or reworded, now that the raw text has no line
   for a sync or a view lock?
2. **An unknown starting age.** Should advances then be counted from the Dark Age instead of left out?

### 20:18:25: the skill `shift-left` has its instructions

#### What changed

- **Why.** `.claude/skills/shift-left/SKILL.md` held only its description: a correction ordered more than once is
  to be made unnecessary by a rule, an automatic check or another device.
- **The instructions.** Four steps: name the mistake as something that can be checked and find why it came back;
  choose the strongest device that can catch it, from making it impossible, over a check that runs by itself, a
  step in a procedure and a standing instruction, down to a memory; build it and see it catch the mistake made on
  purpose; record and report. `RULES.md` is still changed only when asked: the skill proposes a rule's text.
- **`AGENTS.md`.** The table of procedures has a row for `shift-left`.
- **Checked.** `check-rules.sh` was run. The skill was not tried on a mistake.

### 22:41:35: the tests are pruned to those that catch a fault no other test catches

#### What changed

- **Why.** The tests were to be cut to the smallest set that notices every fault the whole set notices, by the
  procedure `prune-tests`.
- **The kill matrix.** No tool at hand gives every test that notices a fault: mutator stops at the first and
  builds the project anew for each fault. So a tool was written, outside the project, that puts every fault into
  one copy of `src/` behind a switch: 2,852 faults, each a changed comparison, `&&` or `||`, `+` or `-`, a dropped
  `!`, a changed number, text or truth value, a dropped statement, an emptied `format!`, a negated `matches!` or
  condition, or one changed value of a constant table. Each test was run alone to learn which faults it reaches;
  then each fault was run against every test that reaches it, and the kills were run a second time.
- **What it found.** 2,594 faults are reached by some test and 1,333 are noticed in both runs. One kill differed
  between the runs and was dropped; 439 pairs of fault and test ended in a timeout and were not counted. A test
  failing by a panic inside `src/` was counted as noticing, to stay on the safe side.
- **The choice.** Of the 591 tests that ran, 194 are the only one to notice at least one fault, and 47 more were
  needed to cover the rest, cheapest first: 241. 37 notice none of these faults, as they check what the tool does
  not change, such as web addresses, saved settings and limits; they were kept as out of scope. 313 were
  redundant.
- **Tests.** 284, down from 597: the 313 redundant tests were removed, with 35 helpers, one shared helper and
  the imports that only they used. The tests left were renumbered 1 to 284, in the old order; the rule tests are
  Tests 283 and 284. No test file lost all its tests.
- **Checked.** Each of the 278 tests left that run was run alone and passed. Each of the 1,333 faults was run
  again against the tests left, and each is still noticed. The constant "N/A", which the tool could not switch,
  was emptied by hand: 3 tests failed; it was put back. The whole suite passed three times running, 280 passed
  and 4 left out as before, in 8.5 to 8.9 seconds of test time. clippy gave no warning and `check-rules.sh`
  passed.
- **Before and after.** Tests that run: 591 and 278. Their time, each run alone and summed: 76.8 and 42.9
  seconds. Faults noticed, of the same 2,852: 1,333 and 1,333.
- **Documents.** `TESTS.md`: 284 entries, renumbered. `MAINTAINER.md`: the tests chapter says how the tests were
  chosen. `DECISIONS.md`: the three numbers of tests it names. `AGENTS.md` was not changed.
- **Where the rest is.** The test files, `TESTS.md` and `Cargo.toml` as they were, the list of every test kept
  with a fault only it notices, of the tests removed, and of the faults nothing notices, and the tool with its
  results, are in `deletion/pruned-tests-2026-12-20/`. The copy of the project the tool worked in, 26 GB, is in
  `deletion/prune-scratch-2026-12-20/`.

#### Obstacles met, and how they were solved

- **The altered program opened windows.** Some faults made the program really start File Explorer, and it may
  have opened the support page in the browser and sent requests to the real sites. The run was stopped; in the
  copy, starting a program, a file dialog and any address but this machine's own were made impossible, and the
  run went on at low priority.
- **Constants of one name.** Constants in different places share names, as `COLOURS`; the tool at first left out
  eight tables for that. It was mended before the matrix that was used.

#### Not done

- The cut is to under a half, not to a tenth. 194 tests are each the only one to notice some fault. The slow ones
  among them: the tests of a recording over 50 MB and of zip files, 3.6 to 5.8 seconds each, and two tests of the
  limit of 500 recordings, 1.7 seconds each.
- 1,261 faults are noticed by no test, and 258 are reached by none. 772 of the first are values of tables: 380
  map names, 104 taunts, 81 kinds of action, 59 civilisations. No test was written for them.
- The order of the tests could not be shuffled: the test runner of stable Rust has no such choice.
- Many requirements now have no test of their own. Rules 4, 5 and 25 are kept; whether the rules want a test for
  each requirement is not said by them.
- The 4 tests of real recordings and the 2 rule tests were not in the matrix and were kept.

#### Questions

1. **A test for each requirement.** Is it right that a requirement whose fault another test would notice has no
   test of its own?
2. **The faults nothing notices.** Should tests be written for the 489 that are not table values, listed in
   `deletion/pruned-tests-2026-12-20/kill-matrix-report.md`?
