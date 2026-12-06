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
- [Test 17](#test-17): the map is named
- [Test 18](#test-18): the game type is shown
- [Test 19](#test-19): the team format counts AI players
- [Test 20](#test-20): players without a team each make a team
- [Test 21](#test-21): a ranked game is shown as ranked
- [Test 22](#test-22): the victory condition is shown
- [Test 23](#test-23): the starting age is shown
- [Test 24](#test-24): the starting resources are shown
- [Test 25](#test-25): the population limit is shown
- [Test 26](#test-26): the game speed is shown as a number
- [Test 27](#test-27): the map size is shown
- [Test 28](#test-28): the reveal map setting is shown
- [Test 29](#test-29): the AI difficulty is shown
- [Test 30](#test-30): locked teams are shown
- [Test 31](#test-31): locked speed is shown
- [Test 32](#test-32): the treaty length is shown
- [Test 33](#test-33): allowed cheats are shown
- [Test 34](#test-34): the full tech tree setting is shown
- [Test 35](#test-35): a ranked game shows no settings
- [Test 36](#test-36): an unknown value is shown as N/A
- [Test 37](#test-37): the players are grouped by team
- [Test 38](#test-38): a player's colour has a swatch
- [Test 39](#test-39): a player's colour is named
- [Test 40](#test-40): a player's name is read
- [Test 41](#test-41): a player's civilization is named
- [Test 42](#test-42): a player's rating is read
- [Test 43](#test-43): a player's profile ID is read
- [Test 44](#test-44): APM is commands per real-time minute
- [Test 45](#test-45): a player's outcome is shown
- [Test 46](#test-46): chat that a player sent is shown
- [Test 47](#test-47): a chat message shows when it was sent
- [Test 48](#test-48): a chat message shows its sender
- [Test 49](#test-49): chat on channel 1 was sent to all
- [Test 50](#test-50): chat on channel 0 was sent to the team
- [Test 51](#test-51): chat to one player names that player
- [Test 52](#test-52): a taunt is shown as its text
- [Test 53](#test-53): chat before the game started is left out
- [Test 54](#test-54): notices written by the game are left out
- [Test 55](#test-55): the first sample gives its date and length
- [Test 56](#test-56): the second sample gives its date and length
- [Test 57](#test-57): the third sample gives its date and length
- [Test 58](#test-58): date played is read from the recording
- [Test 59](#test-59): date played is shown as ISO date and time in UTC
- [Test 60](#test-60): game length is the in-game time of every sync
- [Test 61](#test-61): game length is shown as hh:mm:ss
- [Test 62](#test-62): a file that fails is named with the reason
- [Test 63](#test-63): the valid files of a drop load when others fail
- [Test 64](#test-64): a drop that loads nothing keeps the recordings held
- [Test 65](#test-65): a recording that ends in a postgame block gives its length
- [Test 66](#test-66): several recordings load together
- [Test 67](#test-67): at most 50 recordings are held
- [Test 68](#test-68): skipped recordings are named
- [Test 69](#test-69): new recordings can be added
- [Test 70](#test-70): new recordings replace by default
- [Test 71](#test-71): loading shows its progress
- [Test 72](#test-72): the window has its title
- [Test 73](#test-73): Clear removes every recording
- [Test 74](#test-74): the recording list has its columns
- [Test 75](#test-75): Drop/Disconnect without a recorded winner
- [Test 76](#test-76): a column heading sorts the list
- [Test 77](#test-77): the same heading again reverses the sort
- [Test 78](#test-78): Remove takes one recording away
- [Test 79](#test-79): the match list asked for is that of ranked 1v1 Random Map
- [Test 80](#test-80): the latest 50 matches are fetched
- [Test 81](#test-81): matches of other leaderboards are left out
- [Test 82](#test-82): matches with no recorded winner are fetched
- [Test 83](#test-83): another player's recording when the player's is missing
- [Test 84](#test-84): a match with no recording is named
- [Test 85](#test-85): fetching shows its progress
- [Test 86](#test-86): an unreadable match list says why
- [Test 87](#test-87): an empty match list says so
- [Test 88](#test-88): each recording fetched is saved in downloads

Maintainability tests:

- [Test 89](#test-89): no function is longer than 60 lines
- [Test 90](#test-90): the code has no comments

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
`tests/exporting.rs`, lines 10-13

### Purpose:
Verify that "Export recordings" writes one row for each recording held (Req. 89).

### Assertion expectation:
Two recordings give 3 lines: the headings and 2 rows.

## Test 14

### File residence:
`tests/exporting.rs`, lines 15-18

### Purpose:
Verify that "Export players" writes one row for each player in each recording held (Req. 90).

### Assertion expectation:
Two recordings of 2 players each give 5 lines: the headings and 4 rows.

## Test 15

### File residence:
`tests/exporting.rs`, lines 20-24

### Purpose:
Verify that an exported CSV file separates values with commas (Req. 92).

### Assertion expectation:
The row is `"a,b",1970-01-01 00:00:00 UTC,Arabia,00:00:01,1v1,RM,Unranked,Yes`, the comma in the name quoted.

## Test 16

### File residence:
`tests/exporting.rs`, lines 26-29

### Purpose:
Verify that an exported CSV file is UTF-8 with a byte order mark (Req. 93).

### Assertion expectation:
The text starts with U+FEFF.

## Test 17

### File residence:
`tests/match_details.rs`, lines 15-18

### Purpose:
Verify that the detail pane shows the map (Req. 41).

### Assertion expectation:
Map id 29 gives `Arena`.

## Test 18

### File residence:
`tests/match_details.rs`, lines 20-23

### Purpose:
Verify that the game type is shown by its short name, such as RM, DM or EW (Req. 42).

### Assertion expectation:
Game type 13 gives `EW`.

## Test 19

### File residence:
`tests/match_details.rs`, lines 25-29

### Purpose:
Verify that the team format joins the team sizes with "v", counting AI players (Req. 43, 44).

### Assertion expectation:
Alice and an AI against Bob give `2v1`.

## Test 20

### File residence:
`tests/match_details.rs`, lines 31-35

### Purpose:
Verify that players without a team are each counted as a team of their own in the team format (Req. 44).

### Assertion expectation:
Three players without a team give `1v1v1`.

## Test 21

### File residence:
`tests/match_details.rs`, lines 37-40

### Purpose:
Verify that whether the game was ranked is read from the recording (Req. 45).

### Assertion expectation:
A recording with the ranked flag set gives `ranked` true.

## Test 22

### File residence:
`tests/match_details.rs`, lines 42-45

### Purpose:
Verify that an unranked game shows its victory condition (Req. 46).

### Assertion expectation:
Victory condition 1 is shown as `Conquest`.

## Test 23

### File residence:
`tests/match_details.rs`, lines 47-50

### Purpose:
Verify that an unranked game shows its starting age (Req. 47).

### Assertion expectation:
Starting age 4 is shown as `Castle`.

## Test 24

### File residence:
`tests/match_details.rs`, lines 52-55

### Purpose:
Verify that an unranked game shows its starting resources (Req. 48).

### Assertion expectation:
Starting resources 3 are shown as `High`.

## Test 25

### File residence:
`tests/match_details.rs`, lines 57-60

### Purpose:
Verify that an unranked game shows its population limit (Req. 49).

### Assertion expectation:
A population limit of 150 is shown as `150`.

## Test 26

### File residence:
`tests/match_details.rs`, lines 62-65

### Purpose:
Verify that an unranked game shows its game speed as a number (Req. 50).

### Assertion expectation:
A speed of 1.69 is shown as `1.7x`.

## Test 27

### File residence:
`tests/match_details.rs`, lines 67-70

### Purpose:
Verify that an unranked game shows its map size (Req. 51).

### Assertion expectation:
A map of 144 tiles a side is shown as `Small`.

## Test 28

### File residence:
`tests/match_details.rs`, lines 72-75

### Purpose:
Verify that an unranked game shows its reveal map setting (Req. 52).

### Assertion expectation:
Reveal map 1 is shown as `Explored`.

## Test 29

### File residence:
`tests/match_details.rs`, lines 77-80

### Purpose:
Verify that an unranked game shows its AI difficulty (Req. 53).

### Assertion expectation:
Difficulty 1 is shown as `Hard`.

## Test 30

### File residence:
`tests/match_details.rs`, lines 82-85

### Purpose:
Verify that an unranked game shows whether teams were locked (Req. 54).

### Assertion expectation:
Unlocked teams are shown as `No`.

## Test 31

### File residence:
`tests/match_details.rs`, lines 87-90

### Purpose:
Verify that an unranked game shows whether speed was locked (Req. 55).

### Assertion expectation:
Locked speed is shown as `Yes`.

## Test 32

### File residence:
`tests/match_details.rs`, lines 92-95

### Purpose:
Verify that an unranked game shows its treaty length (Req. 56).

### Assertion expectation:
A treaty of 20 minutes is shown as `20 min`.

## Test 33

### File residence:
`tests/match_details.rs`, lines 97-100

### Purpose:
Verify that an unranked game shows whether cheats were allowed (Req. 57).

### Assertion expectation:
Allowed cheats are shown as `Yes`.

## Test 34

### File residence:
`tests/match_details.rs`, lines 102-105

### Purpose:
Verify that an unranked game shows whether the full tech tree was on (Req. 58).

### Assertion expectation:
The full tech tree on is shown as `Yes`.

## Test 35

### File residence:
`tests/match_details.rs`, lines 107-110

### Purpose:
Verify that a ranked game shows none of the settings of Requirements 46 to 58 (Req. 59).

### Assertion expectation:
A ranked game gives no setting rows.

## Test 36

### File residence:
`tests/match_details.rs`, lines 112-115

### Purpose:
Verify that a value that cannot be determined from a recording is shown as "N/A" (Req. 76).

### Assertion expectation:
An unknown map id is shown as `N/A`.

## Test 37

### File residence:
`tests/players_and_chat.rs`, lines 19-24

### Purpose:
Verify that the players are grouped by team (Req. 60).

### Assertion expectation:
Alice and an AI on one team and Bob on another give `[[Alice, AI], [Bob]]`.

## Test 38

### File residence:
`tests/players_and_chat.rs`, lines 26-29

### Purpose:
Verify that a player's colour can be shown as a swatch (Req. 61).

### Assertion expectation:
Colour 0 gives the RGB value `[0, 0, 255]`.

## Test 39

### File residence:
`tests/players_and_chat.rs`, lines 31-34

### Purpose:
Verify that a player's colour is shown by name (Req. 62).

### Assertion expectation:
Colour 1 is named `Red`.

## Test 40

### File residence:
`tests/players_and_chat.rs`, lines 36-39

### Purpose:
Verify that each player's name is read from the recording (Req. 63).

### Assertion expectation:
The second player is `Bob`.

## Test 41

### File residence:
`tests/players_and_chat.rs`, lines 41-46

### Purpose:
Verify that each player's civilization is shown by name (Req. 64).

### Assertion expectation:
Civilization 39 is `Bohemians`.

## Test 42

### File residence:
`tests/players_and_chat.rs`, lines 48-51

### Purpose:
Verify that each player's rating is read from the postgame block (Req. 65).

### Assertion expectation:
A leaderboard entry of 1500 for player 2 gives player 2 the rating 1500.

## Test 43

### File residence:
`tests/players_and_chat.rs`, lines 53-56

### Purpose:
Verify that each player's profile ID is read from the recording (Req. 66).

### Assertion expectation:
The second player has the profile ID 1002.

## Test 44

### File residence:
`tests/players_and_chat.rs`, lines 58-62

### Purpose:
Verify that a player's APM is the player's commands per real-time minute of the game (Req. 67, 68).

### Assertion expectation:
3 commands in 120 s of in-game time at speed 2.0, one real minute, give an APM of 3.0.

## Test 45

### File residence:
`tests/players_and_chat.rs`, lines 64-67

### Purpose:
Verify that each player's outcome is read: the team that did not resign won (Req. 69).

### Assertion expectation:
When player 2 resigns, player 1 has the outcome `Won`.

## Test 46

### File residence:
`tests/players_and_chat.rs`, lines 69-72

### Purpose:
Verify that the chat messages players sent during the game are shown (Req. 70).

### Assertion expectation:
A message "gg" gives one chat message with the text `gg`.

## Test 47

### File residence:
`tests/players_and_chat.rs`, lines 74-77

### Purpose:
Verify that each chat message shows the in-game time it was sent, as hh:mm:ss (Req. 71).

### Assertion expectation:
A message after 61 s is shown at `00:01:01`.

## Test 48

### File residence:
`tests/players_and_chat.rs`, lines 79-82

### Purpose:
Verify that each chat message shows its sender (Req. 72).

### Assertion expectation:
A message from player 2 has the sender `Bob`.

## Test 49

### File residence:
`tests/players_and_chat.rs`, lines 84-88

### Purpose:
Verify that a chat message sent to all is shown as sent to all (Req. 73).

### Assertion expectation:
A message on channel 1 in a three-player game has the audience `All`.

## Test 50

### File residence:
`tests/players_and_chat.rs`, lines 90-94

### Purpose:
Verify that a chat message sent to the team is shown as sent to the team (Req. 73).

### Assertion expectation:
A message on channel 0 in a three-player game has the audience `Team`.

## Test 51

### File residence:
`tests/players_and_chat.rs`, lines 96-100

### Purpose:
Verify that a chat message sent to one player is shown as sent to that player (Req. 73).

### Assertion expectation:
A message whose destination map reaches only Bob has the audience `Player("Bob")`.

## Test 52

### File residence:
`tests/players_and_chat.rs`, lines 102-105

### Purpose:
Verify that a taunt is shown as its text (Req. 74).

### Assertion expectation:
Taunt 14 is shown as `Start the Game Already`.

## Test 53

### File residence:
`tests/players_and_chat.rs`, lines 107-110

### Purpose:
Verify that chat sent before the game started is not shown (Req. 75).

### Assertion expectation:
A message at in-game time 0 gives no chat messages.

## Test 54

### File residence:
`tests/players_and_chat.rs`, lines 112-115

### Purpose:
Verify that only chat that players sent is shown, not notices the game wrote (Req. 70).

### Assertion expectation:
An age-up notice holding `<player_id,` gives no chat messages.

## Test 55

### File residence:
`tests/real_sample.rs`, lines 10-14

### Purpose:
Verify that a real recording's date played and length are read, against `temp/sample.aoe2record` (Req. 37, 39).

### Assertion expectation:
Shown together, they are `2026-10-17 17:09:15 UTC 00:27:36`. Ignored unless run with `cargo test -- --ignored`.

## Test 56

### File residence:
`tests/real_sample.rs`, lines 16-20

### Purpose:
Verify that a real recording's date played and length are read, against `temp/sample2.aoe2record` (Req. 37, 39).

### Assertion expectation:
Shown together, they are `2026-11-29 00:07:51 UTC 01:04:59`. Ignored unless run with `cargo test -- --ignored`.

## Test 57

### File residence:
`tests/real_sample.rs`, lines 22-26

### Purpose:
Verify that a real recording's date played and length are read, against `temp/sample3.aoe2record` (Req. 37, 39).

### Assertion expectation:
Shown together, they are `2026-11-20 17:40:04 UTC 01:09:26`. Ignored unless run with `cargo test -- --ignored`.

## Test 58

### File residence:
`tests/recordings.rs`, lines 9-13

### Purpose:
Verify that the date played is the timestamp stored in the recording's header (Req. 37).

### Assertion expectation:
A synthetic recording with the timestamp 1792256955 gives `PlayedAt::from_unix(1_792_256_955)`.

## Test 59

### File residence:
`tests/recordings.rs`, lines 15-18

### Purpose:
Verify that a date played is shown as YYYY-MM-DD hh:mm:ss followed by UTC (Req. 38).

### Assertion expectation:
The timestamp 951782400 is shown as `2000-02-29 00:00:00 UTC`.

## Test 60

### File residence:
`tests/recordings.rs`, lines 20-24

### Purpose:
Verify that the game length is the in-game time of every sync, past every other kind of operation (Req. 39).

### Assertion expectation:
Syncs of 104, 13 (with checksums) and 883 ms between a view lock, an action and a chat give 1000 ms.

## Test 61

### File residence:
`tests/recordings.rs`, lines 26-29

### Purpose:
Verify that a game length is shown as hh:mm:ss (Req. 40).

### Assertion expectation:
3725999 ms is shown as `01:02:05`.

## Test 62

### File residence:
`tests/recordings.rs`, lines 59-64

### Purpose:
Verify that a file that cannot be loaded is named, with why it failed (Req. 9).

### Assertion expectation:
A file of text gives the error `broken.aoe2record: the file is not a recording`.

## Test 63

### File residence:
`tests/recordings.rs`, lines 66-71

### Purpose:
Verify that the valid files of a drop load when other files of it fail (Req. 10).

### Assertion expectation:
Opening a broken and a valid file holds 1 recording.

## Test 64

### File residence:
`tests/recordings.rs`, lines 73-79

### Purpose:
Verify that a drop of which no file loads keeps the recordings held before it (Req. 11).

### Assertion expectation:
After a valid file and then a broken one are opened, 1 recording is still held.

## Test 65

### File residence:
`tests/recordings.rs`, lines 81-85

### Purpose:
Prevent again the failure on the postgame block that ends a recording's body (Req. 39).

### Assertion expectation:
A sync of 1000 ms followed by a postgame block gives 1000 ms.

## Test 66

### File residence:
`tests/recordings.rs`, lines 87-92

### Purpose:
Verify that several recordings opened together are all loaded (Req. 2, 4).

### Assertion expectation:
Opening 3 recordings holds 3.

## Test 67

### File residence:
`tests/recordings.rs`, lines 94-99

### Purpose:
Verify that at most 50 recordings are held, and that loading stops at 50 (Req. 6, 7).

### Assertion expectation:
Opening 52 recordings holds 50.

## Test 68

### File residence:
`tests/recordings.rs`, lines 101-106

### Purpose:
Verify that the recordings skipped for the limit of 50 are named (Req. 8).

### Assertion expectation:
Opening 52 recordings names `51.aoe2record` and `52.aoe2record` as skipped.

## Test 69

### File residence:
`tests/recordings.rs`, lines 108-114

### Purpose:
Verify that new recordings can be added to those held, as the setting allows (Req. 12).

### Assertion expectation:
Opening one recording, then another with `Mode::Add`, holds both.

## Test 70

### File residence:
`tests/recordings.rs`, lines 116-122

### Purpose:
Verify that new recordings replace those held when no setting has been saved (Req. 13).

### Assertion expectation:
Opening two recordings one after the other with the default mode holds only the second.

## Test 71

### File residence:
`tests/recordings.rs`, lines 124-127

### Purpose:
Verify that the progress of loading is shown as "Parsing n/m" (Req. 14).

### Assertion expectation:
Progress 2 of 5 is shown as `Parsing 2/5`.

## Test 72

### File residence:
`tests/recordings.rs`, lines 129-132

### Purpose:
Verify that the window's title is "AoE2 Rec Parser" (Req. 16).

### Assertion expectation:
`TITLE` is `AoE2 Rec Parser`.

## Test 73

### File residence:
`tests/recordings.rs`, lines 134-140

### Purpose:
Verify that "Clear" removes every recording held (Req. 22).

### Assertion expectation:
After two recordings are opened and cleared, none is held.

## Test 74

### File residence:
`tests/recordings.rs`, lines 142-147

### Purpose:
Verify that the recording list has the columns of Requirements 25 to 31 (Req. 25-31).

### Assertion expectation:
The headings are Date played, Map, Length, Team format, Game type, Ranked and Drop/Disconnect.

## Test 75

### File residence:
`tests/recordings.rs`, lines 149-153

### Purpose:
Verify that "Drop/Disconnect" is true for a recording that has no recorded winner (Req. 32).

### Assertion expectation:
A game in which nobody resigned shows `Yes`.

## Test 76

### File residence:
`tests/recordings.rs`, lines 155-161

### Purpose:
Verify that clicking a column's heading sorts the recording list by that column (Req. 33).

### Assertion expectation:
Sorting by Length orders lengths 3, 1, 2 as 1, 2, 3.

## Test 77

### File residence:
`tests/recordings.rs`, lines 163-170

### Purpose:
Verify that clicking the same column's heading again reverses the sort (Req. 34).

### Assertion expectation:
Sorting by Length twice orders lengths 3, 1, 2 as 3, 2, 1.

## Test 78

### File residence:
`tests/recordings.rs`, lines 172-178

### Purpose:
Verify that a row's "Remove" removes that recording (Req. 35).

### Assertion expectation:
Removing the second of lengths 1, 2, 3 leaves 1 and 3.

## Test 79

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 69-76

### Purpose:
Verify that the match list asked for is the profile ID's ranked 1v1 Random Map matches (Req. 96).

### Assertion expectation:
The first address asked for is aoe2companion's, with `profile_ids=8908806`, `leaderboard_ids=rm_1v1`, `per_page=50`.

## Test 80

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 78-82

### Purpose:
Verify that the latest 50 matches of the match list are fetched (Req. 96).

### Assertion expectation:
With 60 matches listed, 50 are fetched.

## Test 81

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 84-88

### Purpose:
Verify that only ranked 1v1 Random Map matches are fetched, not Empire Wars nor Death Match (Req. 96).

### Assertion expectation:
Of matches listed as `ew_1v1`, `rm_1v1` and `dm_1v1`, one is fetched.

## Test 82

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 90-94

### Purpose:
Verify that matches with no recorded winner are fetched (Req. 97).

### Assertion expectation:
A match whose players have no result is fetched, and its recording has no recorded winner.

## Test 83

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 96-101

### Purpose:
Verify that another player's recording is fetched when the player saved none (Req. 98).

### Assertion expectation:
With only the opponent's copy on the server, the match loads.

## Test 84

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 103-109

### Purpose:
Verify that a match with no recording to fetch is named by its match ID (Req. 99).

### Assertion expectation:
The error reads `match 525737328: no player's recording of it could be fetched`.

## Test 85

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 111-114

### Purpose:
Verify that fetching shows its progress as "Fetching n/m" (Req. 101).

### Assertion expectation:
Progress 3 of 50 while fetching is shown as `Fetching 3/50`.

## Test 86

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 116-121

### Purpose:
Verify that a match list that cannot be read gives a message that says why (Req. 103).

### Assertion expectation:
With the list's request failing with `timed out`, the error reads `Could not read the match list: timed out`.

## Test 87

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 123-127

### Purpose:
Verify that an empty match list gives a message that says so (Req. 104).

### Assertion expectation:
The error reads `Profile ID 8908806 has no ranked 1v1 Random Map matches.`

## Test 88

### File residence:
`tests/fetch/fetch_by_profile.rs`, lines 129-133

### Purpose:
Verify that each recording fetched is saved in the folder `downloads` (Req. 105).

### Assertion expectation:
After fetching match 7, `downloads/AgeIIDE_Replay_7.aoe2record` exists.

## Test 89

### File residence:
`tests/rules.rs`, lines 48-54

### Purpose:
Enforce that no function is longer than 60 lines (Rule 11).

### Assertion expectation:
No function in `src/` or `tests/` spans more than 60 lines; a failure lists the file and line of each.

## Test 90

### File residence:
`tests/rules.rs`, lines 19-26

### Purpose:
Enforce that the code has no comments (Rule 10).

### Assertion expectation:
No `.rs` file in `src/` or `tests/` has a line starting with `//` or holding `/*`; a failure lists the files.
