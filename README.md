<p align="center">
  <img src="images/EH3D_BANNER.svg" alt="EH3D-GERBERVIEWER banner" width="100%">
</p>

# <img src="images/brand/icon-64.png" alt="" width="40" height="40" align="absmiddle"> EH3D-GERBERVIEWER
<p align="center">🇺🇸 <b>English</b> | <a href="README_spa.md">🇪🇸 Español</a> | <a href="README_fra.md">🇫🇷 Français</a> | <a href="README_ita.md">🇮🇹 Italiano</a> | <a href="README_deu.md">🇩🇪 Deutsch</a> | <a href="README_zho.md">🇨🇳 中文</a> | <a href="README_jpn.md">🇯🇵 日本語</a> | <a href="README_por.md">🇵🇹 Português</a></p>

### A light viewer of Gerber layers and drill files: pictures, measures and alignment checks

<p align="center">
  <img src="https://img.shields.io/badge/License-GPL%203.0--or--later-blue.svg" alt="GPL 3.0 or later">
  <img src="https://img.shields.io/badge/Stack-Rust-DEA584.svg" alt="Rust">
  <img src="https://img.shields.io/badge/Languages-8-00E5FF.svg" alt="Languages">
  <img src="https://img.shields.io/badge/Version-0.1.4-0f6cbd.svg" alt="Version">
  <img src="https://img.shields.io/badge/Maturity-functional-4CAF50.svg" alt="Maturity">
</p>

---

**Honesty check - what actually runs today:** a Rust library and a command line program (`eh3d-gerberview`) with 284 tests that run on a computer: draws Gerber layers and drill files as an SVG picture, measures tracks and gaps and checks that the layers line up. It has a window (built with `--features gui`) that shows the layers one over the other with zoom and panning, but the window has not been looked at on a screen yet; it has not been tried on a machine and it has not been checked against a collection of real files.

---

> **Safety and security status:** this program does not control any machine and is not a safety system. What it produces must be checked by a person before anything is run on a machine; nothing here has run on real hardware.


## 📋 At a glance

| | |
|---|---|
| Version | `0.1.4` |
| Maturity | Functional |
| Tests | 284 |
| Stack | Rust |
| On real hardware | Not tried: nothing here has run on a machine |

