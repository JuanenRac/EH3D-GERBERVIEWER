# Changelog

All notable changes to this project are documented here.

## [Unreleased]

## [0.2.2] - Fuller composition, drill routes and a window that keeps answering (not tried on a screen)

**Drawing and checks:** routes of drill files, planes with thousands of clearances, holes held against the copper and the smallest gap between separate pieces of copper.

**Honest results:** what is not drawn exactly, may be cut short or could not be taken away is told.

**Window and files:** it answers while a file is read, its messages are in eight languages and pictures are not written over without asking.

The window changes were not tried on a screen.

### Added

- **`compose_max_edges`** (1 000 000 by default): the most edges one cut of a clear shape may work on has a setting of its own; it was taken from `compose_max_cuts`.

### Fixed

- **The window answers while a file is read (changes behaviour; not tried on a screen):** a layer, a project, a newer revision or a configuration file that composes the layers in another way was read on the thread of the window, which froze for as long as it took. The files are now read one after another on a thread of their own, with a sentence and a turning wheel in the status bar, in the eight languages. What is done meanwhile stays: a layer that is taken out does not come back. The picture mode (`--shot`) still reads before it draws. Tests in `src/window.rs`.
- **The window tells what the check finds, what a layer does not draw exactly and a value that is not valid in the eight languages (fix):** these sentences were in English inside a translated frame. The command line stays in English.
- **The help says that the unit of the settings is that of `ruler`:** `measure` always writes millimetres.

### Fixed (build and documents)

- **A pull request that changes only documents runs the tests** that read them.
- **`build.bat` ends with an error when the build fails**, and both build scripts build the program with its window, as the releases do.
- **The documents say what the program does:** there are no macOS binaries, the limits of the threat model, the exit code in the example settings file and the version of the shared library are corrected.
- The tools shared by the repositories are up to date.
- The test over a private collection of boards also composes each layer, and fails when more than half of the samples are refused.

### Added

- **The routes of a drill file are drawn** (`M15` / `G01` / `G02` / `G03` / `M16`) as tracks of the width of the tool, and checked against the copper like slots. They were only noted.

### Fixed

- **A plane with thousands of clearances is cut:** the clear shapes that follow each other are taken away together, and one cut may hold a million edges with the usual settings. A plane with more than a few hundred holes came out solid after half a minute or more.
- **`render` cannot destroy a file:** the picture must end in `.svg`, and one that is there is written over only with `--replace`. A layer given in the place of the picture (`.ger`, `.pho`, `.art`, `.nc`, `.txt`) was replaced by the picture.
- **The window asks before it writes over a picture** (asking for it again writes it) and writes it whole, through a file beside it.
- **The holes are held against the copper itself:** `check` and the window tell a hole that is inside the box of the copper and has no copper under it (at its centre or round its rim, in any copper layer), as a drill file that is shifted or mirrored does. The setting `holes_need_copper = no` leaves only the box, for boards with mounting holes in the same file.
- **The smallest gap of `measure` is between separate pieces of copper:** pads and tracks that touch (also through a rectangular pad or a region) are one piece. Any track with a corner gave 0.000.
- **Two files that may be cut short are not called the same:** the comparison of the window says it is inconclusive, as `diff` does.
- **`project render` tells what its picture does not show:** it takes `--exact`, `--config`, `--max-bytes` and `--arc-tolerance` like `render`, and what is not drawn exactly, may be cut short or is hidden in the window is kept beside the picture (`warnings.txt`) and shown by `project info`.
- **Settings read in the window apply to the open layers:** when the way of composing changes, they are read again.
- **The exit code no longer depends on the words of a file name,** and a settings file written wrong ends with 2 whatever the fault.
- **`--version`** says the version, and `gap` says when both layers are the same file.
- **A hole that cannot be placed is told:** a cut whose hole has no outline to hold it no longer loses the hole in silence; the shape is left out and the layer says it.
- **What could not be taken away is no longer drawn as copper:** when a clear shape, a hole of an aperture or the inversion of a negative image could not be made (the limit of cuts, or a shape the booleans refuse), the shape stayed whole. It is now left out and the layer says `a shape that could not be cut is not drawn`, in the eight languages in the window.

## [0.2.1] - Pending changes of the viewer

### Added

- **A picture of the window in the README**, in the eight languages, written by the picture mode (`--shot`) of the published program.

### Changed

- **The shared libraries are pinned again:** the workflows build against EH3D-COMMON v0.5.6 and EH3D-CORE-LIBS v0.2.4, and the check of the third-party notices uses the tool of EH3D-COMMON v0.5.6.

