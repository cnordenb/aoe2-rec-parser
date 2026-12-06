# Requirements

0. These requirements apply to aoe2-rec-parser on Windows, in English, for recordings saved by the current patch of
   Age of Empires II: Definitive Edition.

## Opening recordings

1. The application will load a recording that is dropped onto its window.
2. The application will load several recordings that are dropped onto its window together.
3. The application will have an "Open" item that shows the Windows file dialog for choosing recordings.
4. The file dialog will allow several recordings to be chosen at once.
5. Pressing Ctrl+O will show the same file dialog as the "Open" item.
6. The application will hold at most 50 recordings at a time.
7. When more than 50 recordings would be held, the application will load recordings only up to 50.
8. When recordings are skipped for the limit of 50, the application will show a warning that names each skipped file.
9. When a file cannot be loaded, the application will show a message that names the file and says why it failed.
10. When some files of a drop cannot be loaded, the application will still load the others.
11. When no file of a drop can be loaded, the application will keep the recordings it held before the drop.
12. The Options window will have a setting that chooses whether new recordings replace or are added to those held.
13. The setting of Requirement 12 will be "replace" when no setting has been saved.
14. While recordings are being loaded, the application will show the progress as "Parsing n/m".
15. The application will respond to the user while recordings are being loaded.

## Window

16. The window's title will be "AoE2 Rec Parser".
17. The application will show light or dark colours as Windows is set to show.
18. The application will open with the window size and position it had when it was last closed.
19. The application will keep the user's options between runs.
20. The window will have a menu bar with a "File" menu and an "Options" item.
21. The "File" menu will have the items "Open", "Export recordings", "Export players", "Clear" and "Exit".
22. "Clear" will remove every recording held.
23. "Exit" will close the application.

## Recording list

24. The recording list will have one row for each recording held.
25. The recording list will have a column "Date played".
26. The recording list will have a column "Map".
27. The recording list will have a column "Length".
28. The recording list will have a column "Team format".
29. The recording list will have a column "Game type".
30. The recording list will have a column "Ranked".
31. The recording list will have a column "Drop/Disconnect".
32. "Drop/Disconnect" will be true for a recording that has no recorded winner, and false otherwise.
33. Clicking a column's heading will sort the recording list by that column.
34. Clicking the same column's heading again will reverse the order of the sort.
35. Each row of the recording list will have a "Remove" button that removes that recording.
36. Selecting a row of the recording list will show that recording in the detail pane.

## Detail pane: match

37. The detail pane will show the date and time the game was played, as stored in the recording, in UTC.
38. Date and time will be shown as YYYY-MM-DD hh:mm:ss followed by "UTC".
39. The detail pane will show the length of the game in in-game time.
40. Every length of a game will be shown as hh:mm:ss.
41. The detail pane will show the map.
42. The detail pane will show the game type, such as RM, DM or EW.
43. The detail pane will show the team format.
44. The team format will be the size of each team joined by "v", such as 1v1, 2v1 or 1v1v1, counting AI players.
45. The detail pane will show whether the game was ranked or unranked.
46. For an unranked game, the detail pane will show the victory condition.
47. For an unranked game, the detail pane will show the starting age.
48. For an unranked game, the detail pane will show the starting resources.
49. For an unranked game, the detail pane will show the population limit.
50. For an unranked game, the detail pane will show the game speed as a number, such as 1.7x.
51. For an unranked game, the detail pane will show the map size.
52. For an unranked game, the detail pane will show the reveal map setting.
53. For an unranked game, the detail pane will show the AI difficulty.
54. For an unranked game, the detail pane will show whether teams were locked.
55. For an unranked game, the detail pane will show whether speed was locked.
56. For an unranked game, the detail pane will show the treaty length.
57. For an unranked game, the detail pane will show whether cheats were allowed.
58. For an unranked game, the detail pane will show whether the full tech tree was on.
59. For a ranked game, the detail pane will show none of the settings of Requirements 46 to 58.

## Detail pane: players

60. The detail pane will show the players in a table grouped by team.
61. The player table will show each player's colour as a swatch.
62. The player table will show each player's colour by name.
63. The player table will show each player's name.
64. The player table will show each player's civilization.
65. The player table will show each player's rating.
66. The player table will show each player's profile ID.
67. The player table will show each player's APM.
68. A player's APM will be the number of the player's commands divided by the game's length in real-time minutes.
69. The player table will show each player's outcome, such as won or lost.

## Detail pane: chat

70. The detail pane will show the chat messages players sent during the game.
71. Each chat message will show the in-game time it was sent, as hh:mm:ss.
72. Each chat message will show its sender.
73. Each chat message will show whether it was sent to all, to the team or to one player.
74. A taunt will be shown as its text.
75. The detail pane will not show chat sent before the game started.

## Missing values

76. Any value that cannot be determined from a recording will be shown as "N/A".

## Averages panel

77. The averages panel will be shown only while two or more recordings are held.
78. The averages panel will show the mean length of the games held.
79. Players will be recognised across recordings by their profile ID.
80. AI players will be left out of every average.
81. Every player who occurs in every recording held will be a chosen player.
82. When there is a chosen player, the averages panel will show each chosen player's mean APM.
83. When there is a chosen player, the averages panel will not show pooled APM.
84. When there is no chosen player, the averages panel will show pooled APM.
85. The averages panel will let the user pick a player who occurs in more than one recording held.
86. A player the user picks will be a chosen player.
87. The averages panel will show each chosen player's win rate.
88. A win rate will leave out the recordings that have no recorded winner.

## Export

89. "Export recordings" will save a CSV file with one row for each recording held.
90. "Export players" will save a CSV file with one row for each player in each recording held.
91. Each export will show a Save As dialog for choosing where to save the file.
92. An exported CSV file will separate values with commas.
93. An exported CSV file will be encoded in UTF-8 with a byte order mark.

## Fetching recordings

94. The "File" menu will have an item "Fetch by profile ID".
95. "Fetch by profile ID" will show a window with a field for a profile ID and a "Fetch" button.
96. "Fetch" will fetch the recordings of the latest 50 ranked 1v1 Random Map matches in the match list of the profile
    ID entered.
97. The matches fetched will include matches that have no recorded winner.
98. When the player of the profile ID saved no recording of a match, the application will fetch one saved by another
    player of that match.
99. When no recording of a match can be fetched, the application will show a message that names the match ID.
100. Recordings fetched will replace or be added to those held, as the setting of Requirement 12 chooses.
101. While recordings are being fetched, the application will show the progress as "Fetching n/m".
102. The application will respond to the user while recordings are being fetched.
103. When the match list cannot be read, the application will show a message that says why.
104. When the match list of the profile ID is empty, the application will show a message that says so.
105. The application will save each recording fetched in a folder "downloads" beside the application's program file.