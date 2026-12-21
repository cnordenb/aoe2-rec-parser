# Decisions

- [Rules, and how they are read](#rules-and-how-they-are-read)
- [Requirements, and how they are read](#requirements-and-how-they-are-read)
- [Fetching](#fetching)
- [Code and files](#code-and-files)
- [Tests](#tests)
- [Documents](#documents)

The decisions recorded in the development log in [DEVLOG/](DEVLOG/DEVLOG1.md), by subject (Rule 23). Each ends with the
day it was made, and the time where the log has one, as a link to its entry in the log. Where a later decision replaced
an earlier one, the earlier one is named after it, with its own link.

## Rules, and how they are read

- **Requirements stand in the order of their numbers, without categories and headings** (Rule 31). A new
  requirement goes last, whatever its subject. Replaced: headings kept where the order allows it.
  [2026-12-21 16:01:47](DEVLOG/DEVLOG8.md#160147-rule-31-requirements-in-the-order-of-their-numbers)
  [2026-12-21 16:05:04](DEVLOG/DEVLOG8.md#160504-every-requirement-in-the-draft-file-in-order-without-headings)
- **The draft file holds requirements only.** No title, heading, note or question; those stand in the log.
  [2026-12-21 16:05:55](DEVLOG/DEVLOG8.md#160555-the-draft-file-holds-requirements-only-0-to-745-with-no-number-missing)
- **A draft that only changes a standing requirement is written into that requirement.** Requirements 263 and 323
  carry the new labels of the two checkboxes; 708 and 719, which only gave them, are rescinded.
  [2026-12-21 17:03:15](DEVLOG/DEVLOG8.md#170315-every-requirement-of-the-draft-file-read-against-requirements-696-to-745)

## Requirements, and how they are read

- **No feature without its requirements.** A feature asked for that no requirement covers is researched and its
  requirements drafted in `documentation/draft_REQUIREMENTS.md`, but it is not built until they are in
  `REQUIREMENTS.md` (Rules 1 and 25).
  [2026-12-06 11:37:26](DEVLOG/DEVLOG1.md#113726-a-way-found-to-fetch-a-profile-ids-latest-50-matches-and-its-requirements-drafted)

- **Requirements drafted beside REQUIREMENTS.md.** The draft is `documentation/draft_REQUIREMENTS.md`, to be copied
  into `REQUIREMENTS.md`, which only the chief developer may change (Rule 2).
  [2026-12-06 00:03:51](DEVLOG/DEVLOG1.md#000351-the-project-set-up-and-its-requirements-drafted)
- **Scope.** Windows only, English only. Recordings of every patch of AoE2:DE are read, from save version 12.97,
  the first of the game. Requirement 0 says what is required, not what is not; a requirement of its own for the
  older recordings is drafted as 367.
  [2026-12-06 00:03:51](DEVLOG/DEVLOG1.md#000351-the-project-set-up-and-its-requirements-drafted)
  [2026-12-12 16:14:43](DEVLOG/DEVLOG5.md#161443-recordings-of-older-save-versions-are-read)
  [2026-12-12 16:23:20](DEVLOG/DEVLOG5.md#162320-recordings-older-than-2616-are-read-and-three-more-drafts)
- **Recordings.** Opened by drag and drop, by an "Open" item with the Windows file dialog, or by Ctrl+O. At most 50
  are held, and with more, the first 50 load and the skipped files are named. A drop either replaces the recordings
  held or adds to them, as an option sets; the default is replace. Valid files load and invalid ones are listed with
  their errors. When nothing loads, the recordings held before stay.
  [2026-12-06 00:03:51](DEVLOG/DEVLOG1.md#000351-the-project-set-up-and-its-requirements-drafted)
- **Layout.** A menu bar has "File" (Open, Export recordings, Export players, Clear, Exit) and "Options". At the left
  is the averages panel, shown with two or more recordings, above the recording list, with the detail pane at the
  right. The window title is "AoE2 Rec Parser", the colours follow Windows' light or dark setting, and the window's
  size, its position and the options are kept in a file under `%APPDATA%oe2-rec-parser`.
  [2026-12-06 00:03:51](DEVLOG/DEVLOG1.md#000351-the-project-set-up-and-its-requirements-drafted)
- **Recording list.** Sortable columns: Date played, Map, Length, Team format, Game type, Ranked, Drop/Disconnect.
  Each row has a "Remove" button.
  [2026-12-06 00:03:51](DEVLOG/DEVLOG1.md#000351-the-project-set-up-and-its-requirements-drafted)
- **Match data.** The date played is taken from the recording and shown in UTC as `YYYY-MM-DD hh:mm:ss UTC`. The length
  is in-game time, as `hh:mm:ss`. Map, game type, team format and ranked are always shown. The other settings are
  shown for unranked games only, with the speed as a number such as 1.7x.
  [2026-12-06 00:03:51](DEVLOG/DEVLOG1.md#000351-the-project-set-up-and-its-requirements-drafted)
- **Players.** A table grouped by team, with colour (swatch and name), name, civilization, rating, profile ID, APM and
  outcome. APM is all of a player's commands divided by the real-time minutes of the whole game.
  [2026-12-06 00:03:51](DEVLOG/DEVLOG1.md#000351-the-project-set-up-and-its-requirements-drafted)
- **Chat.** Player messages, with the in-game time, the sender and the recipient (all, team or one player). Taunts
  are shown as text, and lobby chat is left out.
  [2026-12-06 00:03:51](DEVLOG/DEVLOG1.md#000351-the-project-set-up-and-its-requirements-drafted)
- **Missing values.** Anything the recording does not determine is shown as "N/A".
  [2026-12-06 00:03:51](DEVLOG/DEVLOG1.md#000351-the-project-set-up-and-its-requirements-drafted)
- **Averages.** Mean length, APM and win rate. Games without a winner are left out of the win rate. Players are
  matched by profile ID and AI players are left out. Every player in every recording held is a chosen player, and only
  chosen players' averages are shown. With no chosen player, the pooled APM is shown, and the user may pick any player
  in more than one recording.
  [2026-12-06 00:03:51](DEVLOG/DEVLOG1.md#000351-the-project-set-up-and-its-requirements-drafted)
- **Export.** "Export recordings" writes a CSV with a row per recording, and "Export players" a CSV with a row per
  player per recording. Each export has its own Save As dialog. Values are comma-separated, in UTF-8 with a BOM.
  [2026-12-06 00:03:51](DEVLOG/DEVLOG1.md#000351-the-project-set-up-and-its-requirements-drafted)
- **Recorded winner** (Requirement 32). A recording has one when at least one player resigned and exactly one team has
  no resigned player; that team won and the others lost. Drop/Disconnect is shown as "Yes" or "No".
  [2026-12-06 02:41:39](DEVLOG/DEVLOG1.md#024139-every-requirement-built-the-parser-reading-players-settings-and-chat)
- **Game type names** (Requirement 42). "RM", "DM" and "EW" are shown short; other game types by their full names.
  [2026-12-06 02:41:39](DEVLOG/DEVLOG1.md#024139-every-requirement-built-the-parser-reading-players-settings-and-chat)
- **Chat shown** (Requirements 70, 73 and 75). Notices the game writes, lines at in-game time 0 and lines with an empty
  `messageAGP` are left out. The audience is read from `destinationMap` where there is one, else from the channel.
  [2026-12-06 02:41:39](DEVLOG/DEVLOG1.md#024139-every-requirement-built-the-parser-reading-players-settings-and-chat)
- **Ranked games** (Requirement 59). A ranked game hides only the settings of Requirements 46 to 58; the date played,
  the length, the players and the chat are still shown. A treaty length of 0 is shown as "None".
  [2026-12-06 02:41:39](DEVLOG/DEVLOG1.md#024139-every-requirement-built-the-parser-reading-players-settings-and-chat)
- **Footer bar** (Requirements 106 to 108). Every row of the recording list counts as a match, shown as "n matches",
  or "1 match" for one. The bar shows only the count; the progress stays above the list.
  [2026-12-06 12:19:34](DEVLOG/DEVLOG1.md#121934-a-footer-bar-that-counts-the-matches)
- **Ticked recordings** (Requirements 109 to 114). The checkbox column has no heading, no sorting and no "tick all";
  each row keeps its "Remove". The button's label stays "Remove selected"; in the code and documents the rows are
  ticked, as "selected" already means the row shown in the detail pane (Requirement 36).
  [2026-12-06 12:38:15](DEVLOG/DEVLOG1.md#123815-ticked-recordings-a-choice-of-where-to-open-from-and-the-selected-player)
- **Where to open from** (Requirements 115 to 123). Ctrl+O shows the same choice as "Open". Of several savegame
  folders, the one holding the newest file is used. "Previous downloads" makes `downloads` when it is missing.
  [2026-12-06 12:38:15](DEVLOG/DEVLOG1.md#123815-ticked-recordings-a-choice-of-where-to-open-from-and-the-selected-player)
- **Selected player** (Requirements 124 to 128). Clicking a player's name in the player table selects them; their
  card is shown under the table. The Steam ID is asked of aoe2companion on the first click, kept for the rest of the
  run, and is "N/A" for an AI player, a player not on Steam, or a failed request.
  [2026-12-06 12:38:15](DEVLOG/DEVLOG1.md#123815-ticked-recordings-a-choice-of-where-to-open-from-and-the-selected-player)
- **The report text names each zip file** (Requirement 224). "The report text" is the text of Requirement
  195; with more than one zip file it names "replay_files_1.zip", "replay_files_2.zip", and so on.
  [2026-12-07 16:42:11](DEVLOG/DEVLOG3.md#164211-requirement-drafted-for-the-names-of-the-zip-files-in-the-report-text)
  [2026-12-07 16:52:17](DEVLOG/DEVLOG3.md#165217-the-report-text-names-each-zip-file)
- **Zip files listed as "a, b and c".** Two are joined by "and", more by commas and a last "and". Open: question 2
  of the section.
  [2026-12-07 16:52:17](DEVLOG/DEVLOG3.md#165217-the-report-text-names-each-zip-file)
- **Requirements renumbered.** Requirement 224 was put in before the old 224, which with those after it became 225 to
  246; the documents use the new numbers, the log the numbers of its time.
  [2026-12-07 16:52:17](DEVLOG/DEVLOG3.md#165217-the-report-text-names-each-zip-file)
- **"Downloads" when nothing is saved** (drafted Requirement 255), so that fetching saves where it does now until the
  user chooses otherwise.
  [2026-12-07 19:07:00](DEVLOG/DEVLOG3.md#190700-requirements-drafted-for-where-fetched-recordings-are-saved)
- **No match keeps its own message** (drafted Requirements 258 and 259). "not enough data" is for 1 to 4 matches;
  no match at all is still "no violating matches found". Open: question 1 of the section.
  [2026-12-07 19:07:23](DEVLOG/DEVLOG3.md#190723-requirements-drafted-for-too-few-violating-matches)
- **The card cleared when a fetch starts** (drafted Requirement 262), so that Requirements 158 and 228 still fill it
  when the fetch ends. Open: question 1 of the section.
  [2026-12-07 19:09:13](DEVLOG/DEVLOG3.md#190913-requirements-drafted-for-the-player-card-cleared)
- **Wait and retry after a 429** (drafted Requirements 263 to 277). As the checkbox in the Options window chooses,
  ticked by default: every request of a fetch answered with 429 is made again after the wait of `Retry-After`, in
  seconds or until a date, or 60 seconds, shown as "Retrying in n seconds..." beside "Cancel Fetch", which keeps the
  recordings fetched. A 429 for the first request after a wait stops fetching as Requirements 148 to 151 say, its
  message showing the date and time `Retry-After` gave, or that its seconds end at. Unticked, a 429 stops fetching as
  before. The checkbox says "recordings", with no full stop.
  [2026-12-07 19:21:51](DEVLOG/DEVLOG3.md#192151-requirements-drafted-for-waiting-and-retrying-after-too-many-requests)
  [2026-12-07 19:27:02](DEVLOG/DEVLOG3.md#192702-the-questions-on-waiting-and-retrying-answered)
  [2026-12-07 19:28:40](DEVLOG/DEVLOG3.md#192840-the-label-of-the-checkbox-and-the-time-of-a-retry-after-of-seconds)
  [2026-12-07 20:05:01](DEVLOG/DEVLOG3.md#200501-a-retry-wait-of-60-seconds)
- **Requirement 105 read as "Downloads".** Requirements 105 and 122 stand beside 247 to 257: 105 as the choice
  "Downloads", and "Previous downloads" still opens `downloads`. Open: questions 1 and 2 of the section.
  [2026-12-07 19:50:57](DEVLOG/DEVLOG3.md#195057-the-save-folder-too-few-matches-the-player-card-cleared-and-the-retry-wait)
- **Every open clears the card**, also one that loads nothing; a fetch clears it as it starts, and its player is
  selected as it ends.
  [2026-12-07 19:50:57](DEVLOG/DEVLOG3.md#195057-the-save-folder-too-few-matches-the-player-card-cleared-and-the-retry-wait)
- **The version in `Cargo.toml` only.** The version is written once, in `Cargo.toml`; "About" shows the version the
  program was built with (drafted Requirement 290), and no test names a version.
  [2026-12-07 20:24:12](DEVLOG/DEVLOG3.md#202412-the-questions-on-the-help-menu-answered)
  [2026-12-08 23:42:55](DEVLOG/DEVLOG3.md#234255-a-contact-support-link-in-the-report-window-and-the-version-written-in-cargotoml-alone)
- **"Contact Support" in the report window.** Once a report is made, a link to the support form stands at the right
  end of the row of "Make report", with the external icon; no requirement covers it yet.
  [2026-12-08 23:42:55](DEVLOG/DEVLOG3.md#234255-a-contact-support-link-in-the-report-window-and-the-version-written-in-cargotoml-alone)
- **The Help menu** (drafted Requirements 278 to 292). "Support" and "About" are windows titled as their items, each
  with a button that closes it; "nordenbrink.fi/contact" is a link, "hjoerleif" plain text; "About" is worded as asked.
  [2026-12-07 20:24:12](DEVLOG/DEVLOG3.md#202412-the-questions-on-the-help-menu-answered)
- **The outcome comes first from ageofempires.com, then from resignations** (Requirements 521 to 524). Replaced: the outcome comes from the recording alone, however the recording was opened.
  [2026-12-14 22:24:58](DEVLOG/DEVLOG6.md#222458-no-winner-found-in-recordings-that-end-without-a-resignation)
  [2026-12-15 02:13:27](DEVLOG/DEVLOG6.md#021327-the-outcome-drafted-to-come-first-from-ageofempirescom-then-from-resignations)
- **A winning cheat code gives the outcome** (Requirements 517 to 520 and 547). "black death", cheat number 105, and
  "i r winner", 114: in a match with cheats enabled, the team of the player who typed it won and every other team
  lost; in a match without, a cheat code decides nothing. The first one decides,
  before any resignation.
  [2026-12-15 02:12:37](DEVLOG/DEVLOG6.md#021237-an-outcome-read-from-the-cheat-codes-black-death-and-i-r-winner)
  [2026-12-15 11:35:30](DEVLOG/DEVLOG6.md#113530-a-cheat-code-heeded-only-in-a-match-with-cheats-enabled-and-a-game-length-filter-drafted)
- **"Drop/Disconnect" is "No" after a winning cheat code.** Requirement 32 is read with the term recorded winner,
  which now covers the winner that a winning cheat code gives.
  [2026-12-15 02:12:37](DEVLOG/DEVLOG6.md#021237-an-outcome-read-from-the-cheat-codes-black-death-and-i-r-winner)
- **A win by conquest is not read.** A recording holds commands and no result; such a game shows "N/A".
  [2026-12-15 02:01:46](DEVLOG/DEVLOG6.md#020146-no-trace-of-the-winner-found-in-a-recording-of-a-game-won-by-conquest)
- **A recording exported as readable text** (Requirements 525 to 546). "Export raw text" in the
  "File" menu writes the selected recording: the header as the fields the program reads, then every operation of
  the body, an action with its game time, player, kind and bytes.
  [2026-12-15 11:28:46](DEVLOG/DEVLOG6.md#112846-requirements-drafted-for-exporting-a-recording-as-readable-text)
- **A filter of game length** (Requirements 548 to 565). A button "Filter" right of the search
  bar opens a window with a slider of two knobs, from 00:00:00 to 100:00:00, and a text field at either side.
  [2026-12-15 11:35:30](DEVLOG/DEVLOG6.md#113530-a-cheat-code-heeded-only-in-a-match-with-cheats-enabled-and-a-game-length-filter-drafted)
- **A site result is no recorded winner.** A result of ageofempires.com changes a player's outcome only; "Winner"
  and the win rate go by the recorded winner (Requirements 88 and 161 to 164). Replaced for "Drop/Disconnect" and
  the "Disconnect abuse" report, which go by the answer of ageofempires.com.
  [2026-12-15 12:49:31](DEVLOG/DEVLOG6.md#124931-export-raw-text-the-game-length-filter-and-the-outcome-from-ageofempirescom-built)
- **Only a file named as a replay is asked about.** A file opened under another name is decided by its recording
  alone; nothing is saved beside a recording, and no answer from ageofempires.com shows nothing.
  [2026-12-15 12:49:31](DEVLOG/DEVLOG6.md#124931-export-raw-text-the-game-length-filter-and-the-outcome-from-ageofempirescom-built)
- **The raw text's lines.** A row of the header is "label: value" and a player "Player: " with the values of the
  player table; one line before the operations gives the 32 bytes at the start of the body; a sync gives its
  checksum's bytes.
  [2026-12-15 12:49:31](DEVLOG/DEVLOG6.md#124931-export-raw-text-the-game-length-filter-and-the-outcome-from-ageofempirescom-built)
- **The slider's scale is uneven.** The place on the slider is raised to the fourth power, so that short games have
  room. A game length is compared in whole seconds; a text that is no game length changes nothing; a minimum above
  the maximum takes it along.
  [2026-12-15 12:49:31](DEVLOG/DEVLOG6.md#124931-export-raw-text-the-game-length-filter-and-the-outcome-from-ageofempirescom-built)
- **A disconnect is the answer HTTP 204 of ageofempires.com** (Requirements 566 to 571). HTTP 204
  with no content is "Yes", HTTP 200 with `null` is "N/A", HTTP 200 with "Win" or "Loss" is "No". No change of
  rating is asked for. Replaced: "Drop/Disconnect" told by the lack of a recorded winner (Requirements 32 and 173,
  taken as replaced though not marked as rescinded). A recording that is not asked about, as one of the savegame
  folder, is "N/A".
  [2026-12-15 13:22:39](DEVLOG/DEVLOG6.md#132239-dropdisconnect-drafted-to-go-by-ageofempirescom)
  [2026-12-15 13:26:49](DEVLOG/DEVLOG6.md#132649-a-disconnect-is-the-answer-http-204-of-ageofempirescom)
  [2026-12-18 12:30:29](DEVLOG/DEVLOG6.md#123029-dropdisconnect-by-ageofempirescom-the-menu-of-a-recording-and-the-report-chat-messages-built)
- **A report of the reported player's chat messages** (Requirements 584 to 608). The choice
  "Chat messages" lists the reported player's messages from every recording held, each with a checkbox, and the
  other players' messages of those matches in grey with none. Its subject is "Inappropriate chat messages", and a
  ticked message is quoted with its kind, as "[All]", under its match's line. A match is listed only when the
  reported player sent a chat message in it; the ticks are cleared when the report window closes.
  [2026-12-17 16:46:00](DEVLOG/DEVLOG6.md#164600-the-report-chat-messages-redrafted-with-the-answers)
  [2026-12-18 12:30:29](DEVLOG/DEVLOG6.md#123029-dropdisconnect-by-ageofempirescom-the-menu-of-a-recording-and-the-report-chat-messages-built)
- **A menu of a recording** (Requirements 572 to 583). Its three "View match in" items are disabled for a
  recording with no match ID. The pages are `ageofempires.com/stats/match-details/?matchId=`,
  `aoe2insights.com/match/<n>/` and `aoe2companion.com/matches/<n>`; "Open containing folder" runs
  `explorer /select,` with the file's path.
  [2026-12-17 16:46:00](DEVLOG/DEVLOG6.md#164600-the-report-chat-messages-redrafted-with-the-answers)
  [2026-12-18 12:30:29](DEVLOG/DEVLOG6.md#123029-dropdisconnect-by-ageofempirescom-the-menu-of-a-recording-and-the-report-chat-messages-built)

- **A player without chat has a message of their own.** "Make report" for "Chat messages" shows "no chat messages
  available for selected player" when the selected player sent no chat message, and "no chat messages ticked"
  (Requirement 594) only when there was one to tick.
  [2026-12-20 13:44:02](DEVLOG/DEVLOG7.md#134402-chat-messages-tells-a-player-without-chat-from-chat-left-unticked)

- **Startup is drafted to load the 100 newest recordings, with no request.** The savegame folder's 100 newest
  recordings are loaded when the application starts, and ageofempires.com is asked nothing by itself.
  [2026-12-20 13:47:03](DEVLOG/DEVLOG7.md#134703-startup-drafted-to-load-the-100-newest-recordings-and-to-ask-ageofempirescom-nothing)

- **The winner is drafted to come from the recording first.** ageofempires.com would be asked only when the
  recording holds no winner; this would replace the order of 2026-12-15 once it stands in `REQUIREMENTS.md`.
  [2026-12-20 14:19:54](DEVLOG/DEVLOG8.md#141954-duplicates-replaced-raw-text-only-by-right-click-and-the-winner-by-the-recording-first-drafted)
- **A duplicate is drafted to be replaced, silently.** A recording opened or fetched takes the place of a
  recording with the same date played and players, unless "Allow duplicate matches in the table" is ticked.
  [2026-12-20 14:19:54](DEVLOG/DEVLOG8.md#141954-duplicates-replaced-raw-text-only-by-right-click-and-the-winner-by-the-recording-first-drafted)
- **A team that lost a player to resignation is drafted to win when every other team resigned whole.** Drafted
  as 686; ageofempires.com gives every player of such a team "Win", the one who resigned too.
  [2026-12-20 16:30:11](DEVLOG/DEVLOG7.md#163011-the-winner-of-a-team-game-drafted-a-known-disconnect-and-a-team-game-asked-about)
- **An unranked match answered with HTTP 204 stays "Yes" under "Drop/Disconnect".** Nothing is changed for it.
  [2026-12-20 16:30:11](DEVLOG/DEVLOG7.md#163011-the-winner-of-a-team-game-drafted-a-known-disconnect-and-a-team-game-asked-about)
- **One resignation in a team game still gives the other team the win.** Requirement 686 adds the team of which
  not every player resigned; it does not take the older rule away.
  [2026-12-20 17:01:19](DEVLOG/DEVLOG7.md#170119-six-of-the-twelve-new-features-built-the-rest-waits-for-disk-space)
- **Requirements 635 and 636 come before 379.** "Match ID" and "Game version" are unticked at first.
  [2026-12-20 17:01:19](DEVLOG/DEVLOG7.md#170119-six-of-the-twelve-new-features-built-the-rest-waits-for-disk-space)
- **"Hidden when no setting has been saved" is read by the letter.** Saved options keep their columns.
  [2026-12-20 17:01:19](DEVLOG/DEVLOG7.md#170119-six-of-the-twelve-new-features-built-the-rest-waits-for-disk-space)
- **Recordings with no date played are never duplicates.**
  [2026-12-20 17:01:19](DEVLOG/DEVLOG7.md#170119-six-of-the-twelve-new-features-built-the-rest-waits-for-disk-space)
- **A large recording's own zip file is compressed and named as the recording with `.zip` after it.**
  [2026-12-20 17:01:19](DEVLOG/DEVLOG7.md#170119-six-of-the-twelve-new-features-built-the-rest-waits-for-disk-space)
- **"Custom" without zip files says "You can find their replay files as attachments."** So does a report with
  loose files and the zip file of one large recording.
  [2026-12-20 17:01:19](DEVLOG/DEVLOG7.md#170119-six-of-the-twelve-new-features-built-the-rest-waits-for-disk-space)
- **"Make report" removes every recording and every zip file of one recording from the report's folder,** save a
  file the report reads from.
  [2026-12-20 17:01:19](DEVLOG/DEVLOG7.md#170119-six-of-the-twelve-new-features-built-the-rest-waits-for-disk-space)
- **Requirements 629, 630, 637 and 640 have no test.** None can be written honestly.
  [2026-12-20 17:01:19](DEVLOG/DEVLOG7.md#170119-six-of-the-twelve-new-features-built-the-rest-waits-for-disk-space)
- **A winner known from ageofempires.com alone counts everywhere:** "Winner", "Outcome" and the win rate.
  Replaced: a site result is no recorded winner.
  [2026-12-20 17:27:04](DEVLOG/DEVLOG7.md#172704-the-other-six-features-built-startup-accounts-check-for-drops-asking-after-loading-the-winner)
- **The rate limit settings hold for every request** (Requirements 709 to 724). The wait and
  retry after HTTP 429 and the delay of 1 to 5 seconds hold for everything the application sends to ageofempires.com
  or aoe2companion.com, not for a fetch alone, and the delay stands between every two requests, not between two
  matches. The wait always lasts 60 seconds, whatever "Retry-After" says. The checkboxes are labelled "Automatically
  wait and retry after HTTP 429" and "Wait between each API call". An HTTP 429 that is not retried, or that
  answers the retry too, drops the whole batch of a match data fetch. Replaced: requests after loading are not
  paced, and HTTP 429 shows as "N/A"; the wait as "Retry-After" says.
  [2026-12-20 17:27:04](DEVLOG/DEVLOG7.md#172704-the-other-six-features-built-startup-accounts-check-for-drops-asking-after-loading-the-winner)
  [2026-12-21 14:29:53](DEVLOG/DEVLOG8.md#142953-the-rate-limit-settings-drafted-to-hold-for-every-request)
  [2026-12-21 14:43:31](DEVLOG/DEVLOG8.md#144331-a-wait-of-60-seconds-a-match-data-fetch-asked-for-by-a-checkbox-and-its-progress-drafted)
  [2026-12-21 14:53:26](DEVLOG/DEVLOG8.md#145326-check-for-drops-drafted-to-ask-only-where-a-value-is-na-and-the-last-answers-on-the-drafts)
  [2026-12-21 19:02:39](DEVLOG/DEVLOG8.md#190239-every-request-passes-one-gate-and-match-data-is-fetched-as-a-job-of-its-own)
- **Match data is fetched only when asked for** (Requirements 725 to 745). A checkbox
  "Automatically fetch outcome data on loaded recs" under "Startup" in the "Global" tab, unticked at first: ticked,
  the match data of a batch, one loaded at startup too, is fetched once the whole batch is loaded; unticked, only
  "Check for drops" fetches it. The button is hidden while the checkbox is ticked, with nothing in its place after
  a stop, and disabled during a match data fetch. It asks only about recordings whose "Drop/Disconnect" or winner
  is "N/A", and never about one whose "Drop/Disconnect" is "Yes", as such a match has no result. A match data
  fetch shows "Fetching match data... (n/m)" and has "Cancel Fetch"; a fetch of recordings shows "Fetching recs...
  (n/m)".
  [2026-12-21 14:43:31](DEVLOG/DEVLOG8.md#144331-a-wait-of-60-seconds-a-match-data-fetch-asked-for-by-a-checkbox-and-its-progress-drafted)
  [2026-12-21 14:53:26](DEVLOG/DEVLOG8.md#145326-check-for-drops-drafted-to-ask-only-where-a-value-is-na-and-the-last-answers-on-the-drafts)
  [2026-12-21 14:57:31](DEVLOG/DEVLOG8.md#145731-a-dropped-match-drafted-not-to-be-asked-about-again)
  [2026-12-21 19:02:39](DEVLOG/DEVLOG8.md#190239-every-request-passes-one-gate-and-match-data-is-fetched-as-a-job-of-its-own)
- **The recording whose request was refused counts as not asked about** (Requirement 718). With 3 recordings and
  an HTTP 429 for the second, the message of the match data fetch says "Recordings not asked about: 2."
  [2026-12-21 19:02:39](DEVLOG/DEVLOG8.md#190239-every-request-passes-one-gate-and-match-data-is-fetched-as-a-job-of-its-own)
- **A cancelled match data fetch shows no message** (Requirement 739); its recordings show "N/A".
  [2026-12-21 19:02:39](DEVLOG/DEVLOG8.md#190239-every-request-passes-one-gate-and-match-data-is-fetched-as-a-job-of-its-own)
- **n of "Fetching match data... (n/m)" is the number of recordings answered about** (Requirement 734), 0 during
  the first request.
  [2026-12-21 19:02:39](DEVLOG/DEVLOG8.md#190239-every-request-passes-one-gate-and-match-data-is-fetched-as-a-job-of-its-own)
- **One match data fetch asks about every batch that is waiting** (Requirement 729), and it follows a fetch of
  recordings that an HTTP 429 stopped too; its own message is then shown under that of the fetch.
  [2026-12-21 19:02:39](DEVLOG/DEVLOG8.md#190239-every-request-passes-one-gate-and-match-data-is-fetched-as-a-job-of-its-own)
- **Ticked, every recording of a batch loaded is asked about** (Requirement 728), also one that holds a winner, as
  its "Drop/Disconnect" is "N/A" until ageofempires.com has answered. One with no match ID or profile ID is not.
  [2026-12-21 19:02:39](DEVLOG/DEVLOG8.md#190239-every-request-passes-one-gate-and-match-data-is-fetched-as-a-job-of-its-own)
- **"Check for drops" is disabled while any recording is awaited** (Requirement 741), whichever job awaits it.
  [2026-12-21 19:02:39](DEVLOG/DEVLOG8.md#190239-every-request-passes-one-gate-and-match-data-is-fetched-as-a-job-of-its-own)
- **"Retrying in n seconds..." is shown whichever request waits** (Requirements 270 and 736), also the lookup of
  a Steam ID or of a player name with no fetch running. Such a wait cannot be cancelled.
  [2026-12-21 19:02:39](DEVLOG/DEVLOG8.md#190239-every-request-passes-one-gate-and-match-data-is-fetched-as-a-job-of-its-own)
- **A saved match fetch delay is read as the request delay.** `fetch_delay` in a settings file is `request_delay`.
  [2026-12-21 19:02:39](DEVLOG/DEVLOG8.md#190239-every-request-passes-one-gate-and-match-data-is-fetched-as-a-job-of-its-own)
- **The question of which account cannot be closed without a choice,** and no setting changes the account later.
  [2026-12-20 17:27:04](DEVLOG/DEVLOG7.md#172704-the-other-six-features-built-startup-accounts-check-for-drops-asking-after-loading-the-winner)
- **The chosen account decides every use of the savegame folder.** With none chosen, the newest decides.
  [2026-12-20 17:27:04](DEVLOG/DEVLOG7.md#172704-the-other-six-features-built-startup-accounts-check-for-drops-asking-after-loading-the-winner)
- **"Check for drops" stands after "Filter"** and asks only about recordings with a match ID.
  [2026-12-20 17:27:04](DEVLOG/DEVLOG7.md#172704-the-other-six-features-built-startup-accounts-check-for-drops-asking-after-loading-the-winner)
- **Of two duplicates opened together the last is kept;** unticking the option leaves duplicates held.
  [2026-12-20 17:27:04](DEVLOG/DEVLOG7.md#172704-the-other-six-features-built-startup-accounts-check-for-drops-asking-after-loading-the-winner)
- **Events of the chat are drafted in English, in the player's colour, and apart from "Has chats" and the
  report window.** Only advances and resignations are events. Drafts 687 to 693 and 696 to 705.
  [2026-12-20 18:13:32](DEVLOG/DEVLOG7.md#181332-the-wording-language-and-colour-of-events-drafted)
- **Names in the chat are drafted in the exact colours of the swatches,** the name a message was sent to as
  well. A player always has a colour. Drafts 706 and 707.
  [2026-12-20 18:20:38](DEVLOG/DEVLOG7.md#182038-the-colour-of-names-in-the-chat-drafted-to-the-end)
- **A player colour is one colour, that of `assets/ui/colours/player_colours.csv`.** The fifth is named Cyan.
  [2026-12-20 18:41:10](DEVLOG/DEVLOG7.md#184110-a-player-colour-is-the-one-colour-of-player_colourscsv)
- **The age of an advance is counted, never read from the notice,** and every notice of the game is an advance.
  [2026-12-20 19:02:50](DEVLOG/DEVLOG7.md#190250-the-chat-shows-advances-and-resignations-in-the-players-colours-the-raw-text-has-no-sync-or-view-lock-lines)
- **Events are kept apart from chat messages,** in `Recording::events`.
  [2026-12-20 19:02:50](DEVLOG/DEVLOG7.md#190250-the-chat-shows-advances-and-resignations-in-the-players-colours-the-raw-text-has-no-sync-or-view-lock-lines)
- **The raw text follows Requirements 694 and 695** where Requirements 535, 537, 543 and 545 say otherwise.
  [2026-12-20 19:02:50](DEVLOG/DEVLOG7.md#190250-the-chat-shows-advances-and-resignations-in-the-players-colours-the-raw-text-has-no-sync-or-view-lock-lines)
- **A test stays only when it notices a fault that the other tests do not;** a requirement need not have a test
  of its own. 313 of 597 tests were removed by this.
  [2026-12-20 22:41:35](DEVLOG/DEVLOG7.md#224135-the-tests-are-pruned-to-those-that-catch-a-fault-no-other-test-catches)
- **A crash counts as noticing a fault, a timeout does not,** in the kill matrix.
  [2026-12-20 22:41:35](DEVLOG/DEVLOG7.md#224135-the-tests-are-pruned-to-those-that-catch-a-fault-no-other-test-catches)
- **A long run of altered copies of the program may start no program, dialog or outside request.**
  [2026-12-20 22:41:35](DEVLOG/DEVLOG7.md#224135-the-tests-are-pruned-to-those-that-catch-a-fault-no-other-test-catches)

## Fetching

- **Sources.** The match list is read from aoe2companion's API; the recordings are downloaded from the game's own
  server, `api.ageofempires.com`. The match list's source is kept in one place, so it can be changed.
  [2026-12-06 11:42:35](DEVLOG/DEVLOG1.md#114235-the-questions-on-fetching-answered-and-the-draft-brought-in-line)
- **Which matches.** The latest 50 ranked 1v1 Random Map matches (`rm_1v1`), not Empire Wars nor Death Match.
  Matches with no recorded winner are included. When the player's own recording is missing, another player's is
  fetched; matches with no recording at all are named.
  [2026-12-06 11:42:35](DEVLOG/DEVLOG1.md#114235-the-questions-on-fetching-answered-and-the-draft-brought-in-line)
- **Downloads kept.** Recordings fetched are public, and are saved in a folder `downloads` beside the application's
  program file.
  [2026-12-06 11:42:35](DEVLOG/DEVLOG1.md#114235-the-questions-on-fetching-answered-and-the-draft-brought-in-line)
- **How it is fetched.** With `ureq`, one request at a time, the application's name and version as User-Agent; the
  zip file is read with `miniz_oxide`.
  [2026-12-06 11:42:35](DEVLOG/DEVLOG1.md#114235-the-questions-on-fetching-answered-and-the-draft-brought-in-line)

- **Trying each player.** A match's recording is asked for from the profile ID's player first, then from each other
  player while the server answers 404. A match with none is named with its match ID among the load errors.
  [2026-12-06 11:58:34](DEVLOG/DEVLOG1.md#115834-recordings-fetched-by-profile-id)
- **The Fetch button.** Enabled only when the field holds a whole number and nothing is loading. While the match list
  is read, the progress shows "Fetching 0/50".
  [2026-12-06 11:58:34](DEVLOG/DEVLOG1.md#115834-recordings-fetched-by-profile-id)
- **Only deflate.** A downloaded zip file is read for its first entry, which must be packed with deflate.
  [2026-12-06 11:58:34](DEVLOG/DEVLOG1.md#115834-recordings-fetched-by-profile-id)

- **Limit of 500, none for a streak.** At most 500 recordings are held (Requirements 6 to 8); a fetch by "Current win
  streak" has no limit. Replaced: a limit of 100.
  [2026-12-06 13:01:45](DEVLOG/DEVLOG1.md#130145-the-questions-on-how-many-to-fetch-answered-and-the-draft-brought-in-line)
  [2026-12-06 13:06:50](DEVLOG/DEVLOG1.md#130650-the-win-streaks-last-questions-answered)
- **Number of matches to fetch.** From 1 to 100, 50 when none is saved, kept between runs; a number typed outside
  the range is set to the nearest end.
  [2026-12-06 13:01:45](DEVLOG/DEVLOG1.md#130145-the-questions-on-how-many-to-fetch-answered-and-the-draft-brought-in-line)
- **The current win streak.** As ageofempires.com shows it for ranked 1v1, which is taken to be aoe2companion's
  `rm_1v1`. Every match that started from the oldest to the newest win of the streak is fetched, both included.
  Without a current streak, the user is told that fetching by win streak is unavailable; the streak's wins are the
  latest `currentWinStreak` wins of `GetMatchList`, by time. A match the player lost within the streak, by
  aoe2companion's `won`, is named, and the user asked to check ageofempires.com; the streak is fetched still.
  Replaced: a fallback to the most recent win streak.
  [2026-12-06 13:01:45](DEVLOG/DEVLOG1.md#130145-the-questions-on-how-many-to-fetch-answered-and-the-draft-brought-in-line)
  [2026-12-06 13:06:50](DEVLOG/DEVLOG1.md#130650-the-win-streaks-last-questions-answered)
  [2026-12-06 13:09:35](DEVLOG/DEVLOG1.md#130935-no-fallback-to-an-earlier-win-streak)
- **A streak longer than its list.** When `currentWinStreak` is more than the wins `GetMatchList` lists, "Current win
  streak" stops with a message that says so, rather than fetch part of the streak. Open: question 1 of the section.
  [2026-12-06 13:29:45](DEVLOG/DEVLOG1.md#132945-the-number-of-matches-to-fetch-and-the-current-win-streak-built)
- **The fetch window.** The number of matches to fetch is set in one row: a field to type in, "-", "+" and a
  slider. "Fetch" and "Current win streak" stand side by side, both enabled only when the profile ID is a number.
  [2026-12-06 13:29:45](DEVLOG/DEVLOG1.md#132945-the-number-of-matches-to-fetch-and-the-current-win-streak-built)
- **Too many requests.** Only HTTP status 429 stops fetching; the recordings fetched before it are held, and the
  message names the matches not fetched. Drafted as Requirements 148 to 151.
  [2026-12-06 14:49:48](DEVLOG/DEVLOG1.md#144948-requirements-drafted-for-too-many-requests-a-player-bar-and-the-winner)
  [2026-12-06 14:55:41](DEVLOG/DEVLOG1.md#145541-the-questions-on-too-many-requests-the-player-card-and-the-winner-answered)
- **The player card.** Above the recording list, right of the averages panel, it shows the selected player, who
  stays selected across recordings and is set by a fetch by profile ID; a fetched player's name is ageofempires.com's
  `user.userName`; with no selected player it reads "No player selected". Drafted as Requirements 152 to 160.
  Replaced: a player bar below the menu bar.
  [2026-12-06 14:55:41](DEVLOG/DEVLOG1.md#145541-the-questions-on-too-many-requests-the-player-card-and-the-winner-answered)
- **The winner.** "Winner", after "Ranked", shows the player's name when the recorded winner is a team of one, "Team
  n" when of more, and "N/A" with no recorded winner. Drafted as Requirements 161 to 164.
  [2026-12-06 14:49:48](DEVLOG/DEVLOG1.md#144948-requirements-drafted-for-too-many-requests-a-player-bar-and-the-winner)
  [2026-12-06 14:55:41](DEVLOG/DEVLOG1.md#145541-the-questions-on-too-many-requests-the-player-card-and-the-winner-answered)
- **Report player.** A button to the right of the player card reports the selected player, if it has a profile ID,
  from the recordings held in which that player played: "Elo deflation" takes ranked matches under 00:10:00 that
  the player lost, "Disconnect abuse" those with no recorded winner. With none, "no violating matches found" and no
  report. The folder, in `reports`, is named after the name and profile ID; `report.txt` names the player, profile
  ID and Steam ID before the matches; a report made again replaces the files. Drafted as Requirements 165 to 188.
  [2026-12-06 15:22:31](DEVLOG/DEVLOG1.md#152231-requirements-drafted-for-reporting-a-player)
  [2026-12-06 15:28:03](DEVLOG/DEVLOG1.md#152803-the-questions-on-reporting-a-player-answered)
- **What "Any" and "Ranked 1v1" fetch.** "Any" fetches every publicly available match the match list's sources can
  find; "Ranked 1v1" fetches ranked 1v1 Random Map matches. "Current win streak" is not changed by the choice.
  [2026-12-09 10:30:27](DEVLOG/DEVLOG4.md#103027-the-kind-of-matches-to-fetch-answered-and-a-custom-report-drafted)
- **Reports of ranked matches only.** Reports for "Elo deflation" and "Disconnect abuse" include ranked matches only,
  of any team size.
  [2026-12-09 10:30:27](DEVLOG/DEVLOG4.md#103027-the-kind-of-matches-to-fetch-answered-and-a-custom-report-drafted)
- **The custom report.** "Custom" reports the ticked recordings in which the selected player played, from 1 match
  up, with an empty subject; the body names the player, says the matches are attached in the zip files, and lists
  them as "Disconnect abuse" does. With none, "no ticked matches with the selected player".
  [2026-12-09 10:32:46](DEVLOG/DEVLOG4.md#103246-the-custom-report-answered-and-the-drafts-in-draft_requirementsmd)
- **The fetch choice kept with the options.** The choice of "Any" or "Ranked 1v1" is kept between runs in the file
  that already keeps the options, with no file of its own. On first use it is "Ranked 1v1".
  [2026-12-09 10:38:50](DEVLOG/DEVLOG4.md#103850-the-fetch-choice-kept-with-the-options-and-what-a-button-is)
  [2026-12-09 10:41:54](DEVLOG/DEVLOG4.md#104154-the-default-fetch-choice-and-the-text-of-each-tooltip-drafted)
- **The support form left empty.** The form a report opens is not filled in, as it cannot be from its address; the
  user fills it in from `report.txt` and attaches `replay_files.zip`.
  [2026-12-06 15:32:17](DEVLOG/DEVLOG1.md#153217-the-support-form-is-not-filled-in)
- **The text of a report.** A disconnect abuse report speaks of the current win streak, if "Current win streak" read
  one since the application started, as "at least n" ranked games and a "win rate" of 100%: w/n, n being the matches
  included, then only those within the streak; without one it says nothing of a streak. Each of its matches' lines
  has the match ID, date, time and file name. No field is "N/A": one not known is left out. "Elo deflation" is
  unchanged. Drafted as Requirements 189 to 203.
  [2026-12-06 15:56:28](DEVLOG/DEVLOG1.md#155628-requirements-drafted-for-the-text-of-a-report)
  [2026-12-06 16:02:48](DEVLOG/DEVLOG2.md#160248-the-questions-on-the-text-of-a-report-answered)
- **The win streak kept while the application runs.** What "Current win streak" read is kept for reports until the
  application closes, not between runs.
  [2026-12-06 16:06:59](DEVLOG/DEVLOG2.md#160659-a-day-longer-than-a-part-and-the-win-streak-kept-while-the-application-runs)
- **Dismissing errors.** A "Dismiss errors" button at the top of the messages, shown while any is, removes them
  all: the files that could not be loaded, the recordings skipped, and the notice, errors and warnings alike.
  Drafted as Requirements 204 to 206.
  [2026-12-06 16:49:39](DEVLOG/DEVLOG2.md#164939-requirements-drafted-for-dismissing-errors)
  [2026-12-06 16:54:42](DEVLOG/DEVLOG2.md#165442-errors-dismissed)
- **A report in fields and in parts, as read.** Pending answers: the subject and body in two fields to edit and copy,
  no "report.txt", and the recordings in zip files of at most 30. Drafted as Requirements 207 to 219.
  [2026-12-06 18:02:12](DEVLOG/DEVLOG2.md#180212-requirements-drafted-for-a-report-in-fields-and-in-parts)
- **A report's answers.** Past 150 matches the zip files go on, with a warning that the form takes 5; the body says
  "in the attached zip files"; the folder is still opened; edits of the fields are saved nowhere.
  [2026-12-06 18:07:44](DEVLOG/DEVLOG2.md#180744-answers-on-a-report-in-fields-and-in-parts)
- **One zip file named "replay_files.zip".** Two or more are numbered from "replay_files_1.zip".
  [2026-12-06 19:32:55](DEVLOG/DEVLOG2.md#193255-the-support-form-opened-in-the-browser)
- **The support form opened by the shell's handler of web addresses.** `rundll32 url.dll,FileProtocolHandler`, as
  `explorer` opened the Documents folder for the form's address.
  [2026-12-06 19:32:55](DEVLOG/DEVLOG2.md#193255-the-support-form-opened-in-the-browser)
- **"report.txt" kept until Requirements 179 and 180 go.** Requirements 207 to 223 were built beside them, and
  past 30 matches Requirements 215 to 218 are followed over 185. Open: question 1 of the section.
  [2026-12-06 19:47:12](DEVLOG/DEVLOG2.md#194712-a-report-in-fields-to-copy-and-in-zip-files-of-30)
- **The report window stays open.** After "Make report" it shows the subject and body to edit and copy.
  [2026-12-06 19:47:12](DEVLOG/DEVLOG2.md#194712-a-report-in-fields-to-copy-and-in-zip-files-of-30)
- **The report window and the player of a fetch.** The report window opens centred in the application's window,
  resizable, twice as large but never larger than that window; a fetch that fails selects its profile ID's player,
  with no name. Requirements 225 to 228.
  [2026-12-06 19:54:54](DEVLOG/DEVLOG2.md#195454-requirements-drafted-for-the-report-window-and-the-player-of-a-fetch)
  [2026-12-06 20:07:05](DEVLOG/DEVLOG2.md#200705-the-report-window-centred-and-resizable-and-the-player-of-a-failed-fetch-selected)
- **G-SYNC mended in the application.** The flickering is to be mended by the application, not by a setting of the
  user's.
  [2026-12-06 20:07:05](DEVLOG/DEVLOG2.md#200705-the-report-window-centred-and-resizable-and-the-player-of-a-failed-fetch-selected)
- **Zip files of at most 50 MB.** Zip files filled up to 50 000 000 bytes in place of 30 recordings, as 20
  recordings were found to pass 50 MB. Requirements 229 and 230.
  [2026-12-06 20:10:41](DEVLOG/DEVLOG2.md#201041-requirements-drafted-for-zip-files-of-at-most-50-mb)
  [2026-12-06 20:20:09](DEVLOG/DEVLOG2.md#202009-zip-files-of-at-most-50-mb)
- **The report window a window of its own.** Proposed, so that it can leave the application's window and Windows
  resizes it from the corner dragged. Requirements 231 to 233. Open: question 1 of the section.
  [2026-12-06 22:38:32](DEVLOG/DEVLOG2.md#223832-requirements-drafted-for-resizing-and-moving-the-report-window)
- **egui kept.** The report window stays in egui for now, not the Win32 API, as was decided at 22:40:34. Open:
  an egui viewport for it, question 1 of the section.
  [2026-12-06 22:40:34](DEVLOG/DEVLOG2.md#224034-the-report-window-in-the-win32-api-and-the-progress-of-a-report-drafted)
  [2026-12-06 22:43:26](DEVLOG/DEVLOG2.md#224326-egui-kept-and-every-wait-to-be-shown)
- **The report window an egui viewport.** A window of its own drawn by egui, so that Windows moves and resizes it
  and it can leave the application's window.
  [2026-12-06 23:01:34](DEVLOG/DEVLOG2.md#230134-the-report-window-a-window-of-its-own-and-every-wait-shown)
- **The progress window.** An egui modal over the report window, closed 1 second after the last checkmark; a step
  that fails shows a red cross and its error there, until closed. Open: question 1 of the section.
  [2026-12-06 23:01:34](DEVLOG/DEVLOG2.md#230134-the-report-window-a-window-of-its-own-and-every-wait-shown)
- **No wait without a message.** "Make report" shows a progress window of three steps, and the wait for the Steam ID
  is named, as are the waits of a fetch, each with a spinner. Requirements 234 to 246.
  [2026-12-06 22:40:34](DEVLOG/DEVLOG2.md#224034-the-report-window-in-the-win32-api-and-the-progress-of-a-report-drafted)
  [2026-12-06 22:43:26](DEVLOG/DEVLOG2.md#224326-egui-kept-and-every-wait-to-be-shown)
- **Every wait shown.** Requirement 234 is followed by Requirements 235 to 246; another wait found later is mended
  as a breach of 234.
  [2026-12-06 23:01:34](DEVLOG/DEVLOG2.md#230134-the-report-window-a-window-of-its-own-and-every-wait-shown)
- **Zip files stored, not compressed.** A zip file of 30 recordings, as stored now, was taken by the support form.
  [2026-12-06 18:03:48](DEVLOG/DEVLOG2.md#180348-zip-files-of-30-confirmed-small-enough)
- **"Has chats", "Outcome", "APM" and "Game version"** (Requirements 346 to 366, 369 to 371). "Has chats" is "Yes"
  or "No" after the icon of chat on or off, counting only chat the detail pane shows, and is in the CSV file of
  "Export recordings". "Outcome", "Victory", "Defeat" or "N/A" after its icon, and "APM" are columns only while a
  player is selected; a recording without that player gives "N/A" and an empty "APM". "Game version" is the build,
  after "Date played". Built so that the CSV file also gets "Game version", a recording with no build shows
  "N/A", "APM" sorts by number, and a player with no APM in a recording shows "N/A" there.
  [2026-12-12 16:54:40](DEVLOG/DEVLOG5.md#165440-new-columns-in-the-recording-list-and-tabs-in-the-options-window)
- **Requirements 380 to 415 are built as they were drafted.** Where they say nothing, the proposals of the drafts'
  questions hold: a 1v1 with teams unlocked is "Open diplomacy"; the names of team formats show wherever the team
  format does, the CSV file too; pictures are as high as the row's text; the detail pane's "Ranked" has no icon;
  the checkboxes of "Table" run down the first column, then the second, and keep their own order; the CSV file
  keeps the order of `Column`; a narrow column cuts its content off, 8 pixels the narrowest.
  [2026-12-12 18:00:55](DEVLOG/DEVLOG5.md#180055-requirements-380-to-415-built)
- **A picture belongs to a name only when the two are the same** once letters and digits alone are kept, in lower
  case, and the picture's first word, as `rm_`, is left out. A near match is not guessed: such a name is shown alone.
  [2026-12-12 18:00:55](DEVLOG/DEVLOG5.md#180055-requirements-380-to-415-built)
- **The picture of the Hindustanis is `hindustanis.png`**, renamed from `indians.png`.
  [2026-12-12 18:24:39](DEVLOG/DEVLOG5.md#182439-indianspng-is-the-picture-of-the-hindustanis)
- **The display holds in the recording list, the detail pane and the player table**, for every value with an icon.
  With "Icons" no label is shown on hover; no requirement asks for it.
  [2026-12-12 18:00:55](DEVLOG/DEVLOG5.md#180055-requirements-380-to-415-built)
- **The player columns may be moved among the others**, and keep their place while no player is selected. The
  column of checkboxes and that of the "Remove" buttons stay at the ends.
  [2026-12-12 18:00:55](DEVLOG/DEVLOG5.md#180055-requirements-380-to-415-built)
- **A search hides, it does not remove** (drafted as Requirements 437 to 454). The recordings that do not match
  stay held; the footer bar shows shown and held, as "2/71 matches"; the averages panel takes only those shown; the
  detail pane closes when its recording is hidden. Searched: players' names, map, civilisations, the text of chat
  messages, game version, game type and team format, every word of the text in any of them, whatever its case.
  [2026-12-12 18:44:07](DEVLOG/DEVLOG5.md#184407-the-search-bars-questions-answered-and-its-draft-filled-out)
- **Hidden recordings are still acted on** (drafted as Requirements 453 to 459). "Remove selected", the exports
  and a "Custom" report take recordings that the search bar hides; the arrow keys pass over them. One recording
  held is "1/1 match". The hint of the search bar is "Search".
  [2026-12-12 18:45:33](DEVLOG/DEVLOG5.md#184533-hidden-recordings-are-still-acted-on)
- **The "Global" tab** (drafted as Requirements 460 to 500). It stands first. Its time settings hold in the
  recording list and the detail pane only: every file and the report's text give "YYYY-MM-DD", 24 hours, UTC. The
  time zone stands after the time by its commonly known name, else as "UTC +n"; whole hours only, no "UTC +0". A
  checkbox "Account for daylight savings" is ticked at first. "Verbose" writes out game types, as "Random Map",
  "APM", the team format and "N/A", and changes no file.
  [2026-12-12 19:05:44](DEVLOG/DEVLOG5.md#190544-the-questions-of-the-global-tab-answered)
- **Daylight saving time by the region of a zone's name** (drafted as Requirements 501 to 510). Europe's for CET
  and EET, North America's for AKST to AST, Australia's for AEST, New Zealand's for NZST, none for the others; a
  date in summer time carries the summer name, as "EEST". "Local" follows the computer. The checkbox is disabled
  for a choice without summer time. The days agree with the IANA time zone database. "Downloads" stays the tab shown when the Options window opens.
  [2026-12-12 19:08:09](DEVLOG/DEVLOG5.md#190809-daylight-saving-time-drafted-for-the-global-tab)
  [2026-12-12 19:11:53](DEVLOG/DEVLOG6.md#191153-the-days-of-summer-time-checked-against-the-time-zone-database)
- **"Show seconds" cuts the seconds off** (drafted as Requirements 511 to 516), not rounding. No setting of time
  changes a game length or the time of a chat message.
  [2026-12-12 19:13:10](DEVLOG/DEVLOG6.md#191310-seconds-cut-off-and-game-times-left-alone-by-the-time-settings)
- **Tabs of the Options window** (Requirements 372 to 379). "Downloads", shown when the window opens, holds the
  settings the window had; "Table" has a checkbox for each of the eleven columns, all ticked at first. A column is
  drawn only while ticked. The CSV file of "Export recordings" does not follow the checkboxes.
  [2026-12-12 16:54:40](DEVLOG/DEVLOG5.md#165440-new-columns-in-the-recording-list-and-tabs-in-the-options-window)
- **The request delay** (Requirements 323 to 337 and 720 to 723). A checkbox "Wait between each API call" in the
  Options window, directly after the 429 checkbox and unticked by default, shows a slider of 1 to 5 whole seconds,
  at first 1, its value followed by "seconds". Ticked, no request is sent before that long has passed since the
  answer to the request before it, whatever the two requests ask for. A change holds from the next request. At 1
  the slider says "1 second". Replaced: the match fetch delay, a wait between one match and the next of a fetch,
  left out after a match that had a retry wait.
  [2026-12-12 11:57:25](DEVLOG/DEVLOG5.md#115725-requirements-drafted-for-the-match-fetch-delay)
  [2026-12-12 14:27:00](DEVLOG/DEVLOG5.md#142700-the-match-fetch-delay-built-and-recordings-shown-as-they-are-fetched)
  [2026-12-12 15:48:32](DEVLOG/DEVLOG5.md#154832-the-slider-says-1-second-and-assets-is-exempt-from-rule-14)
  [2026-12-21 19:02:39](DEVLOG/DEVLOG8.md#190239-every-request-passes-one-gate-and-match-data-is-fetched-as-a-job-of-its-own)
- **Recordings shown as they are fetched** (Requirements 340 to 345). Each recording is shown in the
  recording list as soon as it is fetched, where the sort puts it. With "replace", the recordings held before go
  when the first arrives; a fetch that fetches none keeps them. The player of the profile ID is selected with the
  first recording. The message on matches with no recording still comes when the fetch ends. Built so that the
  warning of files skipped for the limit of 500 grows during the fetch, a row selected during a fetch stays
  selected, and the messages of the load before go when a fetch starts. No player is selected from the start of
  a fetch until its first recording, as Requirement 262 says.
  [2026-12-12 12:20:48](DEVLOG/DEVLOG5.md#122048-requirements-drafted-for-recordings-shown-as-they-are-fetched)
  [2026-12-12 14:27:00](DEVLOG/DEVLOG5.md#142700-the-match-fetch-delay-built-and-recordings-shown-as-they-are-fetched)
  [2026-12-12 15:48:32](DEVLOG/DEVLOG5.md#154832-the-slider-says-1-second-and-assets-is-exempt-from-rule-14)
- **Requirements 416 to 516 as built.** Arrow keys rest while a text is typed. The APM of a recording under
  ten seconds is "N/A" everywhere, CSV files and averages included. "Report player" keeps its text after its
  icon. A click with Shift or Ctrl ticks by the text of the cell, among the recordings shown only, and does
  not select. The search bar searches the brief texts. "D3" is not written out by "Verbose". The standard
  time of "Local" is the lesser of the computer's offsets of January and July.
  [2026-12-12 19:55:10](DEVLOG/DEVLOG6.md#195510-recordings-browsed-searched-and-ticked-by-value-and-dates-shown-by-the-global-tab)

## Code and files

- **Stack.** Rust, latest stable, not pinned, with egui/eframe for the GUI.
  [2026-12-06 00:03:51](DEVLOG/DEVLOG1.md#000351-the-project-set-up-and-its-requirements-drafted)
- **Two crates.** A Cargo workspace with a parser library crate, which has no GUI dependencies, and a GUI binary
  crate.
  [2026-12-06 00:03:51](DEVLOG/DEVLOG1.md#000351-the-project-set-up-and-its-requirements-drafted)
- **Own parser.** The recording format is parsed by the project's own code, not by a third-party crate.
  [2026-12-06 00:03:51](DEVLOG/DEVLOG1.md#000351-the-project-set-up-and-its-requirements-drafted)
- **Names built in.** The names of civilizations, maps and taunts are tables compiled into the application, in
  English.
  [2026-12-06 00:03:51](DEVLOG/DEVLOG1.md#000351-the-project-set-up-and-its-requirements-drafted)
- **Background parsing.** Recordings are parsed off the GUI thread, with the progress shown as "Parsing n/m".
  [2026-12-06 00:03:51](DEVLOG/DEVLOG1.md#000351-the-project-set-up-and-its-requirements-drafted)
- **Accessibility.** WCAG 2.2 AA, as far as egui and AccessKit allow. What they cannot meet is recorded in
  `.github/ACCESSIBILITY.md`.
  [2026-12-06 00:03:51](DEVLOG/DEVLOG1.md#000351-the-project-set-up-and-its-requirements-drafted)
- **Releases by hand.** A release is made by hand: the version raised in `Cargo.toml`, the tests run, the program
  built with `cargo build --release`, the commit pushed, then a GitHub Release drafted with a new tag `v<version>`
  and the portable `aoe2-rec-parser.exe` attached. There is no installer and no release workflow. Replaced: pushing
  a tag `v*` made CI build the `.exe` and attach it to a GitHub Release.
  [2026-12-06 00:03:51](DEVLOG/DEVLOG1.md#000351-the-project-set-up-and-its-requirements-drafted)
  [2026-12-09 09:59:04](DEVLOG/DEVLOG4.md#095904-releases-made-by-hand)
- **The postgame block ends the body.** An operation of kind 6 is the postgame block; the parse takes the rest of
  the body there and adds nothing to the game length.
  [2026-12-06 02:11:02](DEVLOG/DEVLOG1.md#021102-game-length-read-from-every-sample-recording)
- **Sources of the format and the names.** The layout follows aoc-mgz, checked against real recordings. Civilization
  names follow the AI constants in each header; other names follow aoc-reference-data; taunts follow the game's
  own `key-value-strings-utf8.txt`, strings 11400 to 11504. Replaced: taunts follow steamah.com.
  [2026-12-06 02:41:39](DEVLOG/DEVLOG1.md#024139-every-requirement-built-the-parser-reading-players-settings-and-chat)
  [2026-12-12 13:04:10](DEVLOG/DEVLOG5.md#130410-the-taunts-worded-as-the-game-words-them)
- **Fixed blocks read by offset.** Each fixed stretch of the header is read as one block, and its fields are taken by
  offset, so that the layout is written in one place per block.
  [2026-12-06 02:41:39](DEVLOG/DEVLOG1.md#024139-every-requirement-built-the-parser-reading-players-settings-and-chat)
- **Formatting without a file.** The code is laid out with
  `cargo fmt -- --config max_width=120,use_small_heuristics=Max`; there is no `rustfmt.toml`, to keep a place free in
  the main folder.
  [2026-12-06 02:41:39](DEVLOG/DEVLOG1.md#024139-every-requirement-built-the-parser-reading-players-settings-and-chat)

- **Folders through inline modules.** A folder of code, such as `src/fetch/` or `src/gui/dialogs/`, is declared by an
  inline module in its parent file, so that no `mod.rs` is needed (Rules 14 and 15).
  [2026-12-06 11:58:34](DEVLOG/DEVLOG1.md#115834-recordings-fetched-by-profile-id)
- **One loader for every job.** `src/gui/loader.rs` runs a job, parsing files or fetching, on its own thread; both
  report a `Progress` with its `Stage`, and both end in `Collection::accept` with the replace or add setting.
  [2026-12-06 11:58:34](DEVLOG/DEVLOG1.md#115834-recordings-fetched-by-profile-id)
- **The network passed in.** `fetch` is given the function that downloads; `getter` in `src/fetch/http.rs` is the
  real one, and the tests give a made-up server.
  [2026-12-06 11:58:34](DEVLOG/DEVLOG1.md#115834-recordings-fetched-by-profile-id)
- **Fetching apart from the limit.** The number of matches to fetch is not the limit of recordings held; each has its
  own constant.
  [2026-12-06 13:09:35](DEVLOG/DEVLOG1.md#130935-no-fallback-to-an-earlier-win-streak)
- **Requests with a body.** The function passed in takes a `Request`, an address with a JSON body or none: with a
  body it is sent by POST, as ageofempires.com's statistics need, otherwise by GET.
  [2026-12-06 13:29:45](DEVLOG/DEVLOG1.md#132945-the-number-of-matches-to-fetch-and-the-current-win-streak-built)
- **A batch for every job.** Every job ends in a `Batch`: the recordings, warnings to show, and whether the limit of
  500 held applies. `Collection::take` applies it, in place of `Collection::accept`; a win streak fetch has none.
  [2026-12-06 13:29:45](DEVLOG/DEVLOG1.md#132945-the-number-of-matches-to-fetch-and-the-current-win-streak-built)
- **The streak's match list read in pages.** aoe2companion is read 100 matches a page, until a page reaches back past
  the streak's oldest win, at most 100 pages.
  [2026-12-06 13:29:45](DEVLOG/DEVLOG1.md#132945-the-number-of-matches-to-fetch-and-the-current-win-streak-built)
- **The selected player in the collection.** `Selected`, a name and a profile ID, is kept in `Collection` with the
  selected recording, and set by a fetch's `Batch`, so that the rules for it can be tested outside the window.
  [2026-12-06 15:07:25](DEVLOG/DEVLOG1.md#150725-too-many-requests-the-player-card-and-the-winner-built)
- **Match details built by the library.** `Recording::match_rows` gives the detail pane's match details, "Winner"
  among them, so that where a row stands can be tested.
  [2026-12-06 15:07:25](DEVLOG/DEVLOG1.md#150725-too-many-requests-the-player-card-and-the-winner-built)
- **Only 429 stops a fetch.** `status_failure` in `src/fetch/http.rs` maps a status to a `Failure`; a 429 ends
  `fetch_all`, every other failure stays the error of its match.
  [2026-12-06 15:07:25](DEVLOG/DEVLOG1.md#150725-too-many-requests-the-player-card-and-the-winner-built)
- **Reports in a folder of their own.** The report's code is `src/report/`, `violations.rs` choosing the matches and
  writing the text, `writing.rs` writing the folder; the window only opens what was written.
  [2026-12-06 15:43:13](DEVLOG/DEVLOG1.md#154313-reporting-a-player-built)
- **A stored zip.** `replay_files.zip` holds its recordings without compression, so that no compressor is needed;
  each recording is read from the path kept in `Held`.
  [2026-12-06 15:43:13](DEVLOG/DEVLOG1.md#154313-reporting-a-player-built)
- **Opened by explorer.** The report's folder and the support form are opened by Windows' `explorer`, which opens an
  address in the default browser, so that no crate is added.
  [2026-12-06 15:43:13](DEVLOG/DEVLOG1.md#154313-reporting-a-player-built)
- **A Steam ID not yet known.** "Make report" waits until the Steam ID is looked up; one that cannot be found is
  written as "N/A".
  [2026-12-06 15:43:13](DEVLOG/DEVLOG1.md#154313-reporting-a-player-built)
- **The win streak given to a report.** `fetch_streak` returns the `Streak` it read in its `Batch`; `Collection`
  keeps it by profile ID, and `make_report` is given it, so that a report can ask no server.
  [2026-12-06 16:20:37](DEVLOG/DEVLOG2.md#162037-the-text-of-a-disconnect-abuse-report-built)
- **Requirements 182 and 183 read as for Elo deflation.** As the draft of Requirements 189 to 203 said; "Disconnect
  abuse" has the lines of Requirement 200. Open: question 1 of the section.
  [2026-12-06 16:20:37](DEVLOG/DEVLOG2.md#162037-the-text-of-a-disconnect-abuse-report-built)
- **No raw mouse motion.** `src/gui/main.rs` builds the event loop, with `winit` as a dependency of its own, and
  asks for no device events, so that a jittering mouse does not make the window redraw without end; the window's own
  pointer events are kept. The cure was measured, not tested, as no honest automatic test of it was found.
  [2026-12-06 13:44:17](DEVLOG/DEVLOG1.md#134417-no-redraws-while-the-window-is-left-alone)

- **A report made in steps.** `make_in_steps` in `src/report/steps.rs` makes a report in three `Step`s on a thread
  of its own, reporting each when done; `make_report` and `Report::write` share its parts, `choose`, `draft`,
  `write_zips` and `write_text`.
  [2026-12-06 23:01:34](DEVLOG/DEVLOG2.md#230134-the-report-window-a-window-of-its-own-and-every-wait-shown)
- **The waits of a fetch as stages.** `Stage::Listing` and `Stage::ReadingStreak` of `Progress` name what a fetch
  waits for before its first recording.
  [2026-12-06 23:01:34](DEVLOG/DEVLOG2.md#230134-the-report-window-a-window-of-its-own-and-every-wait-shown)
- **The save folder a `SaveIn`.** `Local`, `Downloads` or `Custom` with its folder, in `src/load.rs`, so that
  "Custom" is never without a folder; `SaveIn::folder` is the one place that turns it into a folder.
  [2026-12-07 19:50:57](DEVLOG/DEVLOG3.md#195057-the-save-folder-too-few-matches-the-player-card-cleared-and-the-retry-wait)
- **One gate for every request.** `Gate` in `http.rs` lets one request through at a time, keeps the request
  delay since the answer before it, and waits out a 429 and asks once again. A `Net` carries the gate, the function
  that makes a sender and the function that sleeps; `Window::on` takes one, which is how the tests give the window
  made-up servers. `Retry-After` is read once, where the answer comes in, into a `RetryAt`, for the message only.
  Replaced: `retrying` wrapped the download function of a fetch alone; `Window::asking`.
  [2026-12-07 19:50:57](DEVLOG/DEVLOG3.md#195057-the-save-folder-too-few-matches-the-player-card-cleared-and-the-retry-wait)
  [2026-12-21 19:02:39](DEVLOG/DEVLOG8.md#190239-every-request-passes-one-gate-and-match-data-is-fetched-as-a-job-of-its-own)
- **A match data fetch is a job of `loader.rs`.** `fetch_match_data` in `match_data.rs` runs as a fetch does, and
  a job ends as a `Done`: a batch loaded, or a match data fetch ended. Replaced: a thread of its own that asked
  after every load, in `site_asker.rs`.
  [2026-12-21 19:02:39](DEVLOG/DEVLOG8.md#190239-every-request-passes-one-gate-and-match-data-is-fetched-as-a-job-of-its-own)
- **Smaller code before a new test.** Where mutator's fault goes unnoticed, the code is first made to have no
  such place; a test is added only for what is left. So a column moved or widened is one `Choice::Arrange`, the
  CRC table is made at first use, and the notice is made in `noticed` alone.
  [2026-12-21 19:02:39](DEVLOG/DEVLOG8.md#190239-every-request-passes-one-gate-and-match-data-is-fetched-as-a-job-of-its-own)
- **A function that only tests called is removed when the tests can do without it:** `Step::working` and
  `load_decided`. `Window::with`, `Window::on` and `Window::starting_in` stay, as the way tests reach the window.
  [2026-12-21 19:02:39](DEVLOG/DEVLOG8.md#190239-every-request-passes-one-gate-and-match-data-is-fetched-as-a-job-of-its-own)
- **The least of 5 in `make_in_steps` only.** "Make report" runs it; `make_report`, which only the tests use, keeps
  taking any number, so that the text can be tested with one or two matches.
  [2026-12-07 19:50:57](DEVLOG/DEVLOG3.md#195057-the-save-folder-too-few-matches-the-player-card-cleared-and-the-retry-wait)
- **Files that are not code in `assets/`.** The icon is `assets/aoe2-rec-parser.ico`, of one size, 32 pixels; it
  is put into the program file by `build.rs` with `winresource`, a build dependency, and shown by every window.
  [2026-12-07 20:27:40](DEVLOG/DEVLOG3.md#202740-the-icon-moved-to-assets)
- **A line with a link is a `Linked`.** Its words and its address are written once, in `src/lib.rs`, for the window
  and the tests alike.
  [2026-12-07 20:39:33](DEVLOG/DEVLOG3.md#203933-the-help-menu-the-icons-and-a-smaller-report-window)
- **The build script in `build/`.** `Cargo.toml`'s `build` names `build/resources.rs`, as the main folder is full.
  [2026-12-07 20:39:33](DEVLOG/DEVLOG3.md#203933-the-help-menu-the-icons-and-a-smaller-report-window)
- **The report window opens at 800 by 650 points**, smaller, as asked, against Requirement 227 as it stands. Open:
  question 1 of the section.
  [2026-12-07 20:39:33](DEVLOG/DEVLOG3.md#203933-the-help-menu-the-icons-and-a-smaller-report-window)
- **The external icon after the text, and none for "Make report"**, as proposed at 20:28:39. It is a third of the
  text's height, at the top of the line, like an apostrophe; no requirement says so.
  [2026-12-07 20:39:33](DEVLOG/DEVLOG3.md#203933-the-help-menu-the-icons-and-a-smaller-report-window)
  [2026-12-07 21:04:37](DEVLOG/DEVLOG3.md#210437-the-external-icon-a-quarter-of-its-size-raised-like-an-apostrophe)
  [2026-12-07 21:11:34](DEVLOG/DEVLOG3.md#211134-the-external-icon-a-third-of-its-size-and-the-thanks-of-about-drafted)
- **A line of several links is a list of `Linked` parts**, as the thanks of "About" link both aoc-mgz and the
  aoe2companion API, the latter to https://github.com/denniske/aoe2companion-api, built before its requirement.
  [2026-12-07 21:57:16](DEVLOG/DEVLOG3.md#215716-the-source-and-the-thanks-in-about)
- **A fetch tells what it does.** `fetch` and `fetch_streak` are given a `Tell` and tell it a `Told`: the
  progress, the start of each match, and each recording as it is fetched. The `Batch` still holds every recording;
  `Collection::take` leaves out those that arrived. The pause between matches is slept by the window's job, not by
  the library, which only says how long through `Pacing`.
  [2026-12-12 14:27:00](DEVLOG/DEVLOG5.md#142700-the-match-fetch-delay-built-and-recordings-shown-as-they-are-fetched)
- **One type for bounded numbers.** `FetchCount` and `FetchDelay` are both `Bounded` in `src/fetch/count.rs`.
  [2026-12-12 14:27:00](DEVLOG/DEVLOG5.md#142700-the-match-fetch-delay-built-and-recordings-shown-as-they-are-fetched)
- **The layouts of older save versions follow aoc-mgz.** Where no recording was at hand, the header is read as
  github.com/happyleavesaoc/aoc-mgz reads it. A recording older than 26.16 holds no date played and shows "N/A" as its date played.
  The text that ends the newest slots is read when it is there, as it is not known from which save version it is.
  [2026-12-12 16:14:43](DEVLOG/DEVLOG5.md#161443-recordings-of-older-save-versions-are-read)
  [2026-12-12 16:23:20](DEVLOG/DEVLOG5.md#162320-recordings-older-than-2616-are-read-and-three-more-drafts)
- **Columns in `src/table/columns.rs`.** `Column` moved there from `src/load.rs`, which neared 400 lines; `src/`
  already held 7 files, so the file got a folder of its own. A cell is a `Cell`, text with an `Icon` or none.
  [2026-12-12 16:54:40](DEVLOG/DEVLOG5.md#165440-new-columns-in-the-recording-list-and-tabs-in-the-options-window)
- **The pictures of `assets/` are built into the program.** The nine icons of `assets/ui/` are named in
  `src/table/pictures.rs`; the pictures of `assets/maps/` and `assets/civs/` are shrunk to 64 pixels by
  `build/resources.rs`, with the build dependency `image`, as the 193 maps weigh 54 MB as they are. Replaced: five
  icons read by `ICONS` in `columns.rs`.
  [2026-12-12 16:54:40](DEVLOG/DEVLOG5.md#165440-new-columns-in-the-recording-list-and-tabs-in-the-options-window)
  [2026-12-12 18:00:55](DEVLOG/DEVLOG5.md#180055-requirements-380-to-415-built)
- **The recording list stays a grid of egui.** Moving and widening columns is drawn in `list.rs` itself: a heading
  senses a drag, and the gap after each column is a border to drag. No table of `egui_extras` was added.
  [2026-12-12 18:00:55](DEVLOG/DEVLOG5.md#180055-requirements-380-to-415-built)
- **The order and widths of the columns are part of `Options`**, as `Arrangement`, and so kept as every setting is.
  [2026-12-12 18:00:55](DEVLOG/DEVLOG5.md#180055-requirements-380-to-415-built)
- **Icons in `assets/icons/`.** The build and `icons.rs` read the two icons there.
  [2026-12-12 14:27:00](DEVLOG/DEVLOG5.md#142700-the-match-fetch-delay-built-and-recordings-shown-as-they-are-fetched)
- **`assets/` is exempt from Rule 14.** Its folders may hold more than 7 files, as `documentation/DEVLOG/` may;
  `check-rules.sh` leaves both out of its count.
  [2026-12-12 15:48:32](DEVLOG/DEVLOG5.md#154832-the-slider-says-1-second-and-assets-is-exempt-from-rule-14)
- **`chrono` for the computer's time zone.** The only use of the crate is "Local" in `src/table/clock.rs`;
  the summer time of the named time zones is computed in that file from the rules of the requirements.
  [2026-12-12 19:55:10](DEVLOG/DEVLOG6.md#195510-recordings-browsed-searched-and-ticked-by-value-and-dates-shown-by-the-global-tab)
- **`Global` gives the cells shown; files do not pass through it.** The recording list and the detail pane
  ask `Global`; CSV files and reports ask `Column::cell` and `PlayedAt`, so no choice can change a file.
  [2026-12-12 19:55:10](DEVLOG/DEVLOG6.md#195510-recordings-browsed-searched-and-ticked-by-value-and-dates-shown-by-the-global-tab)
- **No tool takes more than 30 GB of the drive.** A run of mutator grew `target/` to 75 GB. Build junk is moved
  to `deletion/`, and the project's folder stays at 1 GB at most.
  [2026-12-12 20:38:17](DEVLOG/DEVLOG6.md#203817-the-search-bar-keeps-the-keyboard-when-the-detail-pane-disappears-and-the-build-folder-emptied)
- **Old results of mutator are junk.** Results in `.metrics/mutate` that name modules no longer there are moved
  to `deletion/`, as the coverage build of crapper is.
  [2026-12-20 13:12:12](DEVLOG/DEVLOG7.md#131212-old-mutator-results-moved-to-deletion)
- **The search bar has a fixed `Id`.** With an automatic one it lost the keyboard when the detail pane went.
  [2026-12-12 20:38:17](DEVLOG/DEVLOG6.md#203817-the-search-bar-keeps-the-keyboard-when-the-detail-pane-disappears-and-the-build-folder-emptied)
- **The build folder may stand outside the project.** The tests were built with `CARGO_TARGET_DIR` set to a folder
  outside it, to keep the project's folder under 1 GB; whether this stays is asked.
  [2026-12-15 12:49:31](DEVLOG/DEVLOG6.md#124931-export-raw-text-the-game-length-filter-and-the-outcome-from-ageofempirescom-built)

## Tests

- **A fault of mutator counts as noticed only when a test failed.** mutator is given `src` alone and a test
  command that puts `build/resources.rs` into its copy; without it the copy does not compile and every fault is
  reported as noticed. New tests are numbered before the rule tests, which stay last.
  [2026-12-21 19:02:39](DEVLOG/DEVLOG8.md#190239-every-request-passes-one-gate-and-match-data-is-fetched-as-a-job-of-its-own)
- **No file times compared with the clock.** A test that asks whether a file was written writes into a folder new to
  its run and checks that the file is there, as Windows stamps files from a coarser clock than `SystemTime::now()`.
  [2026-12-07 16:52:17](DEVLOG/DEVLOG3.md#165217-the-report-text-names-each-zip-file)
- **One test per real sample.** Each recording in `temp/` has its own ignored test of its date played and length.
  [2026-12-06 02:11:02](DEVLOG/DEVLOG1.md#021102-game-length-read-from-every-sample-recording)
- **Synthetic fixtures only.** No real recording is committed, because real recordings hold players' names and profile
  IDs. Tests against real recordings in the gitignored `temp/` are marked `#[ignore]` and run only locally.
  [2026-12-06 00:03:51](DEVLOG/DEVLOG1.md#000351-the-project-set-up-and-its-requirements-drafted)

- **Test targets named for their order.** A test file in a folder of `tests/` is a `[[test]]` in `Cargo.toml`, named
  so that it runs where its numbers belong: the tests of fetching are `recordings_fetched`, between `recordings` and
  `rules`.
  [2026-12-06 11:58:34](DEVLOG/DEVLOG1.md#115834-recordings-fetched-by-profile-id)

- **Three-digit test numbers.** A test's name starts with its number in three digits, `test_001_`, so that the
  order of names within a file is the order of numbers.
  [2026-12-06 12:38:15](DEVLOG/DEVLOG1.md#123815-ticked-recordings-a-choice-of-where-to-open-from-and-the-selected-player)
- **A window's text is tested where it is drawn.** Test 13 takes in the Help windows' code from `src/gui/dialogs/`
  and draws it with egui and no screen, checking that no two rows of text overlap in "Support" or "About".
  [2026-12-08 14:15:59](DEVLOG/DEVLOG3.md#141559-no-text-overlapping-in-the-help-windows)
- **A test, since removed, read two players without a team.** Three would now be "Free for all" (Requirement 380).
  [2026-12-12 18:00:55](DEVLOG/DEVLOG5.md#180055-requirements-380-to-415-built)
- **A test that waits must wait for what is not yet shown.** `broken` in `window_drawn.rs` waits for "Dismiss
  errors"; "0 matches" was shown before the load ended, so Test 117 failed once when the machine was slow.
  [2026-12-12 18:00:55](DEVLOG/DEVLOG5.md#180055-requirements-380-to-415-built)
- **No test for Requirement 500.** A report's text is made without the choice of labels, so a test of it
  could not fail.
  [2026-12-12 19:55:10](DEVLOG/DEVLOG6.md#195510-recordings-browsed-searched-and-ticked-by-value-and-dates-shown-by-the-global-tab)

## Documents

- **A day split only past 1000 lines.** A day that alone passes 1000 lines goes on in the next part from one of its
  sections (Rule 22 as amended); `check-rules.sh` allows it at the end of one part and the start of the next.
  [2026-12-06 16:06:59](DEVLOG/DEVLOG2.md#160659-a-day-longer-than-a-part-and-the-win-streak-kept-while-the-application-runs)
- **README.md tells how to compile.** Its chapter "Compilation", after "Usage", gives the steps to clone the
  repository, run the tests and build the release binary.
  [2026-12-09 10:18:17](DEVLOG/DEVLOG4.md#101817-readmemd-tells-how-to-compile)
- **Drafts of requirements in their own file.** Requirements drafted and not yet in `REQUIREMENTS.md` are kept in
  `documentation/draft_REQUIREMENTS.md`, and taken out of it once moved. The file is made when it does not exist, and
  a draft has a number that goes on from the last requirement, never a letter.
  [2026-12-09 10:32:46](DEVLOG/DEVLOG4.md#103246-the-custom-report-answered-and-the-drafts-in-draft_requirementsmd)
  [2026-12-15 11:31:09](DEVLOG/DEVLOG6.md#113109-the-drafted-requirements-kept-in-draft_requirementsmd-and-numbered)
- **Buttons and their tooltips.** A button is what performs an action when clicked; what only opens a menu, such as
  "File" or "Open", is not one. A disabled button shows no tooltip. Two drafted requirements cover every tooltip:
  a button has one on hover, and it is a simple sentence starting with a verb in the imperative. Replaced: each
  button's tooltip text as a requirement of its own.
  [2026-12-09 10:38:50](DEVLOG/DEVLOG4.md#103850-the-fetch-choice-kept-with-the-options-and-what-a-button-is)
  [2026-12-09 10:41:54](DEVLOG/DEVLOG4.md#104154-the-default-fetch-choice-and-the-text-of-each-tooltip-drafted)
  [2026-12-09 10:43:32](DEVLOG/DEVLOG4.md#104332-two-requirements-for-tooltips)
- **Drafts built before they are requirements.** Drafted requirements may be built when asked; their tests name them
  "Draft Req." until they are in `REQUIREMENTS.md`.
  [2026-12-09 10:54:52](DEVLOG/DEVLOG4.md#105452-the-kind-of-matches-to-fetch-the-custom-report-and-tooltips-built)
- **What opens a window or a dialog is a button.** "Fetch by profile ID", "Options", "Report player", "Support",
  "About", "Local", "Previous downloads" and "Explore..." have tooltips; the link "Contact Support" has none.
  [2026-12-09 10:54:52](DEVLOG/DEVLOG4.md#105452-the-kind-of-matches-to-fetch-the-custom-report-and-tooltips-built)
- **A profile ID that is not a `u32` is no profile ID.** A player listed with profile ID -1 is left out of the match's
  profile IDs, and the match is fetched.
  [2026-12-09 12:46:37](DEVLOG/DEVLOG4.md#124637-a-player-listed-with-profile-id--1-is-passed-over)
- **A taunt with no known text keeps the chat line's message.** Requirement 74's "number (text)" form is used only for
  a taunt number the table of taunts knows.
  [2026-12-09 12:59:26](DEVLOG/DEVLOG4.md#125926-a-taunt-shown-as-its-text-in-brackets-after-its-number)
- **A cancel stops every later request of a fetch.** `cancellable` refuses each request after "Cancel Fetch" with
  `Failure::Cancelled`; a download under way is let finish and its recording kept.
  [2026-12-09 13:07:26](DEVLOG/DEVLOG4.md#130726-cancel-fetch-shown-for-the-whole-fetch)
- **"Cancel Fetch" is shown for every stage of a fetch.** Listing, reading the streak, fetching and waiting alike.
  [2026-12-09 13:07:26](DEVLOG/DEVLOG4.md#130726-cancel-fetch-shown-for-the-whole-fetch)
- **The window is part of the library.** `src/gui/` is the library's module `gui`; only `src/gui/main.rs` is the
  program, so that the tests' runs of the window count for crapper.
  [2026-12-09 13:36:42](DEVLOG/DEVLOG4.md#133642-every-function-under-crap-10-the-window-drawn-by-the-tests)
- **The window is tested through a window driver.** `tests/gui/driver.rs` draws it with no screen and clicks texts.
  [2026-12-09 13:36:42](DEVLOG/DEVLOG4.md#133642-every-function-under-crap-10-the-window-drawn-by-the-tests)
- **What a test cannot click is split, not tested.** A native file dialog, the network or closing the window: such a
  choice goes in a table, as `FILE_ITEMS` and `SOURCES`, so that its function has no branch.
  [2026-12-09 13:36:42](DEVLOG/DEVLOG4.md#133642-every-function-under-crap-10-the-window-drawn-by-the-tests)
