<!-- =============================================================================
EH3D-GERBERVIEWER
Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
GPL-3.0-or-later - see LICENSE
============================================================================= -->

<p align="center">
  <img src="images/EH3D_BANNER.svg" alt="EH3D-GERBERVIEWER banner" width="100%">
</p>

# <img src="images/brand/icon-64.png" alt="" width="40" height="40" align="absmiddle"> EH3D-GERBERVIEWER
<p align="center"><a href="README.md">🇺🇸 English</a> | <a href="README_spa.md">🇪🇸 Español</a> | <a href="README_fra.md">🇫🇷 Français</a> | 🇮🇹 <b>Italiano</b> | <a href="README_deu.md">🇩🇪 Deutsch</a> | <a href="README_zho.md">🇨🇳 中文</a> | <a href="README_jpn.md">🇯🇵 日本語</a> | <a href="README_por.md">🇵🇹 Português</a></p>

### Un visualizzatore leggero di livelli Gerber e file di foratura: immagini, misure e verifica dell'allineamento

<p align="center">
  <img src="https://img.shields.io/badge/License-GPL%203.0--or--later-blue.svg" alt="GPL 3.0 or later">
  <img src="https://img.shields.io/badge/Stack-Rust-DEA584.svg" alt="Rust">
  <img src="https://img.shields.io/badge/Languages-8-00E5FF.svg" alt="Languages">
  <img src="https://img.shields.io/badge/Version-0.2.0-0f6cbd.svg" alt="Version">
  <img src="https://img.shields.io/badge/Maturity-functional-4CAF50.svg" alt="Maturity">
</p>

---

**Verifica di onestà - cosa funziona oggi:** una libreria Rust e un programma a riga di comando (`eh3d-gerberview`) con 286 test eseguiti su un computer: disegna livelli Gerber e file di foratura come immagine SVG, misura piste e distanze e verifica che i livelli siano allineati. Ha una finestra (compilata con `--features gui`) che mostra i livelli uno sopra l'altro con zoom e spostamento, ma che non è ancora stata vista su uno schermo; non è stato provato su una macchina e non è stato verificato su una raccolta di file reali.

---

> **Stato di sicurezza:** questo programma non controlla alcuna macchina e non è un sistema di sicurezza. Ciò che produce deve essere controllato da una persona prima di eseguire qualsiasi cosa su una macchina; nulla di questo ha girato su hardware reale.


## 📋 In breve

| | |
|---|---|
| Versione | `0.2.0` |
| Maturità | Funzionale |
| Test | 286 |
| Stack tecnologico | Rust |
| Su hardware reale | Non provato: nulla di questo ha girato su una macchina |