### Added

- **Two revisions of a layer are compared:** the command `diff OLD NEW` says the area removed and added and the box of the changes (`--out` writes an SVG picture; it ends with 1 when they differ), and the window has `Compare with...`, which draws what stays in grey, what was removed in red and what was added in green. Shapes that differ by less than the pixel are never called the same. In the eight languages; the drawing has not been looked at on a screen.
- **The function of a layer can be chosen by hand:** in the window and with `--function LAYER=FUNCTION` of `render` and `check`; it gives the layer its colour and its role.
- **The window remembers the function chosen by hand:** it is kept for each file (for a layer of a project, for the project and the file of the job) in `gerberview-functions.txt` in the settings folder of the user, and comes back when the file is opened again; `As the file says` forgets it. A file that now says another function, or is now a drill file, is read as it says and the window tells it; a damaged file of choices is not used, is told, and is copied to `.bak` before it is written again. The command line does not use it.

## [0.2.0] - Built against the current shared libraries

**No macOS binaries in this release:** GitHub does not assign macOS machines at present. They come back when it does.

## [0.1.9] - Built against the current shared libraries

**No macOS binaries in this release:** GitHub does not assign macOS machines at present. They come back when it does.

- The workflows build against the newest released versions of the sibling libraries of the suite.

### Fixed

- **`gui` with an unknown option is a wrong use (fix, changes behaviour):** the option was taken as the name of a layer to open; it now ends with 2.

### Added

- **The ruler of the window shows what it is doing:** the point a click would catch is ringed, the measure follows the pointer until the second click, its length is written on the picture, the pads and tracks it caught are painted in the colour of the accent (a region is not, so that a whole pour does not light up for one corner), and Esc or a right click forgets the measure. Its logic has a test; the drawing has not been looked at on a screen.
- **New setting `window_fill_max_work`** (20000000): the most work the window spends filling the regions of one layer; past it a region is drawn as an outline and the layer says how many are (in the eight languages); 0 outlines them all.

### Fixed

- **The window paints a layer with its opacity as a whole:** where pads, tracks and regions of one layer overlap they no longer get more solid; layers still add up over each other. The layers are painted into one picture of the area, and what the measure or the ruler marks is drawn over it in the colour of the accent. With tests on the pixels of the picture; nobody has looked at it on a screen.
- **The ruler no longer looks at every shape each time the pointer moves:** the points that can catch a click are indexed by the part of the board they are in, the first time the ruler looks at a layer. On a layer of 480000 shapes made for the test, a release build on a CI runner took 3.0 ms per click looking at every shape and 3 µs with the index, which takes 68 ms to make.
- **Big layers in the window:** the layers are painted again only when the view, the size or a layer changes, so moving the pointer or measuring does not paint them again; shapes outside the view are skipped, and the box of each layer is worked out once. Loading a layer and painting it while the view is moved still grow with its number of shapes: a layer of 320001 shapes made for the test was painted at 1600 x 900 in 63 ms (44 ms zoomed in ten times) in the same release build.
- **The window fills regions of more than 400 corners:** a cut pour or an inverted negative image was drawn as an outline only. A region is now filled in horizontal strips by the even-odd rule, so holes joined by a slit stay empty and the number of triangles grows with the number of corners. Tried with tests on rings of up to 60000 corners; nobody has looked at it on a screen.
- **A configuration file opened after the layers applies `colour_by_attribute` to them:** the layers that were open kept the colour they had. With a test.

### Changed

- **One word for one thing in the translations:** Spanish says "archivo" (it said "fichero" in places); Italian says "livello" for a layer of a Gerber or drawing file. The term the suite already used most was taken; no native speaker reviewed it.

## [0.1.8] - A flashed macro or block can no longer hang the viewer or fill the memory

- The workflows build against the EH3D-CORE-LIBS whose file readers limit what a small hostile file can make them do.

### Fixed

- **A layer that flashes a big aperture macro many times no longer hangs the program or fills the memory:** the macro of an aperture was worked out again for every flash, and nothing limited the shapes the flashes of a composed layer made. Each aperture is now worked out once, and the flashes of a layer may ask for twenty times `compose_max_items` shapes and points together; past it the rest of the flashes are left out and the layer says that it is not complete. Two new tests.

## [0.1.7] - Current reader limits and checksum list

