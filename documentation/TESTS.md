# Tests

This project strives to have sensible testing. The goal is not to have 100% test coverage but to have tests which _sufficiently_ ensure the functional completeness, functional correctness, maintainability, and accessibility of aoe2-rec-parser. For more guidelines on software quality and accessibility, see [ISO/IEC 25010:2011](https://cdn.standards.iteh.ai/samples/35733/2ca18b477b7845a5b8cae39d6de0c098/ISO-IEC-25010-2011.pdf), [ISO/IEC 25010:2023](https://cdn.standards.iteh.ai/samples/78176/13ff8ea97048443f99318920757df124/ISO-IEC-25010-2023.pdf) and [WCAG 2.2](https://www.w3.org/TR/WCAG22/).

This document lists each test, its purpose, and in which test file it resides. This document is an effort to mitigate redundant tests and ensure test quality. It is intended as an aid in the trouble-shooting of potential false positives.

Test descriptions must remain brief and parameters (eg. Purpose) may not exceed 120 characters. Tests are ordered in order of their execution.

The test report names each test by its number here, such as "Test 15 failed": a test's number is its place in the order
the tests run. So when a test is added, removed or moved, renumber this document to match.

<!--
Each test has an entry of this form, after the table of contents, in the order the tests run:

## Test N

### File residence:
`path/to/test_file`, lines 24-26

### Purpose:
Verify that ... (Req. 3, 4).

### Assertion expectation:
What must hold for the test to pass.
-->

## Table of contents per category


Functional completeness & correctness tests:

- [Test 1](#test-1): no averages with one recording held
- [Test 2](#test-2): the mean length is shown
- [Test 3](#test-3): players are recognised by profile ID
- [Test 4](#test-4): AI players are left out of averages
- [Test 5](#test-5): a player in every recording is chosen
- [Test 6](#test-6): a chosen player's mean APM is shown
- [Test 7](#test-7): no pooled APM with a chosen player
- [Test 8](#test-8): pooled APM without a chosen player
- [Test 9](#test-9): a player in several recordings can be picked
- [Test 10](#test-10): a picked player is chosen
- [Test 11](#test-11): a chosen player's win rate is shown
- [Test 12](#test-12): win rates leave out games without a winner
- [Test 13](#test-13): recordings export one row each
- [Test 14](#test-14): players export one row each
- [Test 15](#test-15): exported values are separated by commas
- [Test 16](#test-16): exports start with a byte order mark
- [Test 17](#test-17): the text of Support
- [Test 18](#test-18): the link of Support
- [Test 19](#test-19): Donate opens Ko-fi
- [Test 20](#test-20): About's first line
- [Test 21](#test-21): About's second line
- [Test 22](#test-22): About's third line
- [Test 23](#test-23): the link of the Game Content Usage Rules
- [Test 24](#test-24): About shows the program's version
- [Test 25](#test-25): About's source line
- [Test 26](#test-26): the link of the source
- [Test 27](#test-27): About's thanks
- [Test 28](#test-28): the link of aoc-mgz
- [Test 29](#test-29): no text of the Help windows overlaps
- [Test 30](#test-30): the map is named
- [Test 31](#test-31): the game type is shown
- [Test 32](#test-32): the team format counts AI players
- [Test 33](#test-33): players without a team each make a team
- [Test 34](#test-34): a ranked game is shown as ranked
- [Test 35](#test-35): the victory condition is shown
- [Test 36](#test-36): the starting age is shown
- [Test 37](#test-37): the starting resources are shown
- [Test 38](#test-38): the population limit is shown
- [Test 39](#test-39): the game speed is shown as a number
- [Test 40](#test-40): the map size is shown
- [Test 41](#test-41): the reveal map setting is shown
- [Test 42](#test-42): the AI difficulty is shown
- [Test 43](#test-43): locked teams are shown
- [Test 44](#test-44): locked speed is shown
- [Test 45](#test-45): the treaty length is shown
- [Test 46](#test-46): allowed cheats are shown
- [Test 47](#test-47): the full tech tree setting is shown
- [Test 48](#test-48): a ranked game shows no settings
- [Test 49](#test-49): an unknown value is shown as N/A
- [Test 50](#test-50): the players are grouped by team
- [Test 51](#test-51): a player's colour has a swatch
- [Test 52](#test-52): a player's colour is named
- [Test 53](#test-53): a player's name is read
- [Test 54](#test-54): a player's civilization is named
- [Test 55](#test-55): a player's rating is read
- [Test 56](#test-56): a player's profile ID is read
- [Test 57](#test-57): APM is commands per real-time minute
- [Test 58](#test-58): a player's outcome is shown
- [Test 59](#test-59): chat that a player sent is shown
- [Test 60](#test-60): a chat message shows when it was sent
- [Test 61](#test-61): a chat message shows its sender
- [Test 62](#test-62): chat on channel 1 was sent to all
- [Test 63](#test-63): chat on channel 0 was sent to the team
- [Test 64](#test-64): chat to one player names that player
- [Test 65](#test-65): a taunt is shown as its text in brackets after its number
- [Test 66](#test-66): chat before the game started is left out
- [Test 67](#test-67): notices written by the game are left out
- [Test 68](#test-68): the selected player's name is shown
- [Test 69](#test-69): the selected player's profile ID is shown
- [Test 70](#test-70): the selected player's Steam ID is shown
- [Test 71](#test-71): a Steam ID not found is N/A
- [Test 72](#test-72): the player card with no player says so
- [Test 73](#test-73): "Winner" is shown after "Ranked"
- [Test 74](#test-74): a winning team of one shows the player
- [Test 75](#test-75): a winning team of more shows its number
- [Test 76](#test-76): no recorded winner is "N/A"
- [Test 77](#test-77): the first sample gives its date and length
- [Test 78](#test-78): the second sample gives its date and length
- [Test 79](#test-79): the third sample gives its date and length
- [Test 80](#test-80): date played is read from the recording
- [Test 81](#test-81): date played is shown as ISO date and time in UTC
- [Test 82](#test-82): game length is the in-game time of every sync
- [Test 83](#test-83): game length is shown as hh:mm:ss
- [Test 84](#test-84): a file that fails is named with the reason
- [Test 85](#test-85): the valid files of a drop load when others fail
- [Test 86](#test-86): a drop that loads nothing keeps the recordings held
- [Test 87](#test-87): a recording that ends in a postgame block gives its length
- [Test 88](#test-88): several recordings load together
- [Test 89](#test-89): at most 500 recordings are held
- [Test 90](#test-90): skipped recordings are named
- [Test 91](#test-91): new recordings can be added
- [Test 92](#test-92): new recordings replace by default
- [Test 93](#test-93): loading shows its progress
- [Test 94](#test-94): the window has its title
- [Test 95](#test-95): Clear removes every recording
- [Test 96](#test-96): the recording list has its columns
- [Test 97](#test-97): Drop/Disconnect without a recorded winner
- [Test 98](#test-98): a column heading sorts the list
- [Test 99](#test-99): the same heading again reverses the sort
- [Test 100](#test-100): Remove takes one recording away
- [Test 101](#test-101): the footer bar shows the number of matches
- [Test 102](#test-102): the footer bar shows one match in the singular
- [Test 103](#test-103): an unticked checkbox ticks
- [Test 104](#test-104): a ticked checkbox unticks
- [Test 105](#test-105): Remove selected removes the ticked recordings
- [Test 106](#test-106): Remove selected is disabled while nothing is ticked
- [Test 107](#test-107): the savegame folder is found
- [Test 108](#test-108): the selected player stays selected
- [Test 109](#test-109): "Dismiss errors" removes the load errors
- [Test 110](#test-110): "Dismiss errors" removes the skipped warning
- [Test 111](#test-111): a load error is a message to dismiss
- [Test 112](#test-112): the selected player cleared on opening
- [Test 113](#test-113): the selected player cleared by Clear
- [Test 114](#test-114): the selected player cleared as a fetch starts
- [Test 115](#test-115): Downloads saves in downloads
- [Test 116](#test-116): Local saves in the savegame folder
- [Test 117](#test-117): Custom saves in its folder
- [Test 118](#test-118): Downloads by default
- [Test 119](#test-119): Local with no savegame folder says so
- [Test 120](#test-120): the match list asked for is that of ranked 1v1 Random Map
- [Test 121](#test-121): as many matches as the number to fetch
- [Test 122](#test-122): matches of other leaderboards are left out
- [Test 123](#test-123): matches with no recorded winner are fetched
- [Test 124](#test-124): another player's recording when the player's is missing
- [Test 125](#test-125): a match with no recording is named
- [Test 126](#test-126): fetching shows its progress
- [Test 127](#test-127): an unreadable match list says why
- [Test 128](#test-128): an empty match list says so
- [Test 129](#test-129): each recording fetched is saved in downloads
- [Test 130](#test-130): the number to fetch is 50 at first
- [Test 131](#test-131): the number to fetch is at least 1
- [Test 132](#test-132): the number to fetch is at most 100
- [Test 133](#test-133): a number typed below 1 is 1
- [Test 134](#test-134): a number typed above 100 is 100
- [Test 135](#test-135): "+" raises the number by 1
- [Test 136](#test-136): "-" lowers the number by 1
- [Test 137](#test-137): the number to fetch is kept as saved
- [Test 138](#test-138): too many requests stops the fetch
- [Test 139](#test-139): too many requests says so
- [Test 140](#test-140): recordings before a 429 are kept
- [Test 141](#test-141): a 429 names the matches not fetched
- [Test 142](#test-142): a fetch selects the profile ID's player
- [Test 143](#test-143): a fetched player's name is ageofempires.com's
- [Test 144](#test-144): no name on ageofempires.com is "N/A"
- [Test 145](#test-145): HTTP status 429 is too many requests
- [Test 146](#test-146): a failed fetch selects its player
- [Test 147](#test-147): a fetch says it reads the match list
- [Test 148](#test-148): waiting and retrying is on by default
- [Test 149](#test-149): a recording is asked for again after a 429
- [Test 150](#test-150): the match list is asked for again after a 429
- [Test 151](#test-151): the wait of a Retry-After of seconds
- [Test 152](#test-152): the wait until a Retry-After date
- [Test 153](#test-153): 60 seconds without Retry-After
- [Test 154](#test-154): the wait shows the seconds left
- [Test 155](#test-155): a cancelled wait keeps the recordings fetched
- [Test 156](#test-156): a 429 again after the wait stops the fetch
- [Test 157](#test-157): unticked, a 429 is not waited out
- [Test 158](#test-158): a Retry-After date in the message
- [Test 159](#test-159): the end of a Retry-After of seconds in the message
- [Test 160](#test-160): the streak is as long as ageofempires.com says
- [Test 161](#test-161): every match of the streak is fetched
- [Test 162](#test-162): no win streak is told
- [Test 163](#test-163): a streak is held beyond the limit
- [Test 164](#test-164): a loss within the streak is named
- [Test 165](#test-165): a loss within the streak asks for a check
- [Test 166](#test-166): a loss within the streak does not stop it
- [Test 167](#test-167): the win streak read is kept
- [Test 168](#test-168): a win streak fetch says it reads the streak
- [Test 169](#test-169): a report takes only the player's recordings
- [Test 170](#test-170): Elo deflation takes ranked matches only
- [Test 171](#test-171): Elo deflation takes matches under 10 minutes
- [Test 172](#test-172): Elo deflation takes the player's losses only
- [Test 173](#test-173): Disconnect abuse takes matches with no winner
- [Test 174](#test-174): no violating match says so
- [Test 175](#test-175): the folder is named after name and profile ID
- [Test 176](#test-176): a player with no name gives the profile ID
- [Test 177](#test-177): forbidden characters become "_"
- [Test 178](#test-178): the folder holds report.txt
- [Test 179](#test-179): report.txt starts with the subject
- [Test 180](#test-180): the body names the reported player
- [Test 181](#test-181): the body has a line for each match
- [Test 182](#test-182): each match's line is its date played
- [Test 183](#test-183): the matches are listed oldest first
- [Test 184](#test-184): replay_files.zip holds each recording
- [Test 185](#test-185): a report made again replaces the files
- [Test 186](#test-186): a Steam ID not known is left out
- [Test 187](#test-187): a name not known is left out
- [Test 188](#test-188): disconnect abuse tells of the win streak
- [Test 189](#test-189): no win streak known tells of none
- [Test 190](#test-190): disconnect abuse ends with the code of conduct
- [Test 191](#test-191): the disconnects within the streak are told
- [Test 192](#test-192): with no win streak, the disconnects are told
- [Test 193](#test-193): only disconnects within the streak are taken
- [Test 194](#test-194): a disconnect's line names match, date and file
- [Test 195](#test-195): a match ID not known is left out
- [Test 196](#test-196): the subject is the choice
- [Test 197](#test-197): the body starts with the player
- [Test 198](#test-198): the zip files hold each recording
- [Test 199](#test-199): no zip file passes 50 000 000 bytes
- [Test 200](#test-200): a zip file takes recordings while they fit
- [Test 201](#test-201): zip files filled oldest first
- [Test 202](#test-202): zip files no longer made are removed
- [Test 203](#test-203): more than 5 zip files are warned of
- [Test 204](#test-204): disconnect abuse names each zip file
- [Test 205](#test-205): the first progress line
- [Test 206](#test-206): the second progress line
- [Test 207](#test-207): the third progress line
- [Test 208](#test-208): the progress lines in order
- [Test 209](#test-209): finding the matches is done first
- [Test 210](#test-210): the zip step is done once the zip is written
- [Test 211](#test-211): the draft step is done once the body is made
- [Test 212](#test-212): fewer than 5 matches are not enough data
- [Test 213](#test-213): fewer than 5 matches make no report
- [Test 214](#test-214): disconnect abuse takes ranked matches only
- [Test 215](#test-215): custom takes the ticked recordings
- [Test 216](#test-216): custom names the zip files
- [Test 217](#test-217): custom lists each match
- [Test 218](#test-218): custom needs no 5 matches
- [Test 219](#test-219): custom with nothing ticked says so
- [Test 220](#test-220): custom writes an empty subject
- [Test 221](#test-221): custom leaves the subject empty
- [Test 222](#test-222): the tooltip of elo deflation
- [Test 223](#test-223): the tooltip of disconnect abuse
- [Test 224](#test-224): the tooltip of custom
- [Test 225](#test-225): ranked 1v1 by default
- [Test 226](#test-226): the kind of matches is kept as saved
- [Test 227](#test-227): any asks for every leaderboard
- [Test 228](#test-228): any fetches every leaderboard
- [Test 229](#test-229): any with no matches says so
- [Test 230](#test-230): a profile ID of -1 does not stop a fetch (regression)
- [Test 231](#test-231): a cancelled fetch keeps what it fetched
- [Test 232](#test-232): a cancelled fetch asks for no more recordings
- [Test 233](#test-233): clear removes every recording
- [Test 234](#test-234): open shows where to open from
- [Test 235](#test-235): fetch by profile ID shows its window
- [Test 236](#test-236): "+" raises the number to fetch
- [Test 237](#test-237): "-" lowers the number to fetch
- [Test 238](#test-238): a heading click sorts the list
- [Test 239](#test-239): a second heading click reverses the sort
- [Test 240](#test-240): "Remove" removes its row
- [Test 241](#test-241): "Remove selected" removes the ticked
- [Test 242](#test-242): a selected row is shown in the detail pane
- [Test 243](#test-243): a file not loaded is named
- [Test 244](#test-244): "Dismiss errors" removes the messages
- [Test 245](#test-245): Ctrl+O shows where to open from
- [Test 246](#test-246): "Options" shows its window
- [Test 247](#test-247): a picked player is counted

Maintainability tests:

- [Test 248](#test-248): no function is longer than 60 lines
- [Test 249](#test-249): the code has no comments

## Test 1

### File residence:
`tests/averaging.rs`, lines 23-26

### Purpose:
Verify that the averages panel is shown only while two or more recordings are held (Req. 77).

### Assertion expectation:
With one recording held there are no averages to show.

## Test 2

### File residence:
`tests/averaging.rs`, lines 28-32

### Purpose:
Verify that the averages panel shows the mean length of the games held (Req. 78).

### Assertion expectation:
Games of 60 s and 120 s give a mean length of 90 s.

## Test 3

### File residence:
`tests/averaging.rs`, lines 34-40

### Purpose:
Verify that players are recognised across recordings by their profile ID, not their name (Req. 79).

### Assertion expectation:
A player renamed between two recordings is still one chosen player: 2 chosen players, not 1.

## Test 4

### File residence:
`tests/averaging.rs`, lines 42-47

### Purpose:
Verify that AI players are left out of every average (Req. 80).

### Assertion expectation:
With an AI player in both recordings, only `Alice` is chosen.

## Test 5

### File residence:
`tests/averaging.rs`, lines 49-53

### Purpose:
Verify that every player who occurs in every recording held is a chosen player (Req. 81).

### Assertion expectation:
Alice, in both recordings, is chosen; Bob and Carol, in one each, are not.

## Test 6

### File residence:
`tests/averaging.rs`, lines 55-59

### Purpose:
Verify that the averages panel shows each chosen player's mean APM (Req. 82).

### Assertion expectation:
APMs of 1 and 3 give a mean APM of 2.0.

## Test 7

### File residence:
`tests/averaging.rs`, lines 61-65

### Purpose:
Verify that pooled APM is not shown when there is a chosen player (Req. 83).

### Assertion expectation:
With two chosen players, `pooled_apm` is `None`.

## Test 8

### File residence:
`tests/averaging.rs`, lines 67-72

### Purpose:
Verify that pooled APM is shown when there is no chosen player (Req. 84).

### Assertion expectation:
Four players with APMs 1, 2, 1 and 0 and no player in both recordings give a pooled APM of 1.0.

## Test 9

### File residence:
`tests/averaging.rs`, lines 74-80

### Purpose:
Verify that the user can pick a player who occurs in more than one recording held (Req. 85).

### Assertion expectation:
Of three recordings, Alice and Carol (2 recordings each) can be picked; Bob and Dan (1 each) cannot.

## Test 10

### File residence:
`tests/averaging.rs`, lines 82-87

### Purpose:
Verify that a player the user picks is a chosen player (Req. 86).

### Assertion expectation:
Bob, in 2 of 3 recordings and picked by profile ID 1002, is chosen.

## Test 11

### File residence:
`tests/averaging.rs`, lines 89-93

### Purpose:
Verify that the averages panel shows each chosen player's win rate (Req. 87).

### Assertion expectation:
One win and one loss give a win rate of 0.5.

## Test 12

### File residence:
`tests/averaging.rs`, lines 95-99

### Purpose:
Verify that a win rate leaves out the recordings that have no recorded winner (Req. 88).

### Assertion expectation:
One win and one game without a recorded winner give a win rate of 1.0.

## Test 13

### File residence:
`tests/exporting.rs`, lines 15-18

### Purpose:
Verify that "Export recordings" writes one row for each recording held (Req. 89).

### Assertion expectation:
Two recordings give 3 lines: the headings and 2 rows.

## Test 14

### File residence:
`tests/exporting.rs`, lines 20-23

### Purpose:
Verify that "Export players" writes one row for each player in each recording held (Req. 90).

### Assertion expectation:
Two recordings of 2 players each give 5 lines: the headings and 4 rows.

## Test 15

### File residence:
`tests/exporting.rs`, lines 25-29

### Purpose:
Verify that an exported CSV file separates values with commas (Req. 92).

### Assertion expectation:
The row is `"a,b",1970-01-01 00:00:00 UTC,Arabia,00:00:01,1v1,RM,Unranked,Yes`, the comma in the name quoted.

## Test 16

### File residence:
`tests/exporting.rs`, lines 31-34

### Purpose:
Verify that an exported CSV file is UTF-8 with a byte order mark (Req. 93).

### Assertion expectation:
The text starts with U+FEFF.

## Test 17

### File residence:
`tests/help/help_menu.rs`, lines 6-13

### Purpose:
Verify that "Support" shows its text (Req. 280).

### Assertion expectation:
`SUPPORT.text()` is the text of Requirement 280, word for word.

## Test 18

### File residence:
`tests/help/help_menu.rs`, lines 15-18

### Purpose:
Verify that "nordenbrink.fi/contact" links its page (Req. 281).

### Assertion expectation:
`SUPPORT`'s link is `nordenbrink.fi/contact`, to `https://nordenbrink.fi/contact`.

## Test 19

### File residence:
`tests/help/help_menu.rs`, lines 20-23

### Purpose:
Verify that "Donate" opens the Ko-fi page (Req. 284).

### Assertion expectation:
`DONATE` is `https://ko-fi.com/hjoerleif`.

## Test 20

### File residence:
`tests/help/help_menu.rs`, lines 25-28

### Purpose:
Verify that "About" starts with the name and version (Req. 285).

### Assertion expectation:
The first line of `about()` starts with `AoE2 Rec Parser, version `; Test 24 checks the version itself.

## Test 21

### File residence:
`tests/help/help_menu.rs`, lines 30-33

### Purpose:
Verify that "About" names its creator (Req. 286).

### Assertion expectation:
The second line of `about()` is `Created by Carl Nordenbrink, alias "Hjörleif".`.

## Test 22

### File residence:
`tests/help/help_menu.rs`, lines 35-43

### Purpose:
Verify that "About" shows the Game Content Usage Rules line third (Req. 287, 288).

### Assertion expectation:
The third line of `about()` is the line of Requirement 287, word for word.

## Test 23

### File residence:
`tests/help/help_menu.rs`, lines 45-49

### Purpose:
Verify that "Game Content Usage Rules" links its page (Req. 289).

### Assertion expectation:
`USAGE_RULES`'s link is `Game Content Usage Rules`, to `https://www.xbox.com/en-US/developers/rules`.

## Test 24

### File residence:
`tests/help/help_menu.rs`, lines 51-54

### Purpose:
Verify that "About" shows the version of `Cargo.toml` (Req. 290).

### Assertion expectation:
The first line of `about()` ends with `version` and the package version Cargo builds with.

## Test 25

### File residence:
`tests/help/help_menu.rs`, lines 56-60

### Purpose:
Verify that "About" says where its source is, fourth (Req. 298, 301).

### Assertion expectation:
The fourth line of `about()` is the line of Requirement 298, word for word.

## Test 26

### File residence:
`tests/help/help_menu.rs`, lines 62-66

### Purpose:
Verify that the source's address is a link to itself (Req. 299).

### Assertion expectation:
`SOURCE`'s link and address are both `https://github.com/cnordenb/aoe2-rec-parser`.

## Test 27

### File residence:
`tests/help/help_menu.rs`, lines 68-72

### Purpose:
Verify that "About" ends with its thanks (Req. 300, 301).

### Assertion expectation:
The fifth line of `about()` is the line of Requirement 300, word for word.

## Test 28

### File residence:
`tests/help/help_menu.rs`, lines 74-77

### Purpose:
Verify that "aoc-mgz" links its repository (Req. 302).

### Assertion expectation:
The first link of `THANKS` is `aoc-mgz`, to `https://github.com/happyleavesaoc/aoc-mgz`.

## Test 29

### File residence:
`tests/help/help_menu.rs`, lines 116-121

### Purpose:
Prevent text drawn over other text in a Help window (regression).

### Assertion expectation:
Drawn headless at 1280 by 720, no two rows of text of "Support" or "About" overlap.

## Test 30

### File residence:
`tests/match_details.rs`, lines 15-18

### Purpose:
Verify that the detail pane shows the map (Req. 41).

### Assertion expectation:
Map id 29 gives `Arena`.

## Test 31

### File residence:
`tests/match_details.rs`, lines 20-23

### Purpose:
Verify that the game type is shown by its short name, such as RM, DM or EW (Req. 42).

### Assertion expectation:
Game type 13 gives `EW`.

## Test 32

### File residence:
`tests/match_details.rs`, lines 25-29

### Purpose:
Verify that the team format joins the team sizes with "v", counting AI players (Req. 43, 44).

### Assertion expectation:
Alice and an AI against Bob give `2v1`.

## Test 33

### File residence:
`tests/match_details.rs`, lines 31-35

### Purpose:
Verify that players without a team are each counted as a team of their own in the team format (Req. 44).

### Assertion expectation:
Three players without a team give `1v1v1`.

## Test 34

### File residence:
`tests/match_details.rs`, lines 37-40

### Purpose:
Verify that whether the game was ranked is read from the recording (Req. 45).

### Assertion expectation:
A recording with the ranked flag set gives `ranked` true.

## Test 35

### File residence:
`tests/match_details.rs`, lines 42-45

### Purpose:
Verify that an unranked game shows its victory condition (Req. 46).

### Assertion expectation:
Victory condition 1 is shown as `Conquest`.

## Test 36

### File residence:
`tests/match_details.rs`, lines 47-50

### Purpose:
Verify that an unranked game shows its starting age (Req. 47).

### Assertion expectation:
Starting age 4 is shown as `Castle`.

## Test 37

### File residence:
`tests/match_details.rs`, lines 52-55

### Purpose:
Verify that an unranked game shows its starting resources (Req. 48).

### Assertion expectation:
Starting resources 3 are shown as `High`.

## Test 38

### File residence:
`tests/match_details.rs`, lines 57-60

### Purpose:
Verify that an unranked game shows its population limit (Req. 49).

### Assertion expectation:
A population limit of 150 is shown as `150`.

## Test 39

### File residence:
`tests/match_details.rs`, lines 62-65

### Purpose:
Verify that an unranked game shows its game speed as a number (Req. 50).

### Assertion expectation:
A speed of 1.69 is shown as `1.7x`.

## Test 40

### File residence:
`tests/match_details.rs`, lines 67-70

### Purpose:
Verify that an unranked game shows its map size (Req. 51).

### Assertion expectation:
A map of 144 tiles a side is shown as `Small`.

## Test 41

### File residence:
`tests/match_details.rs`, lines 72-75

### Purpose:
Verify that an unranked game shows its reveal map setting (Req. 52).

### Assertion expectation:
Reveal map 1 is shown as `Explored`.

## Test 42

### File residence:
`tests/match_details.rs`, lines 77-80

### Purpose:
Verify that an unranked game shows its AI difficulty (Req. 53).

### Assertion expectation:
Difficulty 1 is shown as `Hard`.

## Test 43

### File residence:
`tests/match_details.rs`, lines 82-85

### Purpose:
Verify that an unranked game shows whether teams were locked (Req. 54).

### Assertion expectation:
Unlocked teams are shown as `No`.

## Test 44

### File residence:
`tests/match_details.rs`, lines 87-90

### Purpose:
Verify that an unranked game shows whether speed was locked (Req. 55).

### Assertion expectation:
Locked speed is shown as `Yes`.

## Test 45

### File residence:
`tests/match_details.rs`, lines 92-95

### Purpose:
Verify that an unranked game shows its treaty length (Req. 56).

### Assertion expectation:
A treaty of 20 minutes is shown as `20 min`.

## Test 46

### File residence:
`tests/match_details.rs`, lines 97-100

### Purpose:
Verify that an unranked game shows whether cheats were allowed (Req. 57).

### Assertion expectation:
Allowed cheats are shown as `Yes`.

## Test 47

### File residence:
`tests/match_details.rs`, lines 102-105

### Purpose:
Verify that an unranked game shows whether the full tech tree was on (Req. 58).

### Assertion expectation:
The full tech tree on is shown as `Yes`.

## Test 48

### File residence:
`tests/match_details.rs`, lines 107-110

### Purpose:
Verify that a ranked game shows none of the settings of Requirements 46 to 58 (Req. 59).

### Assertion expectation:
A ranked game gives no setting rows.

## Test 49

### File residence:
`tests/match_details.rs`, lines 112-115

### Purpose:
Verify that a value that cannot be determined from a recording is shown as "N/A" (Req. 76).

### Assertion expectation:
An unknown map id is shown as `N/A`.

## Test 50

### File residence:
`tests/players_and_chat.rs`, lines 19-24

### Purpose:
Verify that the players are grouped by team (Req. 60).

### Assertion expectation:
Alice and an AI on one team and Bob on another give `[[Alice, AI], [Bob]]`.

## Test 51

### File residence:
`tests/players_and_chat.rs`, lines 26-29

### Purpose:
Verify that a player's colour can be shown as a swatch (Req. 61).

### Assertion expectation:
Colour 0 gives the RGB value `[0, 0, 255]`.

## Test 52

### File residence:
`tests/players_and_chat.rs`, lines 31-34

### Purpose:
Verify that a player's colour is shown by name (Req. 62).

### Assertion expectation:
Colour 1 is named `Red`.

## Test 53

### File residence:
`tests/players_and_chat.rs`, lines 36-39

### Purpose:
Verify that each player's name is read from the recording (Req. 63).

### Assertion expectation:
The second player is `Bob`.

## Test 54

### File residence:
`tests/players_and_chat.rs`, lines 41-46

### Purpose:
Verify that each player's civilization is shown by name (Req. 64).

### Assertion expectation:
Civilization 39 is `Bohemians`.

## Test 55

### File residence:
`tests/players_and_chat.rs`, lines 48-51

### Purpose:
Verify that each player's rating is read from the postgame block (Req. 65).

### Assertion expectation:
A leaderboard entry of 1500 for player 2 gives player 2 the rating 1500.

## Test 56

### File residence:
`tests/players_and_chat.rs`, lines 53-56

### Purpose:
Verify that each player's profile ID is read from the recording (Req. 66).

### Assertion expectation:
The second player has the profile ID 1002.

## Test 57

### File residence:
`tests/players_and_chat.rs`, lines 58-62

### Purpose:
Verify that a player's APM is the player's commands per real-time minute of the game (Req. 67, 68).

### Assertion expectation:
3 commands in 120 s of in-game time at speed 2.0, one real minute, give an APM of 3.0.

## Test 58

### File residence:
`tests/players_and_chat.rs`, lines 64-67

### Purpose:
Verify that each player's outcome is read: the team that did not resign won (Req. 69).

### Assertion expectation:
When player 2 resigns, player 1 has the outcome `Won`.

## Test 59

### File residence:
`tests/players_and_chat.rs`, lines 69-72

### Purpose:
Verify that the chat messages players sent during the game are shown (Req. 70).

### Assertion expectation:
A message "gg" gives one chat message with the text `gg`.

## Test 60

### File residence:
`tests/players_and_chat.rs`, lines 74-77

### Purpose:
Verify that each chat message shows the in-game time it was sent, as hh:mm:ss (Req. 71).

### Assertion expectation:
A message after 61 s is shown at `00:01:01`.

## Test 61

### File residence:
`tests/players_and_chat.rs`, lines 79-82

### Purpose:
Verify that each chat message shows its sender (Req. 72).

### Assertion expectation:
A message from player 2 has the sender `Bob`.

## Test 62

### File residence:
`tests/players_and_chat.rs`, lines 84-88

### Purpose:
Verify that a chat message sent to all is shown as sent to all (Req. 73).

### Assertion expectation:
A message on channel 1 in a three-player game has the audience `All`.

## Test 63

### File residence:
`tests/players_and_chat.rs`, lines 90-94

### Purpose:
Verify that a chat message sent to the team is shown as sent to the team (Req. 73).

### Assertion expectation:
A message on channel 0 in a three-player game has the audience `Team`.

## Test 64

### File residence:
`tests/players_and_chat.rs`, lines 96-100

### Purpose:
Verify that a chat message sent to one player is shown as sent to that player (Req. 73).

### Assertion expectation:
A message whose destination map reaches only Bob has the audience `Player("Bob")`.

## Test 65

### File residence:
`tests/players_and_chat.rs`, lines 102-105

### Purpose:
Verify that a taunt is shown as its text in brackets after its number (Req. 74).

### Assertion expectation:
Taunt 14 is shown as `14 (Start the Game Already)`.

## Test 66

### File residence:
`tests/players_and_chat.rs`, lines 107-110

### Purpose:
Verify that chat sent before the game started is not shown (Req. 75).

### Assertion expectation:
A message at in-game time 0 gives no chat messages.

## Test 67

### File residence:
`tests/players_and_chat.rs`, lines 112-115

### Purpose:
Verify that only chat that players sent is shown, not notices the game wrote (Req. 70).

### Assertion expectation:
An age-up notice holding `<player_id,` gives no chat messages.

## Test 68

### File residence:
`tests/players_and_chat.rs`, lines 122-126

### Purpose:
Verify that the selected player's name is shown, in the player card too (Req. 125, 153).

### Assertion expectation:
The first line of the player's card is `Name` and the player's name, `Alice`.

## Test 69

### File residence:
`tests/players_and_chat.rs`, lines 128-131

### Purpose:
Verify that the selected player's profile ID is shown, in the player card too (Req. 126, 154).

### Assertion expectation:
The second line of the player's card is `Profile ID` and `1001`.

## Test 70

### File residence:
`tests/players_and_chat.rs`, lines 133-137

### Purpose:
Verify that the selected player's Steam ID is shown, as aoe2companion gives it, in the player card too (Req. 127, 155).

### Assertion expectation:
With a profile whose `steamId` is 76561198016676609, the card's third line is `Steam ID` and that number.

## Test 71

### File residence:
`tests/players_and_chat.rs`, lines 139-143

### Purpose:
Verify that a Steam ID that cannot be found is shown as "N/A" (Req. 128).

### Assertion expectation:
With the profile's request answered 404, the card's third line is `Steam ID` and `N/A`.

## Test 72

### File residence:
`tests/players_and_chat.rs`, lines 145-148

### Purpose:
Verify that the player card shows "No player selected" when there is no selected player (Req. 156).

### Assertion expectation:
The card's only row reads `No player selected`.

## Test 73

### File residence:
`tests/players_and_chat.rs`, lines 161-166

### Purpose:
Verify that the detail pane shows "Winner" after "Ranked" (Req. 161).

### Assertion expectation:
The row after `Ranked` is `Winner`.

## Test 74

### File residence:
`tests/players_and_chat.rs`, lines 168-171

### Purpose:
Verify that a recorded winner of one player is shown by the player's name (Req. 162).

### Assertion expectation:
With Bob resigned, "Winner" is `Alice`.

## Test 75

### File residence:
`tests/players_and_chat.rs`, lines 173-176

### Purpose:
Verify that a recorded winner of more than one player is shown as "Team n" (Req. 163).

### Assertion expectation:
In a 2v2 with player 3 resigned, "Winner" is `Team 1`.

## Test 76

### File residence:
`tests/players_and_chat.rs`, lines 178-181

### Purpose:
Verify that "Winner" shows "N/A" for a recording with no recorded winner (Req. 164).

### Assertion expectation:
With no resignation, "Winner" is `N/A`.

## Test 77

### File residence:
`tests/real_sample.rs`, lines 10-14

### Purpose:
Verify that a real recording's date played and length are read, against `temp/sample.aoe2record` (Req. 37, 39).

### Assertion expectation:
Shown together, they are `2026-10-17 17:09:15 UTC 00:27:36`. Ignored unless run with `cargo test -- --ignored`.

## Test 78

### File residence:
`tests/real_sample.rs`, lines 16-20

### Purpose:
Verify that a real recording's date played and length are read, against `temp/sample2.aoe2record` (Req. 37, 39).

### Assertion expectation:
Shown together, they are `2026-11-29 00:07:51 UTC 01:04:59`. Ignored unless run with `cargo test -- --ignored`.

## Test 79

### File residence:
`tests/real_sample.rs`, lines 22-26

### Purpose:
Verify that a real recording's date played and length are read, against `temp/sample3.aoe2record` (Req. 37, 39).

### Assertion expectation:
Shown together, they are `2026-11-20 17:40:04 UTC 01:09:26`. Ignored unless run with `cargo test -- --ignored`.

## Test 80

### File residence:
`tests/recordings.rs`, lines 12-16

### Purpose:
Verify that the date played is the timestamp stored in the recording's header (Req. 37).

### Assertion expectation:
A synthetic recording with the timestamp 1792256955 gives `PlayedAt::from_unix(1_792_256_955)`.

## Test 81

### File residence:
`tests/recordings.rs`, lines 18-21

### Purpose:
Verify that a date played is shown as YYYY-MM-DD hh:mm:ss followed by UTC (Req. 38).

### Assertion expectation:
The timestamp 951782400 is shown as `2000-02-29 00:00:00 UTC`.

## Test 82

### File residence:
`tests/recordings.rs`, lines 23-27

### Purpose:
Verify that the game length is the in-game time of every sync, past every other kind of operation (Req. 39).

### Assertion expectation:
Syncs of 104, 13 (with checksums) and 883 ms between a view lock, an action and a chat give 1000 ms.

## Test 83

### File residence:
`tests/recordings.rs`, lines 29-32

### Purpose:
Verify that a game length is shown as hh:mm:ss (Req. 40).

### Assertion expectation:
3725999 ms is shown as `01:02:05`.

## Test 84

### File residence:
`tests/recordings.rs`, lines 62-67

### Purpose:
Verify that a file that cannot be loaded is named, with why it failed (Req. 9).

### Assertion expectation:
A file of text gives the error `broken.aoe2record: the file is not a recording`.

## Test 85

### File residence:
`tests/recordings.rs`, lines 69-74

### Purpose:
Verify that the valid files of a drop load when other files of it fail (Req. 10).

### Assertion expectation:
Opening a broken and a valid file holds 1 recording.

## Test 86

### File residence:
`tests/recordings.rs`, lines 76-82

### Purpose:
Verify that a drop of which no file loads keeps the recordings held before it (Req. 11).

### Assertion expectation:
After a valid file and then a broken one are opened, 1 recording is still held.

## Test 87

### File residence:
`tests/recordings.rs`, lines 84-88

### Purpose:
Prevent again the failure on the postgame block that ends a recording's body (Req. 39).

### Assertion expectation:
A sync of 1000 ms followed by a postgame block gives 1000 ms.

## Test 88

### File residence:
`tests/recordings.rs`, lines 90-95

### Purpose:
Verify that several recordings opened together are all loaded (Req. 2, 4).

### Assertion expectation:
Opening 3 recordings holds 3.

## Test 89

### File residence:
`tests/recordings.rs`, lines 97-102

### Purpose:
Verify that at most 500 recordings are held, and that loading stops at 500 (Req. 6, 7).

### Assertion expectation:
Opening 502 recordings holds 500.

## Test 90

### File residence:
`tests/recordings.rs`, lines 104-109

### Purpose:
Verify that the recordings skipped for the limit of 500 are named (Req. 8).

### Assertion expectation:
Opening 502 recordings names `501.aoe2record` and `502.aoe2record` as skipped.

## Test 91

### File residence:
`tests/recordings.rs`, lines 111-117

### Purpose:
Verify that new recordings can be added to those held, as the setting allows (Req. 12).

### Assertion expectation:
Opening one recording, then another with `Mode::Add`, holds both.

## Test 92

### File residence:
`tests/recordings.rs`, lines 119-125

### Purpose:
Verify that new recordings replace those held when no setting has been saved (Req. 13).

### Assertion expectation:
Opening two recordings one after the other with the default mode holds only the second.

## Test 93

### File residence:
`tests/recordings.rs`, lines 127-130

### Purpose:
Verify that the progress of loading is shown as "Parsing n/m" (Req. 14).

### Assertion expectation:
Progress 2 of 5 is shown as `Parsing 2/5`.

## Test 94

### File residence:
`tests/recordings.rs`, lines 132-135

### Purpose:
Verify that the window's title is "AoE2 Rec Parser" (Req. 16).

### Assertion expectation:
`TITLE` is `AoE2 Rec Parser`.

## Test 95

### File residence:
`tests/recordings.rs`, lines 137-143

### Purpose:
Verify that "Clear" removes every recording held (Req. 22).

### Assertion expectation:
After two recordings are opened and cleared, none is held.

## Test 96

### File residence:
`tests/recordings.rs`, lines 145-150

### Purpose:
Verify that the recording list has the columns of Requirements 25 to 31 (Req. 25-31).

### Assertion expectation:
The headings are Date played, Map, Length, Team format, Game type, Ranked and Drop/Disconnect.

## Test 97

### File residence:
`tests/recordings.rs`, lines 152-156

### Purpose:
Verify that "Drop/Disconnect" is true for a recording that has no recorded winner (Req. 32).

### Assertion expectation:
A game in which nobody resigned shows `Yes`.

## Test 98

### File residence:
`tests/recordings.rs`, lines 158-164

### Purpose:
Verify that clicking a column's heading sorts the recording list by that column (Req. 33).

### Assertion expectation:
Sorting by Length orders lengths 3, 1, 2 as 1, 2, 3.

## Test 99

### File residence:
`tests/recordings.rs`, lines 166-173

### Purpose:
Verify that clicking the same column's heading again reverses the sort (Req. 34).

### Assertion expectation:
Sorting by Length twice orders lengths 3, 1, 2 as 3, 2, 1.

## Test 100

### File residence:
`tests/recordings.rs`, lines 175-181

### Purpose:
Verify that a row's "Remove" removes that recording (Req. 35).

### Assertion expectation:
Removing the second of lengths 1, 2, 3 leaves 1 and 3.

## Test 101

### File residence:
`tests/recordings.rs`, lines 183-188

### Purpose:
Verify that the footer bar shows the number of rows in the recording list as "n matches" (Req. 107).

### Assertion expectation:
With 12 recordings held, the footer bar reads `12 matches`.

## Test 102

### File residence:
`tests/recordings.rs`, lines 190-195

### Purpose:
Verify that the footer bar shows "1 match" when the recording list has one row (Req. 108).

### Assertion expectation:
With 1 recording held, the footer bar reads `1 match`.

## Test 103

### File residence:
`tests/recordings.rs`, lines 201-207

### Purpose:
Verify that clicking an unticked checkbox ticks it (Req. 110).

### Assertion expectation:
Toggling the second of three recordings ticks only that one: `false, true, false`.

## Test 104

### File residence:
`tests/recordings.rs`, lines 209-217

### Purpose:
Verify that clicking a ticked checkbox unticks it (Req. 111).

### Assertion expectation:
Ticking the first and second, then the second again, leaves `true, false, false`.

## Test 105

### File residence:
`tests/recordings.rs`, lines 219-227

### Purpose:
Verify that "Remove selected" removes every recording whose checkbox is ticked (Req. 113).

### Assertion expectation:
With the first and third of lengths 1, 2, 3 ticked, only length 2 is left.

## Test 106

### File residence:
`tests/recordings.rs`, lines 229-236

### Purpose:
Verify that "Remove selected" is disabled while no checkbox is ticked (Req. 114).

### Assertion expectation:
`any_ticked` is false before a checkbox is ticked and true after.

## Test 107

### File residence:
`tests/recordings.rs`, lines 253-259

### Purpose:
Verify that the savegame folder is found under Games/Age of Empires 2 DE (Req. 117).

### Assertion expectation:
Of two accounts' savegame folders, the one whose recording is newest is returned; `logs` is passed over.

## Test 108

### File residence:
`tests/recordings.rs`, lines 261-269

### Purpose:
Verify that the selected player stays selected when another recording is selected (Req. 157).

### Assertion expectation:
Alice, 1001, picked in recording 1, is still the selected player after recording 2 is selected.

## Test 109

### File residence:
`tests/recordings.rs`, lines 271-277

### Purpose:
Verify that "Dismiss errors" removes the messages of the files that could not be loaded (Req. 205).

### Assertion expectation:
After a broken file and `dismiss`, no error is held.

## Test 110

### File residence:
`tests/recordings.rs`, lines 279-285

### Purpose:
Verify that "Dismiss errors" removes the warning of the recordings skipped for the limit (Req. 206).

### Assertion expectation:
After 501 recordings opened and `dismiss`, no recording is named as skipped.

## Test 111

### File residence:
`tests/recordings.rs`, lines 287-292

### Purpose:
Verify that a file that could not be loaded is a message for which "Dismiss errors" is shown (Req. 204).

### Assertion expectation:
After a broken file, `has_messages` is true.

## Test 112

### File residence:
`tests/recordings.rs`, lines 301-306

### Purpose:
Verify that opening recordings clears the selected player (Req. 260).

### Assertion expectation:
With Alice selected, after a recording is opened, `player` is `None`.

## Test 113

### File residence:
`tests/recordings.rs`, lines 308-313

### Purpose:
Verify that "Clear" clears the selected player (Req. 261).

### Assertion expectation:
With Alice selected, after `clear`, `player` is `None`.

## Test 114

### File residence:
`tests/recordings.rs`, lines 315-320

### Purpose:
Verify that a fetch by profile ID starting clears the selected player (Req. 262).

### Assertion expectation:
With Alice selected, after `start_fetch`, `player` is `None`.

## Test 115

### File residence:
`tests/recordings.rs`, lines 326-329

### Purpose:
Verify that "Downloads" saves fetched recordings in downloads (Req. 249).

### Assertion expectation:
`SaveIn::Downloads` gives the folder `downloads` it is handed.

## Test 116

### File residence:
`tests/recordings.rs`, lines 331-336

### Purpose:
Verify that "Local" saves fetched recordings in the savegame folder (Req. 250).

### Assertion expectation:
`SaveIn::Local` gives the savegame folder of a made-up home with one account.

## Test 117

### File residence:
`tests/recordings.rs`, lines 338-342

### Purpose:
Verify that "Custom" saves fetched recordings in its folder (Req. 251).

### Assertion expectation:
`SaveIn::Custom("chosen")` gives `chosen`.

## Test 118

### File residence:
`tests/recordings.rs`, lines 344-347

### Purpose:
Verify that fetched recordings are saved in downloads by default (Req. 255).

### Assertion expectation:
`SaveIn::default()` is `SaveIn::Downloads`.

## Test 119

### File residence:
`tests/recordings.rs`, lines 349-353

### Purpose:
Verify that "Local" with no savegame folder says so (Req. 256, 257).

### Assertion expectation:
With a home of no account, `SaveIn::Local` gives `Err("savegame folder cannot be found")`.

## Test 120

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 25-32

### Purpose:
Verify that the match list asked for is the profile ID's ranked 1v1 Random Map matches (Req. 96).

### Assertion expectation:
The first address asked for is aoe2companion's, with `profile_ids=8908806`, `leaderboard_ids=rm_1v1`, `per_page=50`.

## Test 121

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 34-38

### Purpose:
Verify that as many of the latest matches as the number of matches to fetch are fetched (Req. 96).

### Assertion expectation:
With 60 matches listed and 30 to fetch, 30 are fetched.

## Test 122

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 40-44

### Purpose:
Verify that only ranked 1v1 Random Map matches are fetched, not Empire Wars nor Death Match (Req. 96).

### Assertion expectation:
Of matches listed as `ew_1v1`, `rm_1v1` and `dm_1v1`, one is fetched.

## Test 123

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 46-50

### Purpose:
Verify that matches with no recorded winner are fetched (Req. 97).

### Assertion expectation:
A match whose players have no result is fetched, and its recording has no recorded winner.

## Test 124

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 52-57

### Purpose:
Verify that another player's recording is fetched when the player saved none (Req. 98).

### Assertion expectation:
With only the opponent's copy on the server, the match loads.

## Test 125

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 59-65

### Purpose:
Verify that a match with no recording to fetch is named by its match ID (Req. 99).

### Assertion expectation:
The error reads `match 525737328: no player's recording of it could be fetched`.

## Test 126

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 67-70

### Purpose:
Verify that fetching shows its progress as "Fetching n/m" (Req. 101).

### Assertion expectation:
Progress 3 of 50 while fetching is shown as `Fetching 3/50`.

## Test 127

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 72-77

### Purpose:
Verify that a match list that cannot be read gives a message that says why (Req. 103).

### Assertion expectation:
With the list's request failing with `timed out`, the error reads `Could not read the match list: timed out`.

## Test 128

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 79-83

### Purpose:
Verify that an empty match list gives a message that says so (Req. 104).

### Assertion expectation:
The error reads `Profile ID 8908806 has no ranked 1v1 Random Map matches.`

## Test 129

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 85-89

### Purpose:
Verify that each recording fetched is saved in the folder `downloads` (Req. 105).

### Assertion expectation:
After fetching match 7, `downloads/AgeIIDE_Replay_7.aoe2record` exists.

## Test 130

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 91-94

### Purpose:
Verify that the number of matches to fetch is 50 when no number has been saved (Req. 130).

### Assertion expectation:
`FetchCount::default()` is 50.

## Test 131

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 96-99

### Purpose:
Verify that the number of matches to fetch is at least 1 (Req. 132).

### Assertion expectation:
"-" at 1 leaves 1.

## Test 132

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 101-104

### Purpose:
Verify that the number of matches to fetch is at most 100 (Req. 133).

### Assertion expectation:
"+" at 100 leaves 100.

## Test 133

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 106-109

### Purpose:
Verify that a number typed below 1 is set to 1 (Req. 134).

### Assertion expectation:
Typing 0 gives 1.

## Test 134

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 111-114

### Purpose:
Verify that a number typed above 100 is set to 100 (Req. 135).

### Assertion expectation:
Typing 150 gives 100.

## Test 135

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 116-119

### Purpose:
Verify that "+" raises the number of matches to fetch by 1 (Req. 137).

### Assertion expectation:
"+" at 50 gives 51.

## Test 136

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 121-124

### Purpose:
Verify that "-" lowers the number of matches to fetch by 1 (Req. 138).

### Assertion expectation:
"-" at 50 gives 49.

## Test 137

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 126-130

### Purpose:
Verify that the number of matches to fetch is read back as it was saved, so it is kept between runs (Req. 131).

### Assertion expectation:
30, saved as JSON and read back, is 30.

## Test 138

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 138-143

### Purpose:
Verify that fetching stops when a server answers with HTTP status 429 (Req. 148).

### Assertion expectation:
With a 429 for match 2 of 3, match 3 is never asked for.

## Test 139

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 145-149

### Purpose:
Verify that a 429 is shown as the server having received too many requests (Req. 149).

### Assertion expectation:
A warning holds `the server received too many requests`.

## Test 140

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 151-155

### Purpose:
Verify that the recordings fetched before a 429 are held (Req. 150).

### Assertion expectation:
With a 429 for match 2 of 3, match 1 alone is loaded.

## Test 141

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 157-161

### Purpose:
Verify that the message of a 429 names the match ID of each match not fetched (Req. 151).

### Assertion expectation:
A warning holds `Not fetched: 2, 3.`

## Test 142

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 163-169

### Purpose:
Verify that after a fetch by profile ID, that profile ID's player is the selected player (Req. 158).

### Assertion expectation:
After the batch is taken, the selected player's profile ID is 8908806.

## Test 143

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 171-176

### Purpose:
Verify that a player selected by a fetch has the name ageofempires.com shows (Req. 159).

### Assertion expectation:
With `userName` Hera, the selected player's name is `Hera`.

## Test 144

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 178-182

### Purpose:
Verify that the player card shows "N/A" as the name when ageofempires.com shows none (Req. 160).

### Assertion expectation:
With no `userName`, the card's name row is `N/A`.

## Test 145

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 184-187

### Purpose:
Verify that an answer with HTTP status 429 is read as too many requests (Req. 148).

### Assertion expectation:
`status_failure(429)` is `Failure::TooMany`.

## Test 146

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 189-195

### Purpose:
Verify that the player of a profile ID is selected after a fetch of it that fails (Req. 228).

### Assertion expectation:
After a fetch of an empty match list fails, the selected player's profile ID is 8908806.

## Test 147

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 197-207

### Purpose:
Verify that a fetch shows a message while it reads the match list (Req. 234, 244).

### Assertion expectation:
The first progress a fetch of the latest matches shows is `Reading the match list...`.

## Test 148

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 245-248

### Purpose:
Verify that the retry checkbox is ticked by default (Req. 264).

### Assertion expectation:
`AutoRetry::default()` is `AutoRetry(true)`.

## Test 149

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 250-254

### Purpose:
Verify that a recording answered with 429 is asked for again after the wait (Req. 265).

### Assertion expectation:
With one 429 for match 2 of 3, matches 1, 2 and 3 are fetched.

## Test 150

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 256-261

### Purpose:
Verify that the match list answered with 429 is asked for again after the wait (Req. 266).

### Assertion expectation:
With one 429 for the match list, match 1 is fetched.

## Test 151

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 263-266

### Purpose:
Verify that the wait lasts the seconds of Retry-After (Req. 267).

### Assertion expectation:
With `Retry-After: 120`, the wait asked for is 120 seconds.

## Test 152

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 268-271

### Purpose:
Verify that the wait lasts until the date of Retry-After (Req. 268).

### Assertion expectation:
With a Retry-After date 100 seconds after the answer, the wait asked for is 100 seconds.

## Test 153

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 273-276

### Purpose:
Verify that the wait lasts 60 seconds without Retry-After (Req. 269).

### Assertion expectation:
With no Retry-After header, the wait asked for is 60 seconds.

## Test 154

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 278-281

### Purpose:
Verify that the wait shows the seconds left (Req. 270).

### Assertion expectation:
`Stage::Retrying(12)` is shown as `Retrying in 12 seconds...`.

## Test 155

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 283-287

### Purpose:
Verify that a fetch cancelled in its wait keeps the recordings fetched before it (Req. 273).

### Assertion expectation:
With a 429 for match 2 of 3 and the wait cancelled, match 1 alone is fetched.

## Test 156

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 289-294

### Purpose:
Verify that a 429 for the first request after a wait stops the fetch (Req. 274).

### Assertion expectation:
With two 429s for match 2 of 3, match 3 is never asked for.

## Test 157

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 296-308

### Purpose:
Verify that, unticked, a 429 stops as before and is not waited out (Req. 275).

### Assertion expectation:
With `AutoRetry(false)`, a 429 is answered `TooMany` and no wait is asked for.

## Test 158

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 310-314

### Purpose:
Verify that a Retry-After date is shown in the message (Req. 276).

### Assertion expectation:
The message of a 429 with `Sun, 06 Nov 1994 08:49:37 GMT` holds `1994-11-06 08:49:37 UTC`.

## Test 159

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 316-319

### Purpose:
Verify that the end of a Retry-After of seconds is shown in the message (Req. 277).

### Assertion expectation:
With `Retry-After: 100` at 1994-11-06 08:47:57 UTC, the message holds `1994-11-06 08:49:37 UTC`.

## Test 160

### File residence:
`tests/fetch/win_streak.rs`, lines 39-43

### Purpose:
Verify that the current win streak is as many latest wins as ageofempires.com shows (Req. 141).

### Assertion expectation:
With a streak of 1 of two wins listed, only match 300, the newer win, is fetched.

## Test 161

### File residence:
`tests/fetch/win_streak.rs`, lines 45-49

### Purpose:
Verify that every match from the oldest to the newest win of the streak is fetched (Req. 142).

### Assertion expectation:
With a streak of 2, matches 100, 200 and 300 are fetched; 50, before it, and 400, after it, are not.

## Test 162

### File residence:
`tests/fetch/win_streak.rs`, lines 51-56

### Purpose:
Verify that a profile ID not on a win streak is told that fetching by win streak is unavailable (Req. 143).

### Assertion expectation:
The error reads `Profile ID 8908806 is currently not on a win streak, so fetching by win streak is unavailable.`

## Test 163

### File residence:
`tests/fetch/win_streak.rs`, lines 58-66

### Purpose:
Verify that recordings fetched by "Current win streak" are held beyond the limit (Req. 144).

### Assertion expectation:
With 500 held, a streak of 3 added makes 503.

## Test 164

### File residence:
`tests/fetch/win_streak.rs`, lines 68-72

### Purpose:
Verify that a match the player lost within the win streak is named by its match ID (Req. 145).

### Assertion expectation:
A warning holds `Match 150 `, the match lost.

## Test 165

### File residence:
`tests/fetch/win_streak.rs`, lines 74-78

### Purpose:
Verify that the warning of a loss within the streak asks for a check on ageofempires.com (Req. 146).

### Assertion expectation:
A warning holds `check the win streak on ageofempires.com`.

## Test 166

### File residence:
`tests/fetch/win_streak.rs`, lines 80-84

### Purpose:
Verify that a match lost within the win streak does not stop the fetch (Req. 147).

### Assertion expectation:
Matches 100, 150 (lost), 200 and 300 are all fetched.

## Test 167

### File residence:
`tests/fetch/win_streak.rs`, lines 86-92

### Purpose:
Verify that the win streak "Current win streak" read is kept for its profile ID (Req. 198).

### Assertion expectation:
After a streak of 2 is taken, the collection keeps 2 wins for profile ID 8908806.

## Test 168

### File residence:
`tests/fetch/win_streak.rs`, lines 94-103

### Purpose:
Verify that a win streak fetch shows a message while it reads the win streak (Req. 234, 245).

### Assertion expectation:
The first progress a win streak fetch shows is `Reading the win streak...`.

## Test 169

### File residence:
`tests/report/report_player.rs`, lines 70-75

### Purpose:
Verify that a report includes only recordings held in which the selected player played (Req. 169).

### Assertion expectation:
Of two recordings with no recorded winner, only the one with Alice, 1001, is included.

## Test 170

### File residence:
`tests/report/report_player.rs`, lines 77-81

### Purpose:
Verify that a report for "Elo deflation" includes only ranked matches (Req. 170).

### Assertion expectation:
Of two short losses, only the ranked one is included.

## Test 171

### File residence:
`tests/report/report_player.rs`, lines 83-87

### Purpose:
Verify that a report for "Elo deflation" includes only matches under 00:10:00 (Req. 171).

### Assertion expectation:
Of ranked losses of 15 and 1 minutes, only the 1-minute one is included.

## Test 172

### File residence:
`tests/report/report_player.rs`, lines 89-93

### Purpose:
Verify that a report for "Elo deflation" includes only matches the selected player lost (Req. 172).

### Assertion expectation:
Of a short ranked win and a short ranked loss, only the loss is included.

## Test 173

### File residence:
`tests/report/report_player.rs`, lines 95-99

### Purpose:
Verify that a report for "Disconnect abuse" includes only matches with no recorded winner (Req. 173).

### Assertion expectation:
Of a match with no resignation and one with, only the first is included.

## Test 174

### File residence:
`tests/report/report_player.rs`, lines 101-106

### Purpose:
Verify that with no match included the message is "no violating matches found" and no report is made (Req. 174, 175).

### Assertion expectation:
`make_report` gives no report, but the error `no violating matches found`.

## Test 175

### File residence:
`tests/report/report_player.rs`, lines 108-111

### Purpose:
Verify that the report's folder is named after the selected player's name and profile ID (Req. 176).

### Assertion expectation:
The folder is `Alice 1001`.

## Test 176

### File residence:
`tests/report/report_player.rs`, lines 113-118

### Purpose:
Verify that with no known name the report's folder is named after the profile ID alone (Req. 177).

### Assertion expectation:
The folder is `1001`.

## Test 177

### File residence:
`tests/report/report_player.rs`, lines 120-125

### Purpose:
Verify that characters Windows forbids in a folder's name become "_" (Req. 178).

### Assertion expectation:
The name `a?b:c` gives the folder `a_b_c 1001`.

## Test 178

### File residence:
`tests/report/report_player.rs`, lines 127-132

### Purpose:
Verify that the report's folder holds `report.txt` (Req. 179).

### Assertion expectation:
`report.txt` is a file in the folder written.

## Test 179

### File residence:
`tests/report/report_player.rs`, lines 134-138

### Purpose:
Verify that the first line of `report.txt` is "Subject: " and the choice (Req. 180).

### Assertion expectation:
The first line is `Subject: Elo deflation`.

## Test 180

### File residence:
`tests/report/report_player.rs`, lines 140-145

### Purpose:
Verify that the body of `report.txt` starts by naming the player, profile ID and Steam ID (Req. 181).

### Assertion expectation:
The third line is `Reporting player Alice (profile ID 1001, Steam ID 76561198016676609).`

## Test 181

### File residence:
`tests/report/report_player.rs`, lines 147-151

### Purpose:
Verify that after the player's line `report.txt` has one line for each match included (Req. 182).

### Assertion expectation:
With two matches included, two lines follow the player's line.

## Test 182

### File residence:
`tests/report/report_player.rs`, lines 153-158

### Purpose:
Verify that each match's line is the date and time it was played, in UTC (Req. 183).

### Assertion expectation:
A match played at 1761902529 gives `2025-10-31 09:22:09 UTC`.

## Test 183

### File residence:
`tests/report/report_player.rs`, lines 160-167

### Purpose:
Verify that the matches' lines are in the order played, the oldest first (Req. 184).

### Assertion expectation:
Of matches played in 2001 and 2033, given newest first, the 2001 match's line comes first.

## Test 184

### File residence:
`tests/report/report_player.rs`, lines 169-176

### Purpose:
Verify that `replay_files.zip` holds the recording of each match included when there is one zip file (Req. 185, 223).

### Assertion expectation:
The zip holds `a.aoe2record` and `b.aoe2record`, each with its file's bytes.

## Test 185

### File residence:
`tests/report/report_player.rs`, lines 178-185

### Purpose:
Verify that a report made again in the same folder replaces its files (Req. 186).

### Assertion expectation:
After an Elo deflation report and then a Disconnect abuse one, `report.txt` starts `Subject: Disconnect abuse`.

## Test 186

### File residence:
`tests/report/report_player.rs`, lines 201-206

### Purpose:
Verify that a Steam ID not known is left out of the player's line, not shown as "N/A" (Req. 189, 203).

### Assertion expectation:
With no Steam ID, the line is `Reporting player Alice (profile ID 1001).`

## Test 187

### File residence:
`tests/report/report_player.rs`, lines 208-215

### Purpose:
Verify that a name not known is left out of the player's line (Req. 190, 203).

### Assertion expectation:
With no name, the line is `Reporting player (profile ID 1001, Steam ID 76561198016676609).`

## Test 188

### File residence:
`tests/report/report_player.rs`, lines 217-226

### Purpose:
Verify that the player's line tells of a known win streak, w the streak and n the matches (Req. 191 to 193).

### Assertion expectation:
With a streak of 8 and 2 matches, the line holds the streak's text ending `8/2.`

## Test 189

### File residence:
`tests/report/report_player.rs`, lines 228-231

### Purpose:
Verify that with no win streak known, the player's line tells of no win streak (Req. 191).

### Assertion expectation:
The line holds no `win streak`.

## Test 190

### File residence:
`tests/report/report_player.rs`, lines 233-240

### Purpose:
Verify that the player's line of a disconnect abuse report ends with the code of conduct's text (Req. 194).

### Assertion expectation:
The line ends `This is counter to World's Edge's code of conduct.`

## Test 191

### File residence:
`tests/report/report_player.rs`, lines 242-249

### Purpose:
Verify that with a win streak known, the matches are told as disconnects within it (Req. 195).

### Assertion expectation:
The fifth line is `The following 2 matches are disconnects within the span of the "win streak". ...`

## Test 192

### File residence:
`tests/report/report_player.rs`, lines 251-255

### Purpose:
Verify that with no win streak known, the text of the disconnects leaves out the streak (Req. 196).

### Assertion expectation:
The fifth line is `The following 2 matches are disconnects. You can find their replay files in replay_files.zip.`

## Test 193

### File residence:
`tests/report/report_player.rs`, lines 257-262

### Purpose:
Verify that with a win streak known, disconnect abuse takes only matches within it (Req. 197).

### Assertion expectation:
Of disconnects at 500 and 2000, with a streak from 1000 to 3000, one is included.

## Test 194

### File residence:
`tests/report/report_player.rs`, lines 264-271

### Purpose:
Verify that a disconnect's line has its match ID, date, time and file name (Req. 200, 201).

### Assertion expectation:
`Match: 517632583, Date: 2025-10-31, Time: 09:22:09 UTC, Replay: AgeIIDE_Replay_517632583.aoe2record`

## Test 195

### File residence:
`tests/report/report_player.rs`, lines 273-279

### Purpose:
Verify that a match ID not in the file name is left out of the line (Req. 202, 203).

### Assertion expectation:
The line is `Date: 2025-10-31, Time: 09:22:09 UTC, Replay: a.aoe2record`.

## Test 196

### File residence:
`tests/report/report_player.rs`, lines 310-313

### Purpose:
Verify that a report's subject holds the choice made (Req. 207).

### Assertion expectation:
With "Elo deflation" chosen, the subject is `Elo deflation`.

## Test 197

### File residence:
`tests/report/report_player.rs`, lines 315-319

### Purpose:
Verify that a report's body holds the text of Requirements 181 to 203, from the player's line (Req. 208).

### Assertion expectation:
The body starts `Reporting player Alice (profile ID 1001, Steam ID 76561198016676609).`

## Test 198

### File residence:
`tests/report/report_player.rs`, lines 321-324

### Purpose:
Verify that the zip files together hold the recording of each match included (Req. 215).

### Assertion expectation:
Of 3 recordings of 17 000 000 bytes, `replay_files_1.zip` and `replay_files_2.zip` hold 3.

## Test 199

### File residence:
`tests/report/report_player.rs`, lines 326-330

### Purpose:
Verify that no zip file is larger than 50 000 000 bytes (Req. 229).

### Assertion expectation:
Of 3 recordings of 17 000 000 bytes, each zip file holds at most 50 000 000 bytes.

## Test 200

### File residence:
`tests/report/report_player.rs`, lines 332-335

### Purpose:
Verify that a new zip file starts only when the next recording would not fit (Req. 230).

### Assertion expectation:
Of 3 recordings of 17 000 000 bytes, `replay_files_1.zip` holds 2.

## Test 201

### File residence:
`tests/report/report_player.rs`, lines 337-341

### Purpose:
Verify that the recordings go into the zip files oldest first, numbered in that order (Req. 217, 218).

### Assertion expectation:
Of 3 recordings of 17 000 000 bytes, `replay_files_2.zip` holds only the newest, `m02.aoe2record`.

## Test 202

### File residence:
`tests/report/report_player.rs`, lines 343-349

### Purpose:
Verify that a report made again removes the zip files it no longer makes (Req. 219).

### Assertion expectation:
After a report of 2 zip files and one of 1 in the same folder, `replay_files_1.zip` is gone.

## Test 203

### File residence:
`tests/report/report_player.rs`, lines 351-355

### Purpose:
Verify that a report of more than 5 zip files is warned of (Req. 220).

### Assertion expectation:
With 6 zip files written: `The support form takes at most 5 attachments; this report has 6 zip files.`

## Test 204

### File residence:
`tests/report/report_player.rs`, lines 357-362

### Purpose:
Verify that a disconnect abuse report names each of several zip files (Req. 224).

### Assertion expectation:
With 2 zip files, body line 3 ends `You can find their replay files in replay_files_1.zip and replay_files_2.zip.`

## Test 205

### File residence:
`tests/report/report_steps.rs`, lines 57-60

### Purpose:
Verify the progress window's line of finding the matches (Req. 237).

### Assertion expectation:
`Step::Finding` reads `Finding violating matches...` while it is not done.

## Test 206

### File residence:
`tests/report/report_steps.rs`, lines 62-65

### Purpose:
Verify the progress window's line of writing the zip files (Req. 238).

### Assertion expectation:
`Step::Aggregating` reads `Aggregating zip files of replays...` while it is not done.

## Test 207

### File residence:
`tests/report/report_steps.rs`, lines 67-70

### Purpose:
Verify the progress window's line of writing the subject and body (Req. 239).

### Assertion expectation:
`Step::Generating` reads `Generating report draft...` while it is not done.

## Test 208

### File residence:
`tests/report/report_steps.rs`, lines 72-75

### Purpose:
Verify that the progress window's lines are in the order of Requirements 237 to 239 (Req. 240).

### Assertion expectation:
`Step::ALL` is `Finding`, `Aggregating`, `Generating`.

## Test 209

### File residence:
`tests/report/report_steps.rs`, lines 77-80

### Purpose:
Verify that finding the matches is the first step reported done (Req. 241).

### Assertion expectation:
Of a report of one disconnect, the first step `make_in_steps` reports done is `Step::Finding`.

## Test 210

### File residence:
`tests/report/report_steps.rs`, lines 82-86

### Purpose:
Verify that the zip step is reported done once the zip files are written (Req. 242).

### Assertion expectation:
When `make_in_steps` reports `Step::Aggregating` done, `replay_files.zip` is in a folder new to the run.

## Test 211

### File residence:
`tests/report/report_steps.rs`, lines 88-92

### Purpose:
Verify that the draft step is reported done once the subject and body are made (Req. 243).

### Assertion expectation:
When `make_in_steps` reports `Step::Generating` done, `report.txt` is in a folder new to the run.

## Test 212

### File residence:
`tests/report/report_steps.rs`, lines 94-97

### Purpose:
Verify that fewer than 5 violating matches are not enough data (Req. 258).

### Assertion expectation:
`make_in_steps` with 4 disconnects is `Err("not enough data")`.

## Test 213

### File residence:
`tests/report/report_steps.rs`, lines 99-102

### Purpose:
Verify that fewer than 5 violating matches make no report (Req. 259).

### Assertion expectation:
After `make_in_steps` with 4 disconnects, the reports folder does not exist.

## Test 214

### File residence:
`tests/report/custom_report.rs`, lines 43-48

### Purpose:
Verify that a report for "Disconnect abuse" includes only ranked matches (Req. 312).

### Assertion expectation:
Of one unranked and one ranked disconnect, the report includes 1 recording.

## Test 215

### File residence:
`tests/report/custom_report.rs`, lines 50-55

### Purpose:
Verify that a report for "Custom" includes only the ticked recordings (Req. 313).

### Assertion expectation:
Of one ticked and one unticked recording of the player, the report includes 1 recording.

## Test 216

### File residence:
`tests/report/custom_report.rs`, lines 57-61

### Purpose:
Verify that "Custom" says the matches are attached in the zip files (Req. 314).

### Assertion expectation:
The third line of the body is "The following concerned matches are attached in replay_files.zip."

## Test 217

### File residence:
`tests/report/custom_report.rs`, lines 63-67

### Purpose:
Verify that "Custom" lists each match as "Disconnect abuse" does (Req. 315).

### Assertion expectation:
The fifth line of the body is "Match: 42, Date: 2025-10-31, Time: 09:22:09 UTC, Replay: ...".

## Test 218

### File residence:
`tests/report/custom_report.rs`, lines 69-75

### Purpose:
Verify that a report for "Custom" is made from fewer than 5 matches (Req. 316).

### Assertion expectation:
`make_in_steps` for "Custom" with 1 ticked recording succeeds.

## Test 219

### File residence:
`tests/report/custom_report.rs`, lines 77-81

### Purpose:
Verify that "Custom" with no ticked match of the player says so (Req. 317).

### Assertion expectation:
The error is "no ticked matches with the selected player".

## Test 220

### File residence:
`tests/report/custom_report.rs`, lines 83-88

### Purpose:
Verify that "Custom" writes "Subject: " with nothing after it in report.txt (Req. 318).

### Assertion expectation:
The first line of `report.txt` is "Subject: ".

## Test 221

### File residence:
`tests/report/custom_report.rs`, lines 90-93

### Purpose:
Verify that the subject of a report for "Custom" is empty (Req. 319).

### Assertion expectation:
`Report::subject` is "".

## Test 222

### File residence:
`tests/report/custom_report.rs`, lines 95-99

### Purpose:
Verify the tooltip of "Elo deflation" (Req. 320).

### Assertion expectation:
`Violation::EloDeflation.tooltip()` is the text of Req. 320.

## Test 223

### File residence:
`tests/report/custom_report.rs`, lines 101-105

### Purpose:
Verify the tooltip of "Disconnect abuse" (Req. 321).

### Assertion expectation:
`Violation::DisconnectAbuse.tooltip()` is the text of Req. 321.

## Test 224

### File residence:
`tests/report/custom_report.rs`, lines 107-110

### Purpose:
Verify the tooltip of "Custom" (Req. 322).

### Assertion expectation:
`Violation::Custom.tooltip()` is the text of Req. 322.

## Test 225

### File residence:
`tests/fetch/kinds_of_matches.rs`, lines 14-17

### Purpose:
Verify that "Ranked 1v1" is chosen when no choice has been saved (Req. 305).

### Assertion expectation:
`FetchKind::default()` is `FetchKind::Ranked1v1`.

## Test 226

### File residence:
`tests/fetch/kinds_of_matches.rs`, lines 19-23

### Purpose:
Verify that the kind of matches is read back as saved, so it is kept between runs (Req. 306).

### Assertion expectation:
`FetchKind::Any` saved as JSON reads back as `FetchKind::Any`.

## Test 227

### File residence:
`tests/fetch/kinds_of_matches.rs`, lines 25-31

### Purpose:
Verify that "Any" asks for the matches of every leaderboard (Req. 307).

### Assertion expectation:
The match list is asked for with no `leaderboard_ids`.

## Test 228

### File residence:
`tests/fetch/kinds_of_matches.rs`, lines 33-37

### Purpose:
Verify that "Any" fetches matches of every leaderboard (Req. 307).

### Assertion expectation:
Of matches of `ew_1v1`, `rm_1v1` and `unranked`, 3 are fetched.

## Test 229

### File residence:
`tests/fetch/kinds_of_matches.rs`, lines 39-43

### Purpose:
Verify that "Any" with an empty match list says the profile ID has no matches (Req. 309).

### Assertion expectation:
The error is "Profile ID 8908806 has no matches."

## Test 230

### File residence:
`tests/fetch/kinds_of_matches.rs`, lines 45-50

### Purpose:
Prevent a fetch with "Any" from failing on a player listed with profile ID -1 (regression).

### Assertion expectation:
A match whose list gives one player profile ID -1 is fetched: 1 recording is loaded.

## Test 231

### File residence:
`tests/fetch/cancelled_fetch.rs`, lines 29-32

### Purpose:
Verify that a fetch cancelled between two downloads keeps the recordings fetched before it (Req. 273).

### Assertion expectation:
Of matches 1, 2 and 3, cancelled after match 1 is downloaded, only match 1 is fetched.

## Test 232

### File residence:
`tests/fetch/cancelled_fetch.rs`, lines 34-39

### Purpose:
Verify that a fetch cancelled between two downloads asks for no more recordings (Draft Req. 324).

### Assertion expectation:
Cancelled after match 1 is downloaded, the recording of match 2 is never asked for.

## Test 233

### File residence:
`tests/gui/window_drawn.rs`, lines 51-57

### Purpose:
Verify that "Clear" in the "File" menu removes every recording held, clicked in the window (Req. 22, Rule 25).

### Assertion expectation:
With 2 recordings held, after "File" and "Clear" the footer shows `0 matches`.

## Test 234

### File residence:
`tests/gui/window_drawn.rs`, lines 59-65

### Purpose:
Verify that "Open" in the "File" menu shows the choice of where to open from (Req. 115, Rule 25).

### Assertion expectation:
After "File" and "Open", `Previous downloads` is shown.

## Test 235

### File residence:
`tests/gui/window_drawn.rs`, lines 67-73

### Purpose:
Verify that "Fetch by profile ID" shows a window with a "Fetch" button (Req. 95, Rule 25).

### Assertion expectation:
After "File" and "Fetch by profile ID", `Fetch` is shown.

## Test 236

### File residence:
`tests/gui/window_drawn.rs`, lines 82-87

### Purpose:
Verify that "+" raises the number of matches to fetch by 1, clicked in the window (Req. 137, Rule 25).

### Assertion expectation:
From the default of 50, one click of "+" shows `51`.

## Test 237

### File residence:
`tests/gui/window_drawn.rs`, lines 89-94

### Purpose:
Verify that "-" lowers the number of matches to fetch by 1, clicked in the window (Req. 138, Rule 25).

### Assertion expectation:
From the default of 50, one click of "-" shows `49`.

## Test 238

### File residence:
`tests/gui/window_drawn.rs`, lines 96-101

### Purpose:
Verify that clicking a column's heading in the window sorts the recording list by it (Req. 33, Rule 25).

### Assertion expectation:
Held in the order 3 s, 1 s, after a click of "Length" the row `00:00:01` is above `00:00:03`.

## Test 239

### File residence:
`tests/gui/window_drawn.rs`, lines 103-109

### Purpose:
Verify that clicking the same heading again in the window reverses the sort (Req. 34, Rule 25).

### Assertion expectation:
After "Length" and "Length ▲", the row `00:00:03` is above `00:00:01`.

## Test 240

### File residence:
`tests/gui/window_drawn.rs`, lines 111-116

### Purpose:
Verify that a row's "Remove" in the window removes its recording (Req. 35, Rule 25).

### Assertion expectation:
With 2 recordings held, after the first "Remove" the footer shows `1 match`.

## Test 241

### File residence:
`tests/gui/window_drawn.rs`, lines 118-125

### Purpose:
Verify that a ticked checkbox and "Remove selected" in the window remove that recording (Req. 110, 113, Rule 25).

### Assertion expectation:
With 2 recordings held, one ticked, after "Remove selected" the footer shows `1 match`.

## Test 242

### File residence:
`tests/gui/window_drawn.rs`, lines 127-132

### Purpose:
Verify that selecting a row in the window shows its recording in the detail pane (Req. 36, Rule 25).

### Assertion expectation:
After a click of the row's length, the detail pane's heading `Match` is shown.

## Test 243

### File residence:
`tests/gui/window_drawn.rs`, lines 134-137

### Purpose:
Verify that the window names a dropped file that cannot be loaded (Req. 9, Rule 25).

### Assertion expectation:
After a drop of a file that is no recording, `Could not load broken.aoe2record` is shown.

## Test 244

### File residence:
`tests/gui/window_drawn.rs`, lines 139-144

### Purpose:
Verify that "Dismiss errors" in the window removes the error messages (Req. 205, Rule 25).

### Assertion expectation:
After "Dismiss errors", no text holding `Could not load` is shown.

## Test 245

### File residence:
`tests/gui/window_drawn.rs`, lines 146-151

### Purpose:
Verify that Ctrl+O in the window shows the same choice as "Open" (Req. 5, Rule 25).

### Assertion expectation:
After Ctrl+O, `Previous downloads` is shown.

## Test 246

### File residence:
`tests/gui/window_drawn.rs`, lines 153-158

### Purpose:
Verify that "Options" shows the setting of replacing or adding recordings (Req. 12, Rule 25).

### Assertion expectation:
After "Options", `Add to the recordings held` is shown.

## Test 247

### File residence:
`tests/gui/window_drawn.rs`, lines 160-167

### Purpose:
Verify that a player picked in the averages panel is counted as picked (Req. 85, Rule 25).

### Assertion expectation:
After "0 picked" and a click of "Alice" in its list, `1 picked` is shown.

## Test 248

### File residence:
`tests/rules.rs`, lines 48-54

### Purpose:
Enforce that no function is longer than 60 lines (Rule 11).

### Assertion expectation:
No function in `src/` or `tests/` spans more than 60 lines; a failure lists the file and line of each.

## Test 249

### File residence:
`tests/rules.rs`, lines 19-26

### Purpose:
Enforce that the code has no comments (Rule 10).

### Assertion expectation:
No `.rs` file in `src/` or `tests/` has a line starting with `//` or holding `/*`; a failure lists the files.