**Vai a:** [Panoramica](#-panoramica) · [Architettura](#-architettura) · [Avvio rapido](#-avvio-rapido) · [Test](#-test) · [Struttura](#-struttura-del-repository) · [Correlati](#-progetti-correlati)

## 🚦 Stato del progetto

Ogni riga è una parte di questo repository e il semaforo dice a che punto è oggi. È scritta in base a ciò che il repository può mostrare (test, compilazioni, esecuzioni), non a ciò che è previsto.

🟢 Fatto e verificato · 🟡 Funziona, con limiti noti · 🟠 Fatto a metà o non ancora verificato · 🔴 Non fatto o non funzionante

| Area | Stato | Cosa significa qui |
|---|---|---|
| Nucleo | 🟡 | disegna livelli Gerber e file di foratura come immagine SVG, misura piste e distanze e verifica che i livelli siano allineati; provato su un computer con input normali e danneggiati, non con una raccolta di file reali. |
| Riga di comando | 🟡 | `eh3d-gerberview` esegue le stesse funzioni della libreria e stampa il risultato; ogni errore torna come messaggio e codice di uscita diverso da zero. |
| Test | 🟡 | 286 test passano (`cargo test`), con casi normali, casi limite e input danneggiati. |
| Sicurezza | 🟡 | Rust sicuro e semplice (`forbid(unsafe_code)`): nulla va in panico con i file ricevuti e un valore errato è un errore con il suo motivo; nessuna revisione indipendente. |
| Finestra | 🟠 | Scritta (egui, `--features gui`): aggiungere o trascinare più livelli e file di foratura, mostrare o nascondere ciascuno, zoom e spostamento, misurare, controllare l'allineamento, esportare l'immagine in SVG; la sua logica è testata, ma non è ancora stata vista su uno schermo. |
| Hardware reale | 🔴 | Non provato: nulla di questo è stato eseguito su una macchina. |
| Documentazione | 🟡 | README in otto lingue, il changelog e le due immagini disegnate da `docs/`. |

## 🎯 Panoramica

* **Le forme** (`src/scene.rs`, `eh3d-geometry`): pad (tondi, rettangolari, ovali), piste con la loro larghezza, regioni e archi, tutto in millimetri qualunque siano le unità del file; i fori di un file di foratura diventano dischi del diametro del loro utensile. I blocchi di ripetizione sono disegnati come le loro copie, fino a `step_repeat_max_commands` comandi. Le copie sono fatte prima lungo Y e poi lungo X, e ognuna inizia con l'apertura, la polarità e le trasformazioni con cui è iniziato il blocco. La polarità chiara toglie rame nell'ordine del file, le aperture a blocco sono disegnate a ogni flash, e i fori delle aperture, le aperture poligonali e tutte le primitive delle macro (anche quelle che cancellano, moiré e thermal) sono realizzati come sono (`compose_layers`); una forma tagliata diventa una regione, e ogni foro è unito al suo contorno da una fessura di larghezza nulla. Ciò che non si può disegnare esattamente (una macro illeggibile, una ripetizione o una composizione oltre il suo limite, un'immagine negativa che non si può invertire) è elencato, una volta ciascuno. Una pista tracciata con un'apertura rettangolare è il rettangolo spazzato (il segmento e l'apertura, un poligono), non una linea con estremità tonde.
* **L'immagine** (`src/svg.rs`): ogni livello è un gruppo con il suo colore (dall'estensione del file) e la sua trasparenza, la scheda vista dall'alto con y verso l'alto; un elenco vuoto di livelli dà una piccola immagine vuota, e nomi e colori sono protetti e verificati.
* **Misure e controlli** (`src/measure.rs`, `src/align.rs`): la pista più stretta, la distanza tra due pad, lo spazio minimo tra pad tondi e piste (da bordo a bordo, 0 dove si toccano), i livelli con il centro spostato e i fori che non cadono dentro il rame. `check` segnala quando non ci sono livelli da confrontare invece di affermare che coincidono, e `measure` accetta esattamente un livello. Ogni comando accetta anche `--max-bytes N` (un file più grande viene rifiutato prima di essere letto, con il messaggio nella lingua del sistema) e `--arc-tolerance MM` (la precisione degli archi). I fori sono confrontati con il livello di rame, riconosciuto dall'attributo `.FileFunction` o dal nome (`copper_layer_by_role`). Un livello è colorato secondo il suo attributo `.FileFunction` (rame sopra, sotto o interno, maschera, serigrafia, pasta, contorno) e `render` lo nomina con quella funzione; senza attributo, o con `colour_by_attribute` spento, si usa l'estensione.
* **Quello che può mancare viene detto:** la finestra mostra gli avvisi dei lettori (nella sua lingua) e ciò che di un file non è disegnato esattamente, `measure`, `ruler` e `gap` lo scrivono sull'uscita degli errori, e `--exact` rifiuta anche un file senza comando di fine o senza unità, o il cui formato delle coordinate o gli zeri sono stati presunti. `check` segnala i livelli senza nulla da disegnare, un file di foratura senza fori e un'asola fuori dal rame, e `gap --min` non risulta superato quando in un livello può mancare del rame.

## 🧩 Ruolo in EH3D

EH3D-GERBERVIEWER è un programma della EH3D Fabrication Suite. Funziona come libreria e riga di comando e, compilato con `--features gui`, come finestra con l'aspetto comune agli altri programmi della suite. Legge e scrive file semplici, quindi può essere usato da solo o tra gli altri programmi.

## 🏛️ Architettura

<p align="center">
  <img src="images/architecture.svg" alt="Architettura di EH3D-GERBERVIEWER: chi lo usa, che cosa contiene e da che cosa dipende" width="100%">
</p>


Come si incastrano le parti di questo repository: chi lo usa, cosa contiene e da cosa dipende. L'immagine è disegnata da `docs/architecture.json` e verificata con il codice.

## 🖼️ Schermate

<p align="center">
  <img src="images/screens/gerberview-01-window.png" alt="la finestra con il layer e il file di foratura di esempio" width="100%">
</p>

<p align="center"><em>La finestra con il layer di rame e il file di foratura di esempio di `examples/`, a sinistra i layer e i parametri. L'immagine è stata scritta dalla modalità immagine (`--shot`) del programma pubblicato.</em></p>

## ✨ Funzionalità

* **Libreria e riga di comando:** ogni comando di `eh3d-gerberview` è una funzione della libreria, così un altro programma della suite può chiamarla senza avviare un processo.
* **Test con input danneggiati:** i test forniscono anche file vuoti, spazzatura, numeri enormi e file tagliati, e nessuno può andare in panico.
* **Nessuna ipotesi:** un valore privo di senso è un errore che dice quale e perché, mai un risultato che sembra solo giusto.
* **Nessun codice unsafe:** `#![forbid(unsafe_code)]` nella libreria e nel programma.
* **Un file di foratura si riconosce dall'intestazione, e i livelli si verificano con file pubblici:** un file che inizia con `M48` viene letto come file di foratura qualunque sia l'estensione (`.txt`, `.nc`, nessuna), `check` confronta solo i centri dei livelli (così una maschera più grande del rame si allinea) e un test disegna i file Gerber pubblici dei lettori entro il riquadro atteso dai loro riepiloghi.

## 🔒 Sicurezza e protezione

| Minaccia | Difesa |
|---|---|
| Un file danneggiato, tagliato o vuoto | nessun panico: i test tagliano un input valido in ogni posizione e forniscono spazzatura |
| Un numero privo di senso (negativo, non finito, assurdamente grande) | rifiutato con un errore che nomina il valore; nulla viene arrotondato in qualcosa di plausibile |
| Uso non sicuro della memoria | Rust sicuro e semplice con `forbid(unsafe_code)` |

**Cosa non è difeso:** un risultato prodotto senza errori non è un risultato verificato. Nulla qui conosce i limiti di una macchina e il programma non ha avuto revisione indipendente. Segnalate una vulnerabilità in privato (vedi [SECURITY.md](SECURITY.md)).

**Il progetto della suite.** Un file `.eh3d` ha un ramo per ogni programma. `project info FILE.eh3d` mostra il lavoro (i livelli del ramo `manufacturing/`, un pacchetto `.eh3dproj`) e l'immagine tenuta nel progetto, e `project render FILE.eh3d` disegna i livelli del lavoro e tiene l'immagine nel ramo `gerberviewer/`, con una copia dei livelli usati e il contenuto del ramo da cui vengono. Nessun altro ramo cambia. Se poi il lavoro cambia, `project info` avvisa che l'immagine è superata e termina con 1.

Nella finestra ogni livello ha la sua opacità e il suo posto nella pila, un livello coperto o quasi invisibile è segnalato, il righello prende due clic sul livello scelto e misura dal pad o vertice agganciato (mm, pollici o mil), un file `.cfg` trascinato dà le impostazioni e un `.eh3d` trascinato apre i livelli del suo lavoro per salvare l'immagine nel progetto. La finestra riempie tutte le regioni, compreso un piano di rame tagliato con migliaia di vertici, fino al lavoro di `window_fill_max_work`; oltre, una regione è disegnata come contorno e il livello lo dice. Con il righello attivo, il punto che un clic aggancerebbe è cerchiato, la misura segue il puntatore fino al secondo clic e mostra la sua lunghezza, i pad e le piste agganciati sono dipinti nel colore di accento, ed Esc o un clic destro la cancella. La finestra confronta il livello scelto con un file più nuovo (`Confronta con...`): ciò che resta è grigio, ciò che è stato tolto rosso e ciò che è stato aggiunto verde, con le due aree; permette anche di dire che cos'è un livello (rame superiore, inferiore o interno, solder mask, serigrafia, pasta, contorno) quando il file non lo dice o lo dice male. La finestra ricorda la funzione scelta a mano per ogni file e la ripristina alla riapertura; `Come dice il file` la dimentica, un file che ora dice altro viene letto come dice, e un file delle scelte danneggiato non viene usato (`gerberview-functions.txt` nella cartella delle impostazioni dell'utente). I comandi `diff` e `--function` fanno come la finestra, ma non memorizzano nulla; le aree sono esatte quanto il pixel usato, e nessuno ha guardato questo disegno su uno schermo.

## 🔌 Interfacce

La libreria è `eh3d_gerberviewer` (`use eh3d_gerberviewer::...`); la riga di comando è `eh3d-gerberview`. I comandi sono questi; ciascuno stampa il risultato sull'output standard e segnala un errore sull'output di errore con un codice di uscita diverso da zero. Non c'è accesso alla rete.

Il codice di uscita segue la convenzione della suite: 0 se l'esecuzione è andata bene, 1 se un controllo non è superato o il lavoro è fallito (per esempio un file che non si può leggere) e 2 se la riga di comando è stata usata male (un comando o un'opzione sconosciuti, o qualcosa che un comando richiede e manca). `gap --min` termina con 1 quando la distanza è inferiore al minimo: il controllo è stato eseguito e non è stato superato. `check` termina con 1 quando non è superato, e anche quando non trova nulla ma non ha potuto controllare una parte dei file (un livello non disegnato esattamente o forse troncato, file di foratura senza un livello di rame per i fori, nulla da confrontare): il risultato è non conclusivo, non superato. `inconclusive_exit_zero = yes` nel file di `--config` chiude con 0 un'esecuzione non conclusiva, e l'output lo dice ancora.

```text
eh3d-gerberview render OUT.svg LAYER... [--opacity 0.8] [--margin 2] [--exact]
eh3d-gerberview info LAYER...
eh3d-gerberview measure LAYER
eh3d-gerberview check LAYER... [--tolerance 0.5] [--exact]
eh3d-gerberview ruler LAYER X0 Y0 X1 Y1 [--unit mm|in|mil] [--snap-tolerance 0.15] [--config FILE]
eh3d-gerberview gap LAYER_A LAYER_B [--min MM] [--config FILE]
eh3d-gerberview diff OLD NEW [--resolution 0.05] [--out PICTURE.svg] [--config FILE]
eh3d-gerberview project info FILE.eh3d
eh3d-gerberview project render FILE.eh3d [--opacity 0.85] [--margin 2]
eh3d-gerberview [gui] [LAYER...]
eh3d-gerberview gui [FILE...] --shot OUT.png [--size WxH] [--theme forge|dark|light] [--wait N] [--lang CODE] [--replace]
every command also takes [--max-bytes N] [--arc-tolerance MM]
```

## ⚙️ Configurazione

I valori che la persona regola stanno in un file di configurazione di righe `chiave = valore` (`examples/gerberview.cfg` elenca ogni chiave con il suo valore predefinito e il suo intervallo): la tolleranza di aggancio del righello, l'unità di una misura, le opacità dei livelli e i limiti di livelli e di coppie confrontate. Contiene anche il limite delle copie di ripetizione (`step_repeat_max_commands`) e la composizione di un livello (`compose_layers`, `compose_max_items`, `compose_max_cuts`, `window_fill_max_work`). I comandi `render`, `info`, `measure`, `check`, `ruler` e `gap` lo leggono con `--config FILE`; un valore fuori dal suo intervallo, una chiave sconosciuta o una chiave scritta due volte è un errore che indica la sua riga. Il resto si passa come argomenti della riga di comando (vedi Interfacce) e ogni valore predefinito è scritto nella guida del comando (`eh3d-gerberview help`). I limiti fissi sono costanti con nome nel codice, coperte da test.

## 🚀 Avvio rapido

Serve una toolchain Rust stabile (1.89 o più recente).

```bash
cargo build --release
cargo test
cargo run --release -- info examples/sample.gtl examples/sample.ncd
cargo run --release --features gui   # the window
cargo run --release --features gui -- --shot screen.png examples/sample.gtl   # a picture of the window
```

Per fare un'immagine della finestra senza aprirla a mano, eseguila con `--shot FILE.png` (anche `--size WxH`, `--theme forge|dark|light`, `--wait N`, `--lang CODE`, `--open FILE`, `--replace`): si apre con quella dimensione, salva il PNG, non conserva impostazioni e si chiude da sola (codice di uscita 0 se il file è stato scritto, 1 se no, 2 per argomenti errati).

## 🧪 Test

La suite ha 286 test (`cargo test`, eseguiti su Windows e Linux nella CI). Verificano i casi normali, i casi limite e gli input danneggiati: file vuoti, spazzatura e file tagliati non causano mai un panico. La CI esegue anche `cargo fmt --check`, `cargo clippy` con gli avvisi come errori e `python -I tools/ci_validate.py`.

## 🏗️ Compilazione e rilascio

La versione sta in `Cargo.toml` e in `eh3d.project.json`; ogni versione ha la sua voce in [CHANGELOG.md](CHANGELOG.md). `build.bat` / `build.sh` compilano il programma, `test.bat` / `test.sh` eseguono i test e `run.bat` / `run.sh` lo eseguono con un esempio. Le versioni sono pubblicate su GitHub.

### Download

Ogni versione contiene il programma con la sua finestra per Windows (64 e 32 bit), Linux (64 bit) e macOS (Apple silicon e Intel), come `<nome>-<versione>-<sistema>.zip` (Windows) o `.tar.gz` con il programma, la licenza, il leggimi, l'icona e gli esempi. I file sono costruiti da GitHub Actions, elencati con il loro SHA-256 in `eh3d-release.json` e firmati con la chiave di EH3D. Per controllare un download, confronta il suo hash con il file `.sha256` accanto ad esso (`sha256sum -c`) e verifica la firma con il file `.sig` accanto ad esso (`ssh-keygen -Y verify`). Ogni versione ha anche un file `SHA256SUMS` con lo SHA-256 di tutti i suoi file (`sha256sum -c --ignore-missing SHA256SUMS`); le versioni pubblicate prima dell'aggiunta di questo file non lo hanno.

## 📂 Struttura del repository

<p align="center">
  <img src="images/repository-structure.svg" alt="Struttura del repository EH3D-GERBERVIEWER" width="100%">
</p>

<details>
<summary>Versione testuale dell'albero</summary>

```text
EH3D-GERBERVIEWER/
├── src/
│   ├── align.rs                                 una parte della logica
│   ├── cli_args.rs                              gli argomenti della riga di comando, lo stesso file in ogni piccola utilità
│   ├── diff.rs                                  ciò che due revisioni di un livello aggiungono e tolgono
│   ├── draw.rs                                  ciò che disegna la finestra: le forme e i triangoli delle regioni
│   ├── eh3dfile.rs                              il progetto .eh3d: entra il lavoro, l'immagine nel suo ramo, il superato è segnalato
│   ├── function.rs                              la funzione di un livello scelta a mano
│   ├── gap.rs                                   la distanza esatta tra due oggetti di qualsiasi tipo e tra due livelli
│   ├── gui.rs                                   la finestra (egui, con la funzione gui): disegna lo stato e inoltra ciò che fa la persona
│   ├── lang.rs                                  le parole della finestra nelle otto lingue
│   ├── layers.rs                                la pila dei livelli: opacità, ordine, avvisi e un'immagine software
│   ├── lib.rs                                   la libreria: ciò che usa ogni comando
│   ├── main.rs                                  la riga di comando
│   ├── measure.rs                               una parte della logica
│   ├── remember.rs                              le funzioni scelte a mano, memorizzate per file
│   ├── ruler.rs                                 il righello: aggancio a vertici e centri di pad, distanza e angolo
│   ├── scene.rs                                 una parte della logica
│   ├── settings.rs                              le impostazioni del file di configurazione, ciascuna con il suo intervallo
│   ├── svg.rs                                   una parte della logica
│   ├── window.rs                                lo stato della finestra senza schermo: livelli, parametri, misure, controlli, esportazione e stato
│   ├── repeat.rs                                le copie di una ripetizione, scritte prima di creare le forme
│   └── compose.rs                               un livello composto in ordine: polarità chiara, blocchi, fori e macro
├── tests/
│   ├── fuzz.rs                                  test con seme fisso: file danneggiati, tagli e numeri strani
│   ├── golden.rs                                test dell'output dei comandi sui file di esempio, calcolato a mano
│   ├── revisions.rs                             test del confronto tra revisioni e della funzione scelta
│   ├── remember.rs                              test delle funzioni di strato memorizzate
│   ├── viewer.rs                                test della libreria e della riga di comando
│   ├── window_cli.rs                            test che una compilazione senza la funzione gui resti una riga di comando
│   ├── gap.rs                                   test della distanza: formule, contatto, ordine e il comando
│   ├── layers.rs                                test della pila: opacità complessiva, ordine, limiti e avvisi
│   ├── ruler.rs                                 test del righello: aggancio, tolleranza, unità, angolo e il comando
│   ├── settings.rs                              test del file di configurazione: intervalli, righe, limiti e copie danneggiate
│   ├── reqs.rs                                  test del registro dei requisiti
│   ├── project.rs                               test del progetto: rami, superato, riga di comando e finestra
│   ├── step_repeat.rs                           test della ripetizione: copie, limite e note
│   ├── compose.rs                               test della composizione: tagli, fori, blocchi, macro e limiti
│   ├── atomic.rs                                test che `render` scriva l'immagine intera e mai sopra un livello
│   ├── attribute_colour.rs                      test del colore e del nome di un livello dal suo `.FileFunction`
│   ├── behaviour.rs                             test al limite esatto di ogni regola: zoom e spostamento, l'elenco dei file, le impostazioni
│   ├── doubts.rs                                test di ciò che non deve passare in silenzio: un file forse troncato, senza unità
│   ├── exact.rs                                 test che `render` e `check` dicano ciò che non è disegnato esattamente e che `--exact` rifiuti
│   ├── exit_codes.rs                            test dei codici di uscita della suite: 0, 1 e 2
│   ├── more.rs                                  altri test: i limiti delle misure e i fori fuori dal rame
│   ├── private_corpus.rs                        test dei lettori su una raccolta privata di file di esempio
│   └── readme.rs                                test che eseguono ciò che promette il README, riga per riga, sui file di examples/
├── examples/
│   ├── sample.gtl                               un esempio per provare il programma
│   ├── sample.ncd                               un esempio per provare il programma
│   └── gerberview.cfg                           le impostazioni con i valori predefiniti, da copiare e modificare
├── docs/
│   ├── architecture.json                        dati dell'immagine di Architettura
│   ├── NOT_YET.md                               buone idee fuori da questa versione, con il perché e il quando
│   ├── REQUIREMENTS.md                          il registro dei requisiti: stato, evidenza e test di ciascuno
│   ├── SCOPE.md                                 a cosa serve, cosa non farà e cosa non decide mai
│   ├── STATUS.md                                cosa esiste, cosa manca e cosa è ancora aperto
│   ├── THREAT_MODEL.md                          il modello delle minacce: cosa si protegge, di cosa non ci si fida
│   ├── structure.json                           dati dell'immagine di Struttura
│   └── THIRD_PARTY_NOTICES                      gli avvisi di terze parti: i crate con cui è costruito il programma e le loro licenze
├── tools/                                       controllo della CI e del README e strumenti per le immagini
├── images/                                      banner e le immagini di Architettura e Struttura del repository
├── .github/                                     workflow di CI e di rilascio, modelli di issue e pull request
├── eh3d.project.json                            manifesto: versione, ruolo, maturità e comando di compilazione
├── Cargo.toml Cargo.lock                        il workspace e le sue dipendenze bloccate
├── rust-toolchain.toml                          la toolchain Rust fissata
├── CHANGELOG.md                                 cosa è cambiato in ogni versione
├── AGENTS.md                                    le regole per chi modifica il repository
├── SECURITY.md SUPPORT.md                       come segnalare una vulnerabilità e dove chiedere
└── CONTRIBUTING.md CODE_OF_CONDUCT.md LICENSE   come contribuire, codice di condotta e licenza
```

</details>

## 🗺️ Roadmap e limiti noti

**Limiti noti oggi**

* La finestra non è ancora stata vista su uno schermo.
* Non è stato provato su una macchina né con una raccolta di file reali e non ha avuto revisione indipendente.
* Lo spazio minimo all'interno di un livello (il comando `measure` e il pulsante della finestra che misura il livello) confronta solo pad rotondi e piste; i pad rettangolari e le regioni li confronta il comando `gap`, tra due livelli.
* La finestra disegna le forme sovrapposte di un livello una sopra l'altra, quindi l'opacità si somma dove si incontrano.

**Prossimi passi**

* Vedere la finestra su uno schermo e completarla: verificare che i pad e le piste che segna dopo una misura siano quelli giusti.
* Disegnare ogni livello con la sua opacità come un tutto, così che non si sommi dove le forme di un livello si sovrappongono.
* Provarlo con file reali e con gli altri programmi della suite.

## 🌍 Lingue

Il README e i testi esistono in inglese, spagnolo, francese, italiano, tedesco, cinese, giapponese e portoghese europeo.

## 🔗 Progetti correlati

* [EH3D-CORE-LIBS](https://github.com/JuanenRac/EH3D-CORE-LIBS): i lettori di Gerber, Excellon e G-code
* [EH3D-COMMON](https://github.com/JuanenRac/EH3D-COMMON): il contenitore di progetto e i tipi condivisi della suite
* [EH3D-SUITE-LAUNCHER](https://github.com/JuanenRac/EH3D-SUITE-LAUNCHER): il centro che trova e avvia i programmi della suite
* [EH3D-ISOCAM](https://github.com/JuanenRac/EH3D-ISOCAM): la fresatura di isolamento del rame
* [EH3D-STENCILCAM](https://github.com/JuanenRac/EH3D-STENCILCAM): gli stencil per pasta saldante

## 📚 Documentazione

* [Changelog](CHANGELOG.md)
* [Ambito](docs/SCOPE.md): a cosa serve il programma, cosa non farà e cosa non decide mai.
* [Requisiti](docs/REQUIREMENTS.md): il registro delle capacità, lo stato di ciascuna e il test che la mostra.
* [Stato](docs/STATUS.md): cosa esiste, cosa manca e cosa è ancora aperto.
* [Modello delle minacce](docs/THREAT_MODEL.md): cosa protegge il programma, di cosa non si fida e cosa resta aperto.
* [Non ancora](docs/NOT_YET.md): buone idee lasciate fuori da questa versione.
* [Regole per modificare il repository](AGENTS.md): le regole per chi modifica il repository.
* [Dati di architettura e struttura](docs/architecture.json): i dati da cui si disegnano le due immagini.
* [Avvisi di terze parti](docs/THIRD_PARTY_NOTICES): i crate con cui è costruito il programma, le loro licenze e le note di copyright.

## 🤝 Contribuire e comunità

* Prima di una pull request eseguite `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` e `python -I tools/ci_validate.py`: tutto deve passare. Vedi [CONTRIBUTING.md](CONTRIBUTING.md) e il [codice di condotta](CODE_OF_CONDUCT.md).
* Il README esiste in otto lingue: una modifica al testo si fa in tutti e otto i file, e le due immagini sono disegnate da `docs/architecture.json` e `docs/structure.json` con `tools/make_architecture.py` e `tools/make_structure.py`.
* Segnalate una vulnerabilità in privato: [SECURITY.md](SECURITY.md). Domande, idee e segnalazioni: electrohobby3d@gmail.com ([SUPPORT.md](SUPPORT.md)).

## 👤 AUTORE

**JuanenRac (Electro Hobby 3D)** · electrohobby3d@gmail.com

## 📜 LICENZA

Software: GPL-3.0-or-later. Vedi [LICENSE](LICENSE). I progetti hardware della suite usano la CERN OHL-S.