- This release is built against EH3D-COMMON v0.5.0 and EH3D-CORE-LIBS v0.2.0.
- Releases carry a `SHA256SUMS` file with the SHA-256 of every file; the README files say so.

- The workflows build against the current EH3D-COMMON and EH3D-CORE-LIBS; the older pinned versions no longer had every crate the code needs.

### Fixed

- The documentation matches the releases: the window is built by the release workflow and has not been looked at on a screen, and the files of a release are listed in `eh3d-release.json`.

## [0.1.6] - Threat model and tidier CI

### Added

- **A threat model** (`docs/THREAT_MODEL.md`, linked from the README files in the eight languages and listed in the Repository Structure): what the program protects (the honesty of what it shows and measures, and the computer that opens a file somebody else made), what it does not trust, the entry points (the layer and drill files with their size limit, what cannot be drawn exactly, the amount of work a file can ask for, the settings file, the SVG, the output file and the project), the controls that stand and what stays open, among it that nothing was compared with real boards and that the temporary file of the command line has a fixed name.

### Changed

- **The workflows are checked by zizmor, as advice:** `.github/workflows/zizmor.yml` calls the shared reusable workflow, pinned by its full commit; only a finding of high severity fails the run, and everything from low severity up is listed in the summary of the run.

- **A clone of a sibling repository is tried again, three times, when the network fails:** the steps of the workflows that clone or fetch a sibling (or the tool of the third-party notices) wait a few seconds and try again before they fail, so that a runner that is slow to reach GitHub does not turn the run red.

- **The Rust job says when the tests leave folders in the temporary folder:** a last step on Linux counts the folders named `eh3d*` or `p3dp_cli_*` that remain and writes a warning; it never fails the job.

- **A `release-checked` profile:** the release build with the checks of overflow on (`cargo test --profile release-checked`), so that an integer that overflows is a panic and not a wrap; the profile of the shipped release is unchanged.

- **`build-test.sh` and `build-test.bat`:** a build that is checked and not kept (`cargo build --release --locked` and `cargo test --no-run --locked`); they never change the version, the manifest or the CHANGELOG.

- **The shared checkers carry the e-mail of the author in their header** (`tools/status_lights.py` and `tools/universal_readme_check.py`), as the other tools do; the body of both is unchanged.

- The README now starts with the name and e-mail of the author.

- **The lints are the same block in every Rust repository of the suite:** `[workspace.lints.rust]` refuses unsafe code and `[workspace.lints.clippy]` denies the default groups plus `dbg_macro`, `todo` and `unimplemented`; every package takes the block with `[lints] workspace = true`.

- **The zoom and pan, the list of files and the command line of the window come from the shared kit:** `browse`, `shot` and `viewport` are `eh3d-gui-kit` of EH3D-COMMON and the languages of the window are `eh3d_i18n::Lang`; the copies are removed and their 25 tests run in the kit. Nothing changes for the person who uses the program.

- The Interfaces section of the README files lists the commands of the command line, as the help prints them; it held a second copy of the file tree.

- The README files say that `project info` ends with 1, not 2, when the picture is out of date (the Japanese text already said so).

- The Repository Structure (text tree and picture) lists the third-party notices and every test file, and the README files link the third-party notices.

- The status page names the tag of EH3D-COMMON that the workflows take.

## [0.1.5] - A negative image is drawn inverted, the transforms of the apertures apply to the pen of a track and a measure marks what it names

- **The exit codes follow the one convention of the suite (changes exit codes):** a check that is not passed (`check` with a finding or with a part that could not be looked at, `gap --min` below the minimum, a project whose picture is out of date) now ends with 1, it was 2; a wrong use (an unknown command, option or setting, a value that is not a number or something a command needs that is missing) now ends with 2, it was 64; a failure of the work stays 1. A script that tests for 2 or 64 must be changed. The help, the README files in the eight languages, the requirements and the tests say and check the new codes. Checked with the tests of the command line only.

- **A negative image (`IPNEG`) is drawn inverted:** the layer is what the box of everything the file draws holds and the image does not (requirement `GRBV-045`). The file has no outline of the board, so the box is the extent of the drawn objects; a negative image with nothing drawn, or one that goes past `compose_max_cuts`, is drawn as positive and the note says so. With 2 tests in `tests/compose.rs` (two pads, the same image as positive, and an empty negative). Nobody has compared it with another viewer on a real negative file.
- **The scale, the turn and the mirror of the apertures (`LS`, `LR`, `LM`) are applied to the pen of a track:** a round pen is scaled, a rectangular pen is scaled, turned by a right angle or mirrored (requirement `GRBV-046`); the notes "a scale / rotation / mirror of the apertures is not drawn" are gone because the pen already carried them and they said the opposite of what was drawn. A rectangular pen turned by any other angle is still said as a track with no usable aperture. With 2 tests in `tests/compose.rs`.
- **The measure of a layer marks what it names in the picture:** the narrowest track and the two shapes of the smallest gap are painted in the colour of the accent until another measure, another layer or another file replaces them (requirement `GRBV-047`, `narrowest_track` in `src/measure.rs`). The drawing of the window is still not covered by tests and has not been looked at on a screen.

