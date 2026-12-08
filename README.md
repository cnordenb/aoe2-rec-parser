[![GitHub last commit](https://img.shields.io/github/last-commit/cnordenb/aoe2-rec-parser)](#)
[![language](https://img.shields.io/badge/language-Rust-DEA584)](#)
[![license](https://img.shields.io/badge/license-MIT-007FFF)](LICENSE)
[![testing](https://img.shields.io/badge/testing-yes-C3FF00)](documentation/TESTS.md)
[![maintainable](https://img.shields.io/badge/maintainable-yes-00FF72)](documentation/MAINTAINER.md)

# AoE2 Rec Parser

## Description

A Windows desktop application that reads Age of Empires II: Definitive Edition recorded games (.aoe2record files), opened by drag and drop or a file dialog, and shows their match data, player data, chat and averages, for players who want to review their games.

## Usage

Download `aoe2-rec-parser.exe` from the repository's [Releases](https://github.com/cnordenb/aoe2-rec-parser/releases) and run it; it needs no installation. Drop one or more
`.aoe2record` files onto its window, or choose **File > Open** (Ctrl+O). For each recording it shows the date played,
in UTC, and the game length, in in-game time. A file that cannot be read is named with the reason.

Recordings are found in `%USERPROFILE%\Games\Age of Empires 2 DE\<your id>\savegame`.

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