**Jump to:** [Overview](#-overview) · [Architecture](#-architecture) · [Quick start](#-quick-start) · [Testing](#-testing) · [Structure](#-repository-structure) · [Related](#-related-projects)

## 🚦 Project status

Each line is one part of this repository and the light says how far it is today. It is written from what the repository can show (tests, builds, runs), not from what is planned.

🟢 Done and verified · 🟡 Works, with known limits · 🟠 Partly done or not verified yet · 🔴 Not done or not working

| Area | State | What it means here |
|---|---|---|
| Core | 🟡 | draws Gerber layers and drill files as an SVG picture, measures tracks and gaps and checks that the layers line up; tested on a computer with normal and damaged input, not with a collection of real files. |
| Command line | 🟡 | `eh3d-gerberview` runs the same functions as the library and prints the result; every error comes back as a message and a non-zero exit code. |
| Tests | 🟡 | 284 tests pass (`cargo test`), with normal cases, edge cases and damaged input. |
| Security | 🟡 | Plain safe Rust (`forbid(unsafe_code)`): nothing panics on the files it is given and a bad value is an error with its reason; no independent review. |
| Window | 🟠 | Written (egui, `--features gui`): add or drop several layers and drill files, show or hide each, zoom and pan, measure, check the alignment, export the picture as SVG; its logic is tested, but it has not been built or looked at on a screen yet. |
| Real hardware | 🔴 | Not tried: nothing here has been run on a machine. |
| Documentation | 🟡 | README in eight languages, the changelog and the two pictures drawn from `docs/`. |

## 🎯 Overview

* **The shapes** (`src/scene.rs`, `eh3d-geometry`): pads (round, rectangular, obround), tracks with their width, regions and arcs, all in millimetres whatever the units of the file; the holes of a drill file become discs of the diameter of their tool. Step and repeat blocks are drawn as their copies, up to `step_repeat_max_commands` commands. The copies are made along Y first and then along X, and each starts with the aperture, polarity and transforms the block started with. Clear polarity takes copper away in the order of the file, block apertures are drawn at each flash, and aperture holes, polygon apertures and every macro primitive (those that clear, moire and thermal included) are made as they are (`compose_layers`); a cut shape becomes a region, a hole being joined to its outline by a slit of no width. What cannot be drawn exactly (a macro that cannot be read, a repeat or a composition past its limit, a negative image) is listed, once each. A track drawn with a rectangular pen is the swept rectangle (the segment and the pen, a polygon), not a line with round ends.
* **The picture** (`src/svg.rs`): every layer is a group with its own colour (from the extension of the file) and transparency, the board seen from above with y up; an empty list of layers gives a small empty picture, and names and colours are escaped and checked.
* **Measures and checks** (`src/measure.rs`, `src/align.rs`): the narrowest track, the distance between two pads, the smallest gap between round pads and tracks (edge to edge, 0 where they touch), the layers whose centre is off, and the holes that are not inside the copper. `check` says when there are no layers to compare instead of claiming that they line up, and `measure` takes exactly one layer. Every command also takes `--max-bytes N` (a larger file is refused before it is read, with the message in the language of the system) and `--arc-tolerance MM` (how closely arcs are followed). The holes are held against the layer that is copper, told by its `.FileFunction` attribute or its name (`copper_layer_by_role`). A layer is coloured by what its `.FileFunction` attribute says (copper of the top, of the bottom or of an inner layer, mask, legend, paste, outline), and `render` names it with that function; the extension is used when there is none or `colour_by_attribute` is off.
* **What may be missing is said:** the window shows the warnings of the readers (in its language) and what of a file is not drawn exactly, `measure`, `ruler` and `gap` write it on the error output, and `--exact` also refuses a file with no end command or no units, or whose coordinate format or zeros had to be supposed. `check` reports layers with nothing to draw, a drill file with no hole and a slot outside the copper, and `gap --min` does not pass when copper may be missing from a layer.

## 🧩 Role in EH3D

EH3D-GERBERVIEWER is one program of the EH3D Fabrication Suite. It works as a library and a command line and, built with `--features gui`, as a window in the look the other programs of the suite share. It reads and writes plain files, so it can be used on its own or between the other programs.

## 🏛️ Architecture

<p align="center">
  <img src="images/architecture.svg" alt="EH3D-GERBERVIEWER architecture: who uses it, what it holds and what it depends on" width="100%">
</p>


How the parts of this repository fit together: who uses it, what it holds and what it depends on. The picture is drawn from `docs/architecture.json` and checked against the code.

## ✨ Features

* **A library and a command line:** every command of `eh3d-gerberview` is a function of the library, so another program of the suite can call it without starting a process.
* **Tests with damaged input:** the tests also feed empty files, garbage, huge numbers and cut files, and none of them may panic.
* **No guessing:** a value that does not make sense is an error that says which value and why, never a result that only looks right.
* **No unsafe code:** `#![forbid(unsafe_code)]` in the library and the program.
* **A drill file is told by its header, and the layers are checked against public files:** a file that starts with `M48` is read as a drill file whatever its extension is (`.txt`, `.nc`, none), `check` compares only the centres of the layers (so a solder mask bigger than the copper lines up), and a test draws the public Gerber files of the readers inside the box their summaries expect.

## 🔒 Security & Safety

| Threat | Defense |
|---|---|
| A damaged, truncated or empty file | no panic: the tests cut valid input at every position and feed garbage |
| A number that makes no sense (negative, not finite, absurdly large) | refused with an error that names the value; nothing is rounded into something plausible |
| Unsafe memory use | plain safe Rust with `forbid(unsafe_code)` |

**What is not defended:** a result that was produced cleanly is not a verified result. Nothing here knows the limits of a machine, and the program has had no independent review. Report a vulnerability privately (see [SECURITY.md](SECURITY.md)).

**The project of the suite.** A `.eh3d` file holds one branch for each program. `project info FILE.eh3d` shows the job (the layers of the branch `manufacturing/`, which is a `.eh3dproj` package) and the picture kept in the project, and `project render FILE.eh3d` draws the layers of the job and keeps the picture in the branch `gerberviewer/`, with a copy of the layers it was made from and the content of the branch they came from. No other branch changes. When the job changes afterwards, `project info` says that the picture is out of date and ends with 2.

In the window, each layer has its own opacity and a place in the stack, a layer that is hidden or almost invisible is warned, the ruler takes two clicks on the selected layer and measures from the pad or vertex it catches (mm, inches or mils), a dropped `.cfg` file gives the settings, and a dropped `.eh3d` file opens the layers of its job so that the picture can be saved back to the project.

## 🔌 Interfaces

The library is `eh3d_gerberviewer` (`use eh3d_gerberviewer::...`); the command line is `eh3d-gerberview`. The commands are these; each prints its result on the standard output and reports an error on the standard error with a non-zero exit code. There is no network access.

The exit code follows the convention of the suite: 0 when the run went well, 1 when a check was not passed or the work failed (for example a file that cannot be read) and 2 when the command line was used wrongly (an unknown command or option, or something a command needs that is missing). `gap --min` ends with 1 when the gap is below the minimum: the check ran and was not passed. `check` ends with 1 when it is not passed, and also when it finds nothing but could not look at part of the files (a layer not drawn exactly or that may be cut short, drill files with no copper layer to hold the holes against, nothing to compare): that result is inconclusive, not a pass. `inconclusive_exit_zero = yes` in the file of `--config` ends an inconclusive run with 0, and the output still says it.

```text
EH3D-GERBERVIEWER/
├── src/
│   ├── align.rs                                 a part of the logic
│   ├── browse.rs                                the list of files of the window that opens a file
│   ├── cli_args.rs                              the arguments of the command line, the same file in every small utility
│   ├── draw.rs                                  what the window draws: the shapes and the triangles of the regions
│   ├── eh3dfile.rs                              the .eh3d project: the job in, the picture in its own branch, out of date told
│   ├── gap.rs                                   the exact gap between two objects of any kind, and between two layers
│   ├── gui.rs                                   the window (egui, with the gui feature): draws the state and passes on what the person does
│   ├── lang.rs                                  the words of the window in the eight languages
│   ├── layers.rs                                the stack of layers: opacity, order, warnings and a software picture
│   ├── lib.rs                                   the library: what every command uses
│   ├── main.rs                                  the command line
│   ├── measure.rs                               a part of the logic
│   ├── ruler.rs                                 the ruler: snap to vertices and pad centres, distance and angle
│   ├── scene.rs                                 a part of the logic
│   ├── settings.rs                              the settings from the configuration file, with a range for each
│   ├── shot.rs                                  the picture mode of the window (--shot): its arguments, read and checked without a screen
│   ├── svg.rs                                   a part of the logic
│   ├── viewport.rs                              zoom and pan of the picture, in plain numbers
│   ├── window.rs                                the state of the window, no screen needed
│   ├── repeat.rs                                the copies of a step and repeat, written out before the shapes are made
│   └── compose.rs                               a layer composed in order: clear polarity, block apertures, holes and macros
├── tests/
│   ├── fuzz.rs                                  fuzz tests with a fixed seed: damaged files, cuts and odd numbers
│   ├── golden.rs                                tests of the output of the commands on the example files, worked out by hand
│   ├── viewer.rs                                tests of the library and the command line
│   ├── window_cli.rs                            tests that a build without the gui feature stays a command line
│   ├── gap.rs                                   tests of the gap: formulas, touching, order and the command
│   ├── layers.rs                                tests of the stack: opacity as a whole, order, limits and warnings
│   ├── ruler.rs                                 tests of the ruler: snap, tolerance, units, angle and the command
│   ├── settings.rs                              tests of the configuration file: ranges, lines, limits and damaged copies
│   ├── reqs.rs                                  tests of the register of requirements: each names a test that exists and a state that agrees
│   ├── project.rs                               tests of the project: branches, out of date, command line and window
│   ├── step_repeat.rs                           tests of step and repeat: copies, limit and notes
│   └── compose.rs                               tests of the composition: cuts, holes, blocks, macros and limits
├── examples/
│   ├── sample.gtl                               a sample to try the program with
│   ├── sample.ncd                               a sample to try the program with
│   └── gerberview.cfg                           the settings with their defaults, to copy and change
├── docs/
│   ├── architecture.json                        data of the Architecture picture
│   ├── NOT_YET.md                               good ideas that are left out of this version, with why and when
│   ├── REQUIREMENTS.md                          the register of requirements: state, evidence and the test of each
│   ├── SCOPE.md                                 what the program is for, what it will not do and what it never decides
│   ├── STATUS.md                                what exists, what is missing and what is still open
│   └── structure.json                           data of the Repository Structure picture
├── tools/                                       CI check, README check and the picture tools
├── images/                                      banner and the Architecture and Repository Structure pictures
├── .github/                                     CI and release workflows, issue and pull-request templates
├── eh3d.project.json                            manifest: version, role, maturity and build command
├── Cargo.toml Cargo.lock                        the workspace and its locked dependencies
├── rust-toolchain.toml                          the pinned Rust toolchain
├── CHANGELOG.md                                 what changed in each version
├── AGENTS.md                                    the rules for anyone who changes the repository
├── SECURITY.md SUPPORT.md                       how to report a vulnerability and where to ask
└── CONTRIBUTING.md CODE_OF_CONDUCT.md LICENSE   how to contribute, the code of conduct and the licence
```

## ⚙️ Configuration

The values that a person tunes live in a configuration file of `key = value` lines (`examples/gerberview.cfg` lists every key with its default and its range): the snap tolerance of the ruler, the unit of a measure, the opacities of the layers and the limits of layers and of compared pairs. It also holds the limit of the step and repeat copies (`step_repeat_max_commands`) and the composition of a layer (`compose_layers`, `compose_max_items`, `compose_max_cuts`). The commands `render`, `info`, `measure`, `check`, `ruler` and `gap` read it with `--config FILE`; a value outside its range, an unknown key or a key written twice is an error that names its line. The rest is given as arguments of the command line (see Interfaces), and every default is written in the help of the command (`eh3d-gerberview help`). The fixed limits live in the code as named constants and are covered by tests.

## 🚀 Quick start

You need a stable Rust toolchain (1.89 or newer).

```bash
cargo build --release
cargo test
cargo run --release -- info examples/sample.gtl examples/sample.ncd
cargo run --release --features gui   # the window
cargo run --release --features gui -- --shot screen.png examples/sample.gtl   # a picture of the window
```

To take a picture of the window without opening it by hand, run it with `--shot FILE.png` (also `--size WxH`, `--theme forge|dark|light`, `--wait N`, `--lang CODE`, `--open FILE`, `--replace`): it opens at that size, saves the PNG, keeps no settings and closes by itself (exit code 0 when the file was written, 1 when it was not, 2 for wrong arguments).

## 🧪 Testing

The suite has 284 tests (`cargo test`, run on Windows and Linux in the CI). They check the normal cases, the edge cases and damaged input: empty files, garbage and cut files never panic. The CI also runs `cargo fmt --check`, `cargo clippy` with warnings as errors and `python -I tools/ci_validate.py`.

## 🏗️ Build & Release

The version lives in `Cargo.toml` and in `eh3d.project.json`; each version has its entry in [CHANGELOG.md](CHANGELOG.md). `build.bat` / `build.sh` build the program, `test.bat` / `test.sh` run the tests and `run.bat` / `run.sh` run it with a sample. Releases are published on GitHub.

### Downloads

Each release has the program with its window for Windows (64 and 32 bits), Linux (64 bits) and macOS (Apple silicon and Intel), as `<name>-<version>-<system>.zip` (Windows) or `.tar.gz` with the program, the licence, the readme, the icon and the examples. The files are built by GitHub Actions, listed in `SHA256SUMS` and signed with the EH3D key. To check a download, compare its hash with the `.sha256` file next to it (`sha256sum -c`) and check its signature with the `.sig` file next to it (`ssh-keygen -Y verify`).

## 📂 Repository Structure

<p align="center">
  <img src="images/repository-structure.svg" alt="Repository structure of EH3D-GERBERVIEWER" width="100%">
</p>

<details>
<summary>Text version of the tree</summary>

```text
EH3D-GERBERVIEWER/
├── src/
│   ├── align.rs                                 a part of the logic
│   ├── browse.rs                                the list of files of the window that opens a file
│   ├── cli_args.rs                              the arguments of the command line, the same file in every small utility
│   ├── draw.rs                                  what the window draws: the shapes and the triangles of the regions
│   ├── eh3dfile.rs                              the .eh3d project: the job in, the picture in its own branch, out of date told
│   ├── gap.rs                                   the exact gap between two objects of any kind, and between two layers
│   ├── gui.rs                                   the window (egui, with the gui feature): draws the state and passes on what the person does
│   ├── lang.rs                                  the words of the window in the eight languages
│   ├── layers.rs                                the stack of layers: opacity, order, warnings and a software picture
│   ├── lib.rs                                   the library: what every command uses
│   ├── main.rs                                  the command line
│   ├── measure.rs                               a part of the logic
│   ├── ruler.rs                                 the ruler: snap to vertices and pad centres, distance and angle
│   ├── scene.rs                                 a part of the logic
│   ├── settings.rs                              the settings from the configuration file, with a range for each
│   ├── shot.rs                                  the picture mode of the window (--shot): its arguments, read and checked without a screen
│   ├── svg.rs                                   a part of the logic
│   ├── viewport.rs                              zoom and pan of the picture, in plain numbers
│   ├── window.rs                                the state of the window, no screen needed
│   ├── repeat.rs                                the copies of a step and repeat, written out before the shapes are made
│   └── compose.rs                               a layer composed in order: clear polarity, block apertures, holes and macros
├── tests/
│   ├── fuzz.rs                                  fuzz tests with a fixed seed: damaged files, cuts and odd numbers
│   ├── golden.rs                                tests of the output of the commands on the example files, worked out by hand
│   ├── viewer.rs                                tests of the library and the command line
│   ├── window_cli.rs                            tests that a build without the gui feature stays a command line
│   ├── gap.rs                                   tests of the gap: formulas, touching, order and the command
│   ├── layers.rs                                tests of the stack: opacity as a whole, order, limits and warnings
│   ├── ruler.rs                                 tests of the ruler: snap, tolerance, units, angle and the command
│   ├── settings.rs                              tests of the configuration file: ranges, lines, limits and damaged copies
│   ├── reqs.rs                                  tests of the register of requirements: each names a test that exists and a state that agrees
│   ├── project.rs                               tests of the project: branches, out of date, command line and window
│   ├── step_repeat.rs                           tests of step and repeat: copies, limit and notes
│   └── compose.rs                               tests of the composition: cuts, holes, blocks, macros and limits
├── examples/
│   ├── sample.gtl                               a sample to try the program with
│   ├── sample.ncd                               a sample to try the program with
│   └── gerberview.cfg                           the settings with their defaults, to copy and change
├── docs/
│   ├── architecture.json                        data of the Architecture picture
│   ├── NOT_YET.md                               good ideas that are left out of this version, with why and when
│   ├── REQUIREMENTS.md                          the register of requirements: state, evidence and the test of each
│   ├── SCOPE.md                                 what the program is for, what it will not do and what it never decides
│   ├── STATUS.md                                what exists, what is missing and what is still open
│   └── structure.json                           data of the Repository Structure picture
├── tools/                                       CI check, README check and the picture tools
├── images/                                      banner and the Architecture and Repository Structure pictures
├── .github/                                     CI and release workflows, issue and pull-request templates
├── eh3d.project.json                            manifest: version, role, maturity and build command
├── Cargo.toml Cargo.lock                        the workspace and its locked dependencies
├── rust-toolchain.toml                          the pinned Rust toolchain
├── CHANGELOG.md                                 what changed in each version
├── AGENTS.md                                    the rules for anyone who changes the repository
├── SECURITY.md SUPPORT.md                       how to report a vulnerability and where to ask
└── CONTRIBUTING.md CODE_OF_CONDUCT.md LICENSE   how to contribute, the code of conduct and the licence
```

</details>

## 🗺️ Roadmap & Known limits

**Known limits today**

* The window has not been looked at on a screen yet.
* It has not been tried on a machine nor with a collection of real files, and it has had no independent review.
* The smallest gap inside one layer (the command `measure` and the button that measures the layer in the window) compares only round pads and tracks; rectangular pads and regions are compared by the command `gap`, between two layers.
* The window draws the overlapping shapes of one layer one over the other, so the opacity adds up where they meet.

**Next**

* Look at the window on a screen and finish it: check that the pads and tracks it marks after a measure are the right ones.
* Draw each layer with its opacity as a whole, so that it does not add up where the shapes of one layer overlap.
* Try it with real files and with the other programs of the suite.

## 🌍 Languages

README and texts exist in English, Spanish, French, Italian, German, Chinese, Japanese and European Portuguese.

## 🔗 Related Projects

* [EH3D-CORE-LIBS](https://github.com/JuanenRac/EH3D-CORE-LIBS): the readers of Gerber, Excellon and G-code
* [EH3D-COMMON](https://github.com/JuanenRac/EH3D-COMMON): the project container and the shared types of the suite
* [EH3D-SUITE-LAUNCHER](https://github.com/JuanenRac/EH3D-SUITE-LAUNCHER): the hub that finds and starts the programs of the suite
* [EH3D-ISOCAM](https://github.com/JuanenRac/EH3D-ISOCAM): isolation milling of copper
* [EH3D-STENCILCAM](https://github.com/JuanenRac/EH3D-STENCILCAM): solder paste stencils

## 📚 Documentation

* [Changelog](CHANGELOG.md)
* [Scope](docs/SCOPE.md): what the program is for, what it will not do and what it never decides.
* [Requirements](docs/REQUIREMENTS.md): the register of capabilities, the state of each and the test that shows it.
* [Status](docs/STATUS.md): what exists, what is missing and what is still open.
* [Not yet](docs/NOT_YET.md): good ideas that are left out of this version.
* [Rules for changing the repository](AGENTS.md): the rules for anyone who changes the repository.
* [Architecture and structure data](docs/architecture.json): the data the two pictures are drawn from.

## 🤝 Contributing & Community

* Before a pull request run `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` and `python -I tools/ci_validate.py`: all must pass. See [CONTRIBUTING.md](CONTRIBUTING.md) and the [code of conduct](CODE_OF_CONDUCT.md).
* The README exists in eight languages: a change to the text is made in all eight files, and the two pictures are drawn from `docs/architecture.json` and `docs/structure.json` by `tools/make_architecture.py` and `tools/make_structure.py`.
* Report a vulnerability privately: [SECURITY.md](SECURITY.md). Questions, ideas and reports: electrohobby3d@gmail.com ([SUPPORT.md](SUPPORT.md)).

## 👤 AUTHOR

**JuanenRac (Electro Hobby 3D)** · electrohobby3d@gmail.com

## 📜 LICENSE

Software: GPL-3.0-or-later. See [LICENSE](LICENSE). Hardware designs of the suite use CERN OHL-S.