- **A layer is coloured and named by its attribute `.FileFunction`:** copper of the top, of the bottom or of an inner layer, solder mask, legend, paste and outline have their colour from what the file says, not from its extension, and `render` names the layer with the function (`top.gtl (Copper L1 Top)`); the window colours the layers it opens the same way. A file without the attribute keeps the colour of its extension. New setting `colour_by_attribute` (yes; `no` gives the extension back). 7 more tests of the Rust code, for the above and for a clear object inside a block that takes away what was drawn outside it. Host-tested only.

- **No workflow runs on a timer any more:** the scheduled triggers (and the notice sent to the central dashboard, where there was one) are removed, so GitHub Actions only works on the software of this repository when it changes or when a person starts it.

- **Every code file carries the header of authorship with the mail of the author:** the name of the repository and the path of the file, the author with his mail and the licence; `tools/headers.py` writes it (`--write`) and `tools/ci_validate.py` fails on a code file without it.
- **The validation of the repository refuses the address of a real machine of the workshop:** `tools/ci_validate.py` (the shared copy) fails when a tracked file holds it and asks for an address of the documentation range (192.0.2.0/24).
- **The readers are tried against the private collection of samples:** `tests/private_corpus.rs` reads every sample of its kind under `EH3D_CORPUS` with the reader of the program, prints its `CORPUS-COUNT` line and fails when there is no sample, when one cannot be read or when the reader panics on one (a sample is named by its number and a short hash, never by its name or content). Without the variable the test says `SKIPPED`; the private run of the suite offers this repository now.

## [0.1.4] - Copies in Y first and a check that cannot verify says so (not tried on real files)

- **A part that could not be checked is not a pass (fix, changes exit codes):** `check` wrote that a layer was not drawn exactly, or that the holes were not checked, and still ended with 0 and could say that the layers line up. It now says that the result is inconclusive and ends with 2: a layer not drawn exactly or whose file may be cut short or in other units, drill files with no copper layer to hold the holes against, and nothing to compare. The window says it too. New setting `inconclusive_exit_zero` (no) gives the exit code 0 back.
- **A `check` that is not passed ends with 2 (changes exit codes):** findings, and the refusal of `--exact`, ended with 1, which is the code of a failure of the work.
- **1 more test** of the Rust code, for the above, on synthetic layers.

- **The copies of a step and repeat follow the Gerber specification (fix):** they are made along Y first and then along X, where they were made along X first, which changed the picture when copies with dark and clear objects overlapped. Every copy now starts with the aperture, polarity and transforms the block started with; what the block loaded carried over into the next copy.
- **What is not applied of the whole image is said (fix):** with `compose_layers = no` the offset, scale, mirror, turn and exchange of axes of the image were left out in silence, and an image scale that differs between the axes was drawn on tracks and arcs without a word. Both are now listed as not drawn exactly.
- **7 more tests** of the Rust code, for the above. Host-tested only.

## [0.1.3] - Repeated panels, clear polarity and block apertures are drawn

- **Clear polarity takes copper away (fix):** every clear shape was drawn as copper, so a pour with clearances showed as solid and the measures and checks were made on copper that is not there. The layer is now composed in the order of the file; a shape that is cut becomes a region, with each hole joined to its outline by a slit of no width.
- **Block apertures are drawn (fix):** a flash of a block aperture was left out. Its content is placed at each flash, a clear flash turning the polarity of everything in it, and `LM`, `LR` and `LS` apply to the flashes.
- **Apertures as they are (fix):** the hole of an aperture is no longer filled, a polygon aperture has its corners instead of the circle round them, and macro primitives that clear, moire and thermal are drawn. A hole of an aperture takes nothing from the copper under it. The image parameters (offset, scale, mirror, rotation, exchange of axes), which were ignored in silence, are applied, and a negative image is said as not drawn exactly.
- New settings `compose_layers` (yes; `no` draws as before and lists what is left out), `compose_max_items` (1000000) and `compose_max_cuts` (100000): past a limit what is left is said as not drawn exactly. Files that need none of this are drawn as before.
- **13 more tests** of the Rust code, for the above.

