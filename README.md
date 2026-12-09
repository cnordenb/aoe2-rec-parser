[![GitHub last commit](https://img.shields.io/github/last-commit/cnordenb/aoe2-rec-parser)](#)
[![language](https://img.shields.io/badge/language-Rust-DEA584)](#)
[![license](https://img.shields.io/badge/license-MIT-007FFF)](LICENSE)
[![testing](https://img.shields.io/badge/testing-yes-C3FF00)](documentation/TESTS.md)
[![maintainable](https://img.shields.io/badge/maintainable-yes-00FF72)](documentation/MAINTAINER.md)

# AoE2 Rec Parser

<img width="1349" height="751" alt="image" src="https://github.com/user-attachments/assets/4d16f975-ed04-44d4-be2b-2234d88053b4" />


## Description

A Windows desktop application that reads Age of Empires II: Definitive Edition recorded games (.aoe2record files), opened by drag and drop or a file dialog, and shows their match data, player data, chat and averages, for players who want to review their games.

## Usage

Download `aoe2-rec-parser.exe` from the repository's [Releases](https://github.com/cnordenb/aoe2-rec-parser/releases) and run it; it needs no installation. Drop one or more
`.aoe2record` files onto its window, or choose **File > Open** (Ctrl+O). For each recording it shows the date played,
in UTC, and the game length, in in-game time. A file that cannot be read is named with the reason.

Recordings are found in `%USERPROFILE%\Games\Age of Empires 2 DE\<your id>\savegame`.



**Notable use case: reporting obvious elo cheaters (disconnect abusers or early resigners).**   
[Demo video](https://youtu.be/7V01xIzgX6U)  
Steps:  
1. Find and copy the cheater's profile id (available in the official site's url or via eg. aoe2insights.com or aoe2companion.com, see my profile below for example how to find the id)

<img width="1000" height="577" alt="image" src="https://github.com/user-attachments/assets/aba60105-312a-45d7-b70c-253a0ca04391" />  

  
2. Click File-> Fetch by profile ID
  
<img width="227" height="255" alt="image" src="https://github.com/user-attachments/assets/4ec8388f-5993-431a-bddc-48d9ce5795c7" />  
  
3. Paste the cheater's profile ID and select how many of their recent matches you want to fetch then click Fetch. Click "Any" if the games you are looking for are not 1v1s.
  
<img width="394" height="172" alt="image" src="https://github.com/user-attachments/assets/2329d34e-dc93-405f-8c06-a337cd24b2de" />  
  
4. Click "Report player". If no player is selected, select a match, then select the player name from the detail panel on the right hand side of the application.
  
<img width="1012" height="616" alt="image" src="https://github.com/user-attachments/assets/d54f4ab9-4bc4-4c81-8a05-a86b74ab5710" />  
  
5. Select Elo deflation (for early resigners), Disconnect abuse (for droppers), or Custom for your own selection of matches (selected matches without reported player will not be included)  
6. The report with all needed details will automatically generate and a folder with recs in zip files will open as well as the report form in your default web browser. If you selected Custom, remember to add details to the report message explaining for what reason you are reporting the matches. Copy paste the report message, drag and drop the zip files into attachments, fill out other needed details and submit.  

## Compilation

You need Windows, [Git](https://git-scm.com) and the stable Rust toolchain from [rustup.rs](https://rustup.rs).

1. **Clone the repository.** Run `git clone https://github.com/cnordenb/aoe2-rec-parser.git`, then
   `cd aoe2-rec-parser`.
2. **Run the tests.** Run `cargo test`. Every test must end in `ok`.
3. **Build the release binary.** Run `cargo build --release`. The program is
   `target/release/aoe2-rec-parser.exe`; it runs without installation.

## Contributing

Anyone is welcome to open an [issue](https://github.com/cnordenb/aoe2-rec-parser/issues) to submit a bug report or suggest a new feature. Alternatively, you may fork or copy the repository and take it in any direction you wish.

If you wish to contribute work into this repository, please consult [CONTRIBUTING.md](.github/CONTRIBUTING.md) before any commits or pull requests.

## Maintaining

To keep aoe2-rec-parser working and up to date, see [MAINTAINER.md](documentation/MAINTAINER.md).

## Acknowledgements

Development of aoe2-rec-parser was accelerated with Claude Opus 5.5.

The layout of the recording format was learned from [aoc-mgz](https://github.com/happyleavesaoc/aoc-mgz) by happyleavesaoc, and the
names of maps, game types and settings come from
[aoc-reference-data](https://github.com/SiegeEngineers/aoc-reference-data).

The match lists of "Fetch by profile ID" come from the [aoe2companion API](https://github.com/denniske/aoe2companion-api) by Dennis Keil.

Recordings are fetched via the game's official site (aoe.ms / api.ageofempires.com).

Age of Empires II © Microsoft Corporation. AoE2 Rec Parser was created under Microsoft's "[Game Content Usage Rules](https://www.xbox.com/en-us/developers/rules)" using assets from Age of Empires II: Definitive Edition, and it is not endorsed by or affiliated with Microsoft.
