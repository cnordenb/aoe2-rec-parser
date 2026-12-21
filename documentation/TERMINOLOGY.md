clanker - non-human developer, AI agent (eg. Claude Code)
requirement - a numbered statement in REQUIREMENTS.md of what the project must do, e.g. "Requirement 4"
rule - a numbered statement in RULES.md of how the project must be made and kept, e.g. "Rule 12"
chief developer - the person who alone writes the requirements, named in Rule 2
test - a check of the project, run on every push and listed by its number in TESTS.md, e.g. "Test 15"
log - the development log in documentation/DEVLOG/: what changed in the project, why, and what is left
part - one file of the log, DEVLOG1.md, DEVLOG2.md and so on, each of at most 1000 lines
day - the entry of the log for one date, titled by it, e.g. "2026-11-02", split between parts only past 1000 lines
section - one change recorded under its day, titled by its time if it was the first written in that minute
decision - a choice made in a section and listed by subject in DECISIONS.md, with a link to that section
question - a numbered point for the chief developer at the end of a section, open until a later section answers it
success criterion - a numbered WCAG 2.2 statement at level A or AA that the interface must meet, e.g. "2.1.1 Keyboard"
human verification - a person's check that a success criterion holds, needed where no test can check it in full
deletion - root level untracked directory where clankers move stuff they want deleted
recording - an .aoe2record file of one game, saved by Age of Empires II: Definitive Edition, e.g. "MP Replay.aoe2record"
header - the compressed first part of a recording, holding the date played, the settings and the player slots
save version - the number in a header that says which layout the game wrote the recording in, e.g. 64.3
player slot - one of the eight places for a player in the header, used or empty
body - the part of a recording after the header: operations, one after another, to the end of the file
operation - one step of the body, starting with its kind, e.g. an action, a sync, a chat message
sync - an operation that moves the game's clock on; the game length is the sum of all syncs, in in-game time
command - an action that a player gave, one operation each
resignation - a command by which a player gives up the game
advance - a player's step to the next age, e.g. to the Castle Age; the game writes a notice of it into the body
event - an advance or a resignation, as the chat of the detail pane shows it, e.g. "Bob resigned."
winning cheat code - "black death" or "i r winner": in a match with cheats enabled, the player who typed it wins
recorded winner - the team of the first winning cheat code, else the one team that did not resign as a whole
site result - "Win" or "Loss", as ageofempires.com gives it for one player of a match
winner - the recorded winner, or else, once ageofempires.com has answered, the team its site results give "Win"
postgame block - the operation that ends some recordings and holds the players' ratings
taunt - a numbered chat message that the game turns into a fixed text, e.g. taunt 14, "14 (Start the game)"
held - of a recording: loaded by the application and not removed or cleared since; at most 500, save a win streak
duplicate - a recording with the same date played and the same players as another recording held
recording list - the table at the window's left with one row for each recording held, sortable by each column
game version - the number of the game's build that saved a recording, e.g. 145651; a column of the recording list
detail pane - the part of the window at the right that shows the recording selected in the recording list
CRAP score - how risky a function is to change, from how complex it is and how much of it the tests run; under 10
window driver - test code that draws the window with no screen, drops files on it, clicks it and reads what it shows
averages panel - the part above the recording list that shows averages over every recording held
footer bar - the strip along the bottom of the window that shows the number of rows of the recording list
team format - the size of each team in a game joined by "v", AI players counted, e.g. "2v1"; or one of two names
"Open diplomacy" - the team format of a game whose teams are not locked
"Free for all" - the team format of a game of more than two teams of one player each, its teams locked
game type - the kind of game set in a recording, e.g. "RM" (Random Map), "DM" (Death Match), "EW" (Empire Wars)
Drop/Disconnect - the recording list's column: "Yes" when ageofempires.com answers for the match with no content
APM - a player's commands in a recording divided by the game's length in real-time minutes
pooled APM - the mean APM of every player, AI players left out, over every recording held
chosen player - a player the averages panel shows averages for: one in every recording held, or one the user picked
"N/A" - the text shown for any value that cannot be determined from a recording
profile ID - the number by which Age of Empires II: Definitive Edition knows a player, e.g. 8908806
match - one game played online, known by its match ID, e.g. 525737328; each of its players may have saved a recording
match ID - the number of a match, read from a file name like "AgeIIDE_Replay_42.aoe2record"
match data - what ageofempires.com answers about a match: its Drop/Disconnect and the site results of its players
match data fetch - the asking of ageofempires.com for the match data of each of a number of recordings, one by one
awaited - of a recording: a match data fetch is to ask about its match and has not yet; a spinner is shown meanwhile
match list - the matches of a profile ID, newest first, as aoe2companion lists them, matches with no result included
fetch - to download a match's recording from the game's servers and load it, as if it had been dropped on the window
downloads - the folder beside the program file where recordings fetched are saved unless another is chosen
number of matches to fetch - how many of the latest matches of the match list "Fetch" fetches, 1 to 100, at first 50
kind of matches to fetch - "Any" (every match listed) or "Ranked 1v1" (ranked 1v1 Random Map), at first "Ranked 1v1"
current win streak - the latest wins in a row of a profile ID in ranked 1v1, as many as ageofempires.com shows
win streak span - from the oldest to the newest win of the current win streak, as "Current win streak" read it
win streak fetch - "Current win streak": every match from the oldest to the newest win of the current win streak
batch - the recordings of one load or fetch, with its warnings and whether the limit of 500 held applies to it
request - one question sent to a server and its answer, e.g. for a match list, a recording or match data
retry wait - the 60 seconds waited after a request was answered with HTTP 429, before that request is made again
request delay - the wait from the answer to one request to the next request, 1 to 5 whole seconds, when one is set
gate - the one place every request passes through, which keeps the request delay and the retry wait
Steam ID - the 17-digit number by which Steam knows a player, e.g. 76561198016676609; aoe2companion gives it
selected player - the player last clicked in the detail pane; their name, profile ID and Steam ID are shown
ticked - of a recording held: its checkbox in the recording list is ticked, so that "Remove selected" removes it
savegame folder - where the game saves the user's own recordings: Games\Age of Empires 2 DE\<account>\savegame
account - a folder of the game in the user's home folder, named by a Steam ID, that holds a savegame folder
save folder - where recordings fetched are saved: the savegame folder, downloads, or a folder of the user's own
raw mouse motion - the mouse's own movement reports, apart from the cursor; the application asks Windows for none
player card - the box above the recording list, right of the averages panel, showing the selected player
Winner - the row of the detail pane naming the recorded winner: the name for a team of one, else "Team n"
report - a folder in "reports" beside the program with report.txt and zip files of replays, about the selected player
Elo deflation - the choice of a report that takes ranked matches under 00:10:00 that the reported player lost
Disconnect abuse - the choice of a report that takes ranked matches whose Drop/Disconnect is "Yes"
Custom - the choice of a report that takes the ticked recordings in which the reported player played
report subject - the first part of a report's text: the choice's name or its own subject, empty for Custom
report body - the rest of a report's text, from the line naming the reported player
report window - the window of its own in which a report is chosen and made, and its report subject and body shown
report step - a part of making a report: finding its matches, writing its zip files, or writing its subject and body
progress window - the window over the report window that lists each report step, with a green checkmark once done
Help menu - the menu after "Options" with "Support", "Donate" and "About"
external icon - external.ico, shown right after the text of whatever opens a web page, e.g. "Donate"
button - what performs an action when clicked, e.g. "Fetch"; what only opens a menu, e.g. "File" or "Open", is not one
tooltip - a sentence shown beside a button while the pointer rests on it, saying what the button does
player table - the table of the detail pane with one row for each player of the recording selected
icon - a small picture of the game that stands before a value, e.g. winner.png before "Victory"
label - the text of a value that has an icon, e.g. "Victory"
display - the user's choice of how a value that has an icon is shown: "Icons & labels", "Icons" or "Labels"
search bar - the text field below the player card; the recording list shows only the recordings that match its text
time zone - the offset from UTC in which a date played is shown, e.g. "UTC +2", with a name where it has one
standard time - the time that a time zone keeps in winter, e.g. "EET" for "UTC +2"
summer time - the part of the year in which a time zone is one hour ahead of its standard time, e.g. "EEST"
raw text - a text file of one recording: fields of its header, then a line for each operation but syncs and view locks
game length filter - the least and the greatest game length of the "Filter" window; other recordings are not shown
menu of a recording - the menu shown by right-clicking a row of the recording list, e.g. "Open containing folder"
Chat messages - the choice of a report that takes matches with a ticked chat message of the reported player
quote - a ticked chat message as a report's text gives it: its time, whom it was sent to and its text
y - proposal accepted
*y - proposal accepted on all posed questions
player colour - one of the game's eight colours of players, each one colour, as player_colours.csv lists them