- **The holes are checked against the copper:** `check` and the window held the holes against the first layer given, so with a legend or a solder mask first the answer was about the wrong layer. The copper layer is now told by the attribute `.FileFunction` of the file or by its name; a layer nothing identifies is taken as before, and when every layer is known not to be copper the holes are not checked and `check` says so. `copper_layer_by_role = no` takes the first layer again.
- **1 more test** of the Rust code, for the above.

- **Step and repeat is drawn:** a panel made with step and repeat showed only the first board, so the copper of every other copy was missing from the picture, the measures and the checks. Every copy is now drawn at its place. The new setting `step_repeat_max_commands` (1000000) limits how many commands the copies may make; a block that would pass it, or any block with 0, is drawn once and said as not drawn exactly, as before. `--config FILE` is now also taken by `render`, `info`, `measure` and `check`.
- **5 more tests** of the Rust code, for the above.

## [0.1.2] - A supposed coordinate format is reported as a doubt

- **Third-party notices in every package (`docs/THIRD_PARTY_NOTICES`):** the packages of the releases now carry the copyright notices and licence texts of the Rust crates and of the data the program is built with, and the CI fails when a new dependency or licence is not in the file.

- **A supposed coordinate format is a doubt (safety):** a drill or Gerber file whose coordinate format or zero suppression had to be supposed may be at another scale, and nothing said so in the window or the checks. It is now treated like the other doubts: the scene says it, `--exact` refuses it and a gap measured on it is not conclusive. The shared readers are taken at v0.1.4, which gives these two warnings, leaves out zero sets and end positions and tells what it passes over. 1 test.

## [0.1.1] - The window says what a layer may be missing and checks no longer pass on copper that was not drawn

- **The window says what a layer may be missing (fix):** the warnings of the readers (a file with no end command, no units, text after its end...) and what is not drawn exactly (a hole left out, routes of a drill file, a macro aperture) were dropped without a word by the window and, for the warnings, by `project render`. They are listed in the results, with the reader's headline in the language of the window.
- **`gap --min` no longer passes on missing copper (fix):** with a macro aperture, a step and repeat or another shape left out, or a file that may be cut or has no units, a gap that is big enough ends with 2 as not conclusive. `measure` and `ruler` now write the same notes, and `measure` says how many rectangular pads, obround pads and regions it did not look at. `--exact` also refuses a file with no end command or no units.
- **`check` no longer calls good what it did not look at (fix):** two layers with nothing to draw "lined up", a slot outside the copper was not looked at (only round holes were) and a drill file with no hole gave "the holes are inside the copper". All three are findings now.
- 6 new tests of these cases.

- **Known limits of the README brought in line with the program:** the command `gap` compares every kind of shape between two layers, while `measure` and the window compare only round pads and tracks inside one layer; the two clicks of the ruler are no longer listed as pending. The eight languages say the same.
- **A picture is never written over a project:** `render OUT.svg LAYER...` with the two arguments the other way round (`render board.eh3d top.gbr`) wrote the picture over the `.eh3d` project and lost the work of every program in it; an output that ends in `.eh3d` is refused now.
- 3 new tests: damaged and cut projects are refused by every command and left as they were, and a hostile name of a layer does not get into the markup of the picture.

## [0.1.0] - Opens the shared project of the suite and measures with layer stacks

