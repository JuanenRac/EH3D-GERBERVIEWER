# Threat model - EH3D-GERBERVIEWER

This note says what the program protects, who or what it does not trust, where an attacker or a mistake could enter, what stops it and what is left open. It is written from the code of the repository. Nothing here has been tried with a collection of real boards: the checks run on the example files, on files made by hand and on bytes in memory.

The program is a viewer and a measurer. It does not move anything, makes no toolpath and writes no Gerber or drill file; it is also a library that EH3D-ISOCAM and EH3D-STENCILCAM build on. What it protects is therefore the **honesty of what it shows and measures**, and the computer of the person who opens a file that somebody else made.

## What is protected

* The person who reads a picture or a measure: a layer that was read only in part, that is in other units than assumed, or that cannot be drawn exactly must not look like a clean and whole layer.
* The files of the person: a picture is never written over a layer it was given.
* The memory and the time of the computer: a hostile layer must not make the program allocate or loop without end.
* The page that shows a picture: a name from a file must not become markup in the SVG.

## What is not trusted

* Every Gerber layer and every Excellon drill file, whoever made it. They are data, size-limited and parsed with errors, never executed.
* The settings file: it is read with a size limit and every key is checked against its range.
* The files given by a path on the command line or in the window: their kind is judged from their content (a drill file is told by its header whatever its extension), not from the name alone.

## Entry points

1. **The layer and drill files.** Read through the readers of EH3D-CORE-LIBS (`read_file_limited`) with a size limit (`--max-bytes`, 268 435 456 bytes by default; a larger file is refused before it is read; `src/main.rs`, `src/window.rs`). Text that is not valid UTF-8 is read lossily. Every diagnostic of the reader is printed with its file, and a doubt about the file as a whole (it may be cut short or in other units) is carried with the scene as a note.
2. **What cannot be drawn exactly.** A macro that cannot be read, a repeat or a composition past its limit, a negative image and an image scale that differs between the axes are listed once each, not hidden. With `--exact`, `render` and `check` refuse to go on when there is any, and `gap --min` does not pass when copper may be missing; `check` ends with 1 when it found nothing but could not look at part of the files (`inconclusive_exit_zero`, read from the file of `--config`, is off by default).
3. **The amount of work a file can ask for.** Step-and-repeat is written out up to `step_repeat_max_commands` (1 000 000 by default), composed layers hold at most `compose_max_items` objects (1 000 000) and `compose_max_cuts` cuts (100 000) and as many edges to cut as ten times that number (never fewer than 100 000), a stack holds at most `max_layers` layers (64) and the gap measure at most `max_gap_pairs` pairs (4 000 000) (`src/settings.rs`, `src/repeat.rs`, `src/compose.rs`). The measure of distances pair by pair refuses more than 3000 pads and tracks (`src/measure.rs`), and a region whose filling asks for more than the work limit is not filled (`DEFAULT_FILL_MAX_WORK` in `src/draw.rs`).
4. **The settings file.** At most 65 536 bytes (`MAX_CFG_BYTES` in `src/settings.rs`); a repeated key and a value out of its range are errors that name the line.
5. **The SVG.** The names of layers are escaped (`&`, `<`, `>` and `"`) before they are written into the picture (`escape` in `src/svg.rs`). The numbers written are finite (the damaged-file test checks that no shape holds a number that is not finite).
6. **The output file.** The command line refuses a picture whose path is one of the layers, whatever way the path is written (`same_file` in `src/main.rs`), and the window refuses the same (`src/window.rs`). The command line writes through a temporary file that is renamed over the target (`write_atomic`); the picture mode of the window writes a PNG to a new file unless `--replace` is given (`create_new`, `src/gui.rs`).
7. **The project (`.eh3d`).** `project render` reads the layers of the job from the project and keeps the picture in its own branch (`gerberviewer/`) through the project kit of EH3D-COMMON (`save_result` in `src/eh3dfile.rs`); it does not change the layers of the job, and `project info` says whether the picture is out of date.
8. **The remembered layer functions.** The window reads and writes `gerberview-functions.txt` in the settings folder of the user (`src/remember.rs`): at most 1 MiB and 2 000 choices, a file that does not read as a whole is not used (and is copied to `.bak` before it is written again), and it is written through a temporary file. It holds the full paths of files whose function was chosen by hand.

## Controls that stand

* Fail loud: what cannot be read whole or drawn exactly is told with a message and an exit code that tells the kind of mistake (`tests/exit_codes.rs`); nothing in the code makes the program write something it would otherwise refuse, except the options of the person (`--exact` only makes it stricter; the `inconclusive_exit_zero` setting is the one that loosens an exit code).
* Damaged files with a fixed seed (every prefix of the example layer and many copies with bytes changed, inserted or cut) are read into a scene without a panic and with no number that is not finite (`tests/fuzz.rs`); that `render` writes the picture whole and never over a layer is tested in `tests/atomic.rs`; the drawing against golden pictures (`tests/golden.rs`); a collection of private sample files can be run against the readers without printing their names or content (`tests/private_corpus.rs`).

## What is left open

* **The temporary file of a picture can be guessed** (the target, the number of the process and `.tmp`) and is written with `fs::write`: a file or a link of that name that someone else placed beside the target would be written through. This matters only where another person can write in the folder of the output.
* **No comparison with real boards.** The measures (narrowest track, smallest gap, centres, holes inside the copper) have not been checked against a collection of real boards or against a board maker. A measure that comes out clean is a measure of the files read, not a verified board.
* **`measure` does not measure gaps between rectangular pads and regions** (`gap` does, between two layers), and a negative image is drawn inside the box of what the file draws.
* **The readers live in another repository** (EH3D-CORE-LIBS); a flaw there is not changed from here. This repository also serves as a library for ISOCAM and STENCILCAM, which rely on its scenes.
* **Time.** The limits bound memory and the number of items, but no clock stops a job that takes long on a large file.
* **Not reviewed independently:** the whole program has had no review by anybody outside the project. Not reviewed at all: the window as drawn on a screen.

## Not a boundary

The program is a tool on the computer of the person who runs it. It does not defend against someone who already has that account, the settings file or the files it opens: those people can do what the person can. The protection is against a wrong or damaged file, a wrong number and a wrong click.