- **The reading and writing of the job of an `.eh3d` project are shared:** they are the module `eh3d_project::manufacturing` of EH3D-COMMON, the same for every manufacturing program; the commands, the window and the files of a project do not change.
- **The project of the suite (`.eh3d`):** `project info FILE` shows the job (the branch `manufacturing/`, a `.eh3dproj` package) and what is kept in the project, and `project render FILE` draws the layers of the job and keeps the picture in the branch `gerberviewer/` only, with a copy of the layers it was made from and a reference to the content of the job; a job that changes afterwards makes the picture out of date (exit 2). The other branches keep their content. 11 new tests with invented projects.
- **The window uses the ruler and the layer stack:** two clicks on the selected layer measure from the pad or vertex they catch (mm, inches or mils), each layer has its own opacity and can be raised or lowered, a hidden or almost invisible layer is warned, a dropped `.cfg` file gives the settings and a dropped `.eh3d` file opens its job so that the picture can be saved back. The words are in the eight languages; no person has looked at the window yet.
- The crate `eh3d-project` of EH3D-COMMON is now a dependency; Rust 1.89 or newer is needed.
- **Behaviour tests at the exact edge:** `tests/behaviour.rs` adds 38 deterministic tests without changing the behaviour: the zoom and pan of the window with seeded views, the list of files and the file browser, the triangles of a region (n corners give n minus 2 triangles with the same area, the largest region that is split), the limits of each setting and of the configuration file, the stack of layers (limits, order, warnings, the picture), the gaps and their pair limit, the ruler (the exact tolerance, ties, angles, the three lines in each unit), the header of a drill file, the words of the eight languages and the command line (a picture written twice is the same file, a picture that would overwrite a layer is refused).
- The shared workflow checker (`tools/workflow_hygiene.py`) is the current one of the documentation hub: the filters under a trigger (branches, paths, types) are no longer read as events.
- **Built against the released shared library:** the workflows take the tag v0.3.3 of EH3D-COMMON instead of its main branch.

## [0.0.9] - Exact gap, snapping ruler, layer stack and settings file

- **Requirements with identifiers and tests that name them:** `docs/REQUIREMENTS.md` is the register of what the program must do, one row for each capability with an identifier (`GRBV-001` on), its state (planned, prototype, implemented or validated), how far it is (done, partial, pending or blocked), its evidence and the test that shows it; a capability that is not written names the test that will show it. `tests/reqs.rs` reads the table and fails when a test does not exist, when a state does not agree with the progress or the evidence, when `docs/STATUS.md` does not say the same numbers, when a README does not link the documents or when a document holds a date or a private reference. The five documents of the family (`docs/SCOPE.md`, `docs/REQUIREMENTS.md`, `docs/STATUS.md`, `docs/NOT_YET.md` and `AGENTS.md`) are in the repository and are linked from the eight READMEs.
- **The gap between any two shapes of two layers is measured exactly:** the new command `gap LAYER_A LAYER_B` finds the closest pair between a round, rectangular or obround pad, a track and a region of one layer and those of the other, edge to edge, and names both with their kind; a gap of 0 means they touch or overlap. With `--min MM` the command ends with 2 when the gap is below the minimum, the code of a check that ran and was not passed. Shapes with a number that is not valid are counted and reported instead of hidden, and a comparison of more pairs than the limit is an error that says how many there were.
- **A ruler between two points with snap:** the new command `ruler LAYER X0 Y0 X1 Y1` catches each point with the nearest vertex or pad centre within a tolerance and prints the distance, the two differences and the angle in millimetres, inches or mils (`--unit`), naming the pad, track or region each end caught. This is the logic that a click on the picture will use.
- **A stack of layers with an opacity and an order:** a layer has an opacity from 0 to 1 (anything else is refused and the layer stays as it was), the order of composition can be changed, and the stack warns of a shown layer that is almost invisible or that may be hidden under a solid layer above it. A software picture of the stack paints each layer as a whole, so the opacity does not add up where two shapes of one layer overlap.
- **A configuration file for the tuned values:** `examples/gerberview.cfg` lists, with their defaults, the snap tolerance, the unit, the minimum visible opacity, the opacity of a new layer and the limits of layers and of compared pairs; `--config FILE` reads it in `ruler` and `gap`. A value outside its range, an unknown key or a key written twice is an error that names its line.

## [0.0.8] - Stricter drill header and option checks

- **The CI and the release build take the shared libraries at their newest releases:** the pins of the sibling repositories in the workflows are raised to the releases the program now needs, so that the build and the binaries of a release use them.
- **The README says the maturity of the manifest:** the badge and the Maturity row of the eight READMEs read functional, as the manifest does, and the check of the status lights now fails when they differ.
- **`render` writes the picture through a temporary file and never over a layer:** the SVG is written beside and renamed, so a failure leaves no half picture under its name, and an output that is one of the layers once the paths are resolved (`./a.txt` for `a.txt`) is refused.
- **`render` and `check` say what a layer is not drawn exactly:** each note (clear polarity drawn as dark, step and repeat, a macro aperture) goes to the error output, and the new option `--exact` makes both refuse to write the picture or to judge the layers while there is any.
- **The drill header may be followed by a comment or a setting:** `M48;made by...`, `M48 ;...` and `M48 METRIC` are drill files whatever their name is, as before for `M48` and `M48,...`; `M481` and `M48X1` still are not.
- **An option of another command is refused by name:** `info --exact`, `measure --opacity 0.5`, `check --margin 1` and `render --tolerance 1` end with 64 and say which option does not belong to which command, instead of reading the option as a layer that cannot be opened.
- **`render` refuses an opacity above 1:** `--opacity 7` ends with 64 (the picture used to clamp it to 1 without saying); 0 to 1 is accepted.

## [0.0.7] - Fuzz and golden-output tests and the shared command-line reader

- **The shared validation tools are updated:** the validator also runs the workflow and lessons checks of the suite with their latest rules, including a check to run before every push.
- **The CI validation checks the workflows and the lessons of past CI failures against a baseline:** `tools/workflow_hygiene.py` and `tools/lessons_lint.py` (copies of the shared tools) run in the validation, and only findings that are not in `tools/workflow_hygiene_baseline.json` and `tools/lessons_lint_baseline.json` fail it, so what exists today stays as it is and a new one is caught. `python tools/workflow_hygiene.py --root . --detail` and `python tools/lessons_lint.py --repo .` list the findings.
- **The validation of the CI is the reusable one of the documentation hub:** the job `validate` calls `validate.yml` of EH3D-DOCS (pinned by commit) and the check of the CHANGELOG is a job of its own.
- **Fuzz tests with a fixed seed:** every prefix of the example layer, 400 damaged copies of it and bytes that are not a layer are read into a scene without a panic and without a number that is not finite.

- **The options of the command line are read by the shared `cli_args.rs`:** the same file that the other small programs of the suite carry (an option with no value is an error that names it, a number must be finite), in place of a reader of its own.

- The exit code follows the convention of the suite on the command line: 64 for a wrong use (an unknown command, option or setting, or something that is missing), 1 for a failure of the work.

- **Golden outputs on the example files:** three tests run `info`, `measure` and `check` on `examples/sample.gtl` and `examples/sample.ncd` and compare the output with the numbers worked out by hand from those files (the shapes and the box of each file, the narrowest track, the pads, and the holes inside the copper).

## [0.0.6] - The window with several layers, drills and measurements, and the Windows icon

- **Binaries for every system:** `release-binaries.yml` builds the program with its window for Windows (64 and 32 bits), Linux and macOS (Apple silicon and Intel), packs each one with the licence, the readme, the icon and the examples, writes `SHA256SUMS` and a build manifest, attests their provenance, verifies the artifact as a stranger would, prepares a draft release only after the owner approves it (a dry run is the default) and opens an issue `build-failed` when anything does not finish.
- **The Windows executable carries the icon of the program:** the file shows it in the explorer and the taskbar, together with the name, the description and the version, embedded by `build.rs`; other systems are not affected.
- **A window:** built with `--features gui`, `eh3d-gerberview` with no arguments (or with a single layer file, or `gui [LAYER...]`) opens a window in the look of the other programs of the suite (amber on charcoal, the icon of the program). Layers and drill files are added from the list of files of the window or dropped on it; each one can be shown or hidden and taken out; they are drawn one over the other with the opacity of the parameters, with zoom (wheel) and pan (drag); the narrowest track, the smallest gap and the pads of the chosen layer can be measured; the alignment of the layers and the holes inside the copper can be checked; and the layers that are shown are exported as one SVG picture with the margin of the parameters. The command line works as before, and a build without the feature is only a command line.
- **The window speaks the eight languages:** English, Spanish, German, French, Italian, Japanese, Chinese and Portuguese of Portugal, chosen from the system and changeable in the window.
- **The logic of the window needs no screen:** `window` (layers, parameters, measures, checks, export, status), `viewport` (zoom and pan), `draw` (the shapes and the triangles of the regions), `browse` (the list of files) and `lang` (the words) are plain code with their own tests; `gui` only draws them.
- **A drill file is told by its header:** a file that starts with `M48` is read as a drill file whatever its extension is, and `check` counts it as one.
- **The layers are compared by their centres, and a test says so:** layers with the same centre and another size line up.
- **A test draws the public Gerber files of the readers** inside the box their summaries expect.
- **The commands of the README are run by a test.**
- **A picture mode for the window:** `--shot FILE.png` (built with `--features gui`) opens the window at the size of `--size WxH` (320 to 8192, 1180x760 by default), with `--theme forge|dark|light`, `--lang CODE` and the files of `--open FILE`, waits `--wait N` frames (0 to 3600, 6 by default), saves what it drew as a PNG file and closes by itself. An existing file is never replaced unless `--replace` is given, the window keeps no settings in this mode, the exit code is 0 when the file was written, 1 when it was not (also when the picture does not come back within 600 frames) and 2 for wrong arguments, and a build without the window says so. The arguments are read by plain code with its tests.

## [0.0.5] - Audit fixes, the new reading limits, tests and the application icon

- **The application icon and the logos of the program:** `images/brand/` holds the icon (SVG, PNG sizes, `.ico` and `.icns`), the horizontal and vertical logos in a light and a dark version and the social preview image.
- **Shared checks updated:** the validator also compares the badge and the Version row of the README with the manifest, fails when one of its checks cannot run, and the CHANGELOG step of the workflow reads the base branch from the environment.
- **Safer render:** `render` refuses an output file that looks like a layer or is also an input, so a layer is never overwritten by the picture; `.drd` files are drill files and a name with no dot is not.
- **Limited reading and arc tolerance:** a layer is refused by its size before it is read into memory (`--max-bytes`, message in the eight languages) and `--arc-tolerance` sets how closely arcs are followed.
- **A damaged layer is not drawn in silence:** the notices of the reader are shown, and every command fails (exit code 1) with a layer that has reading errors or nothing to draw.
- **The workflows are hardened:** every action is pinned by its commit with its version in a comment, and the checkouts keep no credentials.
- **More tests:** the measures and the clearance at their limits, the comparison of the layers, the holes outside the copper, the colours of the layers and the picture with odd colours, opacities and names.

## [0.0.4] - CI hardening, toolchain pin and shared validator

- **Faster, bounded CI:** the Cargo build is cached, a run that a newer push supersedes is cancelled, every job has a time limit, and the Rust jobs live in their own workflow that is skipped when only documents or images change.
- **A fixed Rust toolchain:** `rust-toolchain.toml` names the compiler version (with rustfmt and clippy) that the CI installs, so a new stable release cannot turn the lints red without a change here.
- **Monthly dependency updates:** Dependabot opens one grouped pull request a month for the GitHub Actions.
- **A line for every change:** a pull request that changes code must add a line under `[Unreleased]` of this file (`tools/changelog_pr_check.py`; the label `no-changelog` skips it).
- **Shared checks updated:** the validator of the suite checks the text of the banner against the manifest and reads the files that git tracks.
- **`check` says when it had nothing to compare:** with only a drill file, or a single layer, it reports that there are no layers to compare instead of saying that the layers line up.
- **`measure` refuses extra arguments** with a usage error instead of ignoring them.
- **More tests:** the comparison of layers at the exact tolerance, holes that touch the copper, tracks that overlap or run parallel, the limit of shapes that are measured pair by pair, colours and opacities that are not valid, the names of layers in the picture and every command of the command line. Two layers with the same file name are now both compared.

## [0.0.3] - Shapes from the shared geometry crate

- **The shapes come from the shared geometry crate:** `scene` re-exports `Scene`, `Shape`, `Bounds` and the conversions of `eh3d-geometry`, so the public paths do not change and the CAM programs share the same types.

## [0.0.2] - Notices by code and bytes reading
- **The CI builds against the tag of each sibling:** the sibling repositories are read from `depends_on` of the manifest (the ones they need in turn included) and checked out at the tag the repository is built from, so a build does not move when a sibling changes; a separate job, `Siblings at main`, builds against the main branch of every sibling to show a break before the sibling is tagged and does not hold a merge.

- **Each dependency on a sibling repository by path says the version it needs** (`version = ">=0.0.1", path = "../EH3D-..."`), so Cargo stops at once when the sibling next to this one is older than the program expects.
- **Rectangular pens:** a track drawn with a rectangular or obround aperture is drawn as the swept rectangle (a polygon) instead of a round-ended line as wide as the narrow side of the pen.
- **The banner of the README** shows the role and the technologies of this program (it showed the text of the shared library).

## [0.0.1] - Gerber layers and drill files drawn as an SVG picture, with measures and alignment checks

- **The shapes:** pads, tracks, regions and arcs in millimetres whatever the units of the file; the holes of a drill file as discs; what cannot be drawn exactly is listed once.
- **The picture:** one group per layer with its colour and transparency, the board from above; names and colours are escaped and checked.
- **Measures:** the narrowest track, the distance between pads and the smallest gap between round pads and tracks.
- **Checks:** layers whose centre is off and holes that are not inside the copper.
- **The command line** `eh3d-gerberview` with `render`, `info`, `measure` and `check`.
- **14 tests** run on a computer, with damaged input.
