<p align="center">
  <img src="images/EH3D_BANNER.svg" alt="EH3D-GERBERVIEWER banner" width="100%">
</p>

# <img src="images/brand/icon-64.png" alt="" width="40" height="40" align="absmiddle"> EH3D-GERBERVIEWER
<p align="center"><a href="README.md">🇺🇸 English</a> | <a href="README_spa.md">🇪🇸 Español</a> | 🇫🇷 <b>Français</b> | <a href="README_ita.md">🇮🇹 Italiano</a> | <a href="README_deu.md">🇩🇪 Deutsch</a> | <a href="README_zho.md">🇨🇳 中文</a> | <a href="README_jpn.md">🇯🇵 日本語</a> | <a href="README_por.md">🇵🇹 Português</a></p>

### Un visualiseur léger de couches Gerber et de fichiers de perçage : images, mesures et contrôle d'alignement

<p align="center">
  <img src="https://img.shields.io/badge/License-GPL%203.0--or--later-blue.svg" alt="GPL 3.0 or later">
  <img src="https://img.shields.io/badge/Stack-Rust-DEA584.svg" alt="Rust">
  <img src="https://img.shields.io/badge/Languages-8-00E5FF.svg" alt="Languages">
  <img src="https://img.shields.io/badge/Version-0.1.5-0f6cbd.svg" alt="Version">
  <img src="https://img.shields.io/badge/Maturity-functional-4CAF50.svg" alt="Maturity">
</p>

---

**Vérification d'honnêteté - ce qui fonctionne aujourd'hui :** une bibliothèque Rust et un programme en ligne de commande (`eh3d-gerberview`) avec 284 tests exécutés sur un ordinateur : dessine des couches Gerber et des fichiers de perçage en image SVG, mesure pistes et espaces et vérifie que les couches s'alignent. Il a une fenêtre (compilée avec `--features gui`) qui montre les couches l'une sur l'autre avec zoom et déplacement, mais qui n'a pas encore été vue sur un écran ; il n'a pas été essayé sur une machine et n'a pas été vérifié sur une collection de fichiers réels.

---

> **État de sécurité :** ce programme ne commande aucune machine et n'est pas un système de sécurité. Ce qu'il produit doit être vérifié par une personne avant tout essai sur une machine ; rien ici n'a fonctionné sur du matériel réel.


## 📋 En un coup d'œil

| | |
|---|---|
| Version | `0.1.5` |
| Maturité | Fonctionnel |
| Tests | 284 |
| Pile technique | Rust |
| Sur du matériel réel | Non essayé : rien ici n'a fonctionné sur une machine |

**Aller à  :** [Présentation](#-présentation) · [Architecture](#-architecture) · [Démarrage rapide](#-démarrage-rapide) · [Tests](#-tests) · [Structure](#-structure-du-dépôt) · [Liés](#-projets-liés)

## 🚦 État du projet

Chaque ligne est une partie de ce dépôt et le feu dit où elle en est aujourd'hui. Elle est écrite d'après ce que le dépôt peut montrer (tests, compilations, exécutions), pas d'après ce qui est prévu.

🟢 Fait et vérifié · 🟡 Fonctionne, avec des limites connues · 🟠 À moitié fait ou pas encore vérifié · 🔴 Pas fait ou ne fonctionne pas

| Domaine | État | Ce que cela veut dire ici |
|---|---|---|
| Cœur | 🟡 | dessine des couches Gerber et des fichiers de perçage en image SVG, mesure pistes et espaces et vérifie que les couches s'alignent ; testé sur un ordinateur avec des entrées normales et abîmées, pas avec une collection de fichiers réels. |
| Ligne de commande | 🟡 | `eh3d-gerberview` exécute les mêmes fonctions que la bibliothèque et affiche le résultat ; chaque erreur revient sous forme de message et de code de sortie non nul. |
| Tests | 🟡 | 284 tests passent (`cargo test`), avec des cas normaux, des cas limites et des entrées abîmées. |
| Sécurité | 🟡 | Rust sûr et simple (`forbid(unsafe_code)`) : rien ne panique sur les fichiers reçus et une mauvaise valeur est une erreur avec sa raison ; pas de revue indépendante. |
| Fenêtre | 🟠 | Écrite (egui, `--features gui`) : ajouter ou déposer plusieurs couches et fichiers de perçage, afficher ou masquer chacune, zoom et déplacement, mesurer, vérifier l'alignement, exporter l'image en SVG ; sa logique est testée, mais elle n'a pas encore été compilée ni vue sur un écran. |
| Matériel réel | 🔴 | Non essayé : rien ici n'a été exécuté sur une machine. |
| Documentation | 🟡 | README en huit langues, le journal des modifications et les deux images dessinées depuis `docs/`. |

## 🎯 Présentation

* **Les formes** (`src/scene.rs`, `eh3d-geometry`) : pastilles (rondes, rectangulaires, oblongues), pistes avec leur largeur, régions et arcs, le tout en millimètres quelles que soient les unités du fichier ; les trous d'un fichier de perçage deviennent des disques du diamètre de leur outil. Les blocs de répétition sont dessinés comme leurs copies, jusqu'à `step_repeat_max_commands` commandes. Les copies sont faites d'abord le long de Y puis de X, et chacune commence avec l'ouverture, la polarité et les transformations du début du bloc. La polarité claire retire du cuivre dans l'ordre du fichier, les ouvertures de bloc sont dessinées à chaque flash, et les trous d'ouverture, les ouvertures polygonales et toutes les primitives de macro (y compris celles qui effacent, moiré et thermal) sont réalisés tels quels (`compose_layers`) ; une forme découpée devient une région, chaque trou étant relié à son contour par une fente de largeur nulle. Ce qui ne peut pas être dessiné exactement (une macro illisible, une répétition ou une composition au-delà de sa limite, une image négative) est listé, une fois chacun. Une piste tracée avec une ouverture rectangulaire est le rectangle balayé (le segment et l'ouverture, un polygone), et non une ligne à bouts ronds.
* **L'image** (`src/svg.rs`) : chaque couche est un groupe avec sa couleur (d'après l'extension du fichier) et sa transparence, la carte vue de dessus avec y vers le haut ; une liste vide de couches donne une petite image vide, et les noms et couleurs sont échappés et vérifiés.
* **Mesures et contrôles** (`src/measure.rs`, `src/align.rs`) : la piste la plus étroite, la distance entre deux pastilles, l'espace minimal entre pastilles rondes et pistes (bord à bord, 0 là où elles se touchent), les couches dont le centre est décalé et les trous qui ne tombent pas dans le cuivre. `check` dit quand il n'y a pas de couches à comparer au lieu d'affirmer qu'elles s'alignent, et `measure` prend exactement une couche. Chaque commande accepte aussi `--max-bytes N` (un fichier plus grand est refusé avant d'être lu, avec le message dans la langue du système) et `--arc-tolerance MM` (la précision des arcs). Les trous sont vérifiés contre la couche de cuivre, reconnue à son attribut `.FileFunction` ou à son nom (`copper_layer_by_role`). Une couche est colorée selon son attribut `.FileFunction` (cuivre dessus, dessous ou interne, masque, sérigraphie, pâte, contour) et `render` la nomme avec cette fonction ; sans attribut, ou avec `colour_by_attribute` éteint, l'extension est utilisée.
* **Ce qui peut manquer est dit :** la fenêtre montre les avertissements des lecteurs (dans sa langue) et ce qui d'un fichier n'est pas dessiné exactement, `measure`, `ruler` et `gap` l'écrivent sur la sortie d'erreur, et `--exact` refuse aussi un fichier sans commande de fin ou sans unités, ou dont le format des coordonnées ou les zéros ont dû être supposés. `check` signale les couches qui n'ont rien à dessiner, un fichier de perçage sans aucun trou et une fente hors du cuivre, et `gap --min` n'est pas réussi quand du cuivre peut manquer dans une couche.

## 🧩 Rôle dans EH3D

EH3D-GERBERVIEWER est un programme de l'EH3D Fabrication Suite. Il fonctionne comme bibliothèque et ligne de commande et, compilé avec `--features gui`, comme fenêtre avec l'aspect commun aux autres programmes de la suite. Il lit et écrit des fichiers simples et peut donc s'utiliser seul ou entre les autres programmes.

## 🏛️ Architecture

<p align="center">
  <img src="images/architecture.svg" alt="Architecture de EH3D-GERBERVIEWER : qui l'utilise, ce qu'il contient et de quoi il dépend" width="100%">
</p>


Comment les parties de ce dépôt s'articulent : qui l'utilise, ce qu'il contient et de quoi il dépend. L'image est dessinée depuis `docs/architecture.json` et vérifiée avec le code.

## ✨ Fonctionnalités

* **Une bibliothèque et une ligne de commande :** chaque commande de `eh3d-gerberview` est une fonction de la bibliothèque ; un autre programme de la suite peut l'appeler sans lancer de processus.
* **Tests avec entrées abîmées :** les tests fournissent aussi des fichiers vides, du bruit, des nombres énormes et des fichiers coupés, et aucun ne doit paniquer.
* **Sans deviner :** une valeur absurde est une erreur qui dit laquelle et pourquoi, jamais un résultat qui n'en a que l'air.
* **Pas de code unsafe :** `#![forbid(unsafe_code)]` dans la bibliothèque et le programme.
* **Un fichier de perçage se reconnaît à son en-tête, et les couches sont vérifiées avec des fichiers publics :** un fichier qui commence par `M48` est lu comme un fichier de perçage quelle que soit son extension (`.txt`, `.nc`, aucune), `check` ne compare que les centres des couches (un vernis épargne plus grand que le cuivre s'aligne donc), et un test dessine les fichiers Gerber publics des lecteurs dans la boîte qu'attendent leurs résumés.

## 🔒 Sécurité et protection

| Menace | Défense |
|---|---|
| Un fichier abîmé, coupé ou vide | pas de panique : les tests coupent une entrée valide à chaque position et fournissent du bruit |
| Un nombre absurde (négatif, non fini, démesuré) | refusé avec une erreur qui nomme la valeur ; rien n'est arrondi en quelque chose de plausible |
| Usage non sûr de la mémoire | Rust sûr et simple avec `forbid(unsafe_code)` |

**Ce qui n'est pas défendu :** un résultat produit sans erreur n'est pas un résultat vérifié. Rien ici ne connaît les limites d'une machine et le programme n'a pas eu de revue indépendante. Signalez une vulnérabilité en privé (voir [SECURITY.md](SECURITY.md)).

**Le projet de la suite.** Un fichier `.eh3d` contient une branche par programme. `project info FICHIER.eh3d` montre le travail (les couches de la branche `manufacturing/`, un paquet `.eh3dproj`) et l'image gardée dans le projet, et `project render FICHIER.eh3d` dessine les couches du travail et garde l'image dans la branche `gerberviewer/`, avec une copie des couches utilisées et le contenu de la branche d'où elles viennent. Aucune autre branche ne change. Si le travail change ensuite, `project info` signale que l'image est périmée et se termine avec 2.

Dans la fenêtre, chaque couche a sa propre opacité et sa place dans la pile, une couche cachée ou presque invisible est signalée, la règle prend deux clics sur la couche choisie et mesure depuis la pastille ou le sommet accroché (mm, pouces ou mils), un fichier `.cfg` déposé donne les réglages, et un `.eh3d` déposé ouvre les couches de son travail pour enregistrer l'image dans le projet.

## 🔌 Interfaces

La bibliothèque est `eh3d_gerberviewer` (`use eh3d_gerberviewer::...`) ; la ligne de commande est `eh3d-gerberview`. Les commandes sont celles-ci ; chacune affiche son résultat sur la sortie standard et signale une erreur sur la sortie d'erreur avec un code de sortie non nul. Il n'y a pas d'accès réseau.

Le code de sortie suit la convention de la suite : 0 si l'exécution s'est bien passée, 1 si une vérification n'est pas réussie ou si le travail a échoué (par exemple un fichier illisible) et 2 si la ligne de commande a été mal utilisée (une commande ou une option inconnue, ou quelque chose dont une commande a besoin et qui manque). `gap --min` se termine par 1 quand l'écart est inférieur au minimum : la vérification a été faite et n'a pas été réussie. `check` se termine par 1 quand il n'est pas réussi, et aussi quand il ne trouve rien mais n'a pas pu vérifier une partie des fichiers (une couche non dessinée exactement ou peut-être tronquée, des fichiers de perçage sans couche de cuivre pour les trous, rien à comparer) : ce résultat est non concluant, pas une réussite. `inconclusive_exit_zero = yes` dans le fichier de `--config` termine une exécution non concluante avec 0, et la sortie le dit toujours.

```text
EH3D-GERBERVIEWER/
├── src/
│   ├── align.rs                                 une partie de la logique
│   ├── browse.rs                                la liste des fichiers de la fenêtre d'ouverture d'un fichier
│   ├── cli_args.rs                              les arguments de la ligne de commande, le même fichier dans chaque petit utilitaire
│   ├── draw.rs                                  ce que dessine la fenêtre : les formes et les triangles des régions
│   ├── eh3dfile.rs                              le projet .eh3d : le travail entre, l'image va dans sa branche, le périmé est signalé
│   ├── gap.rs                                   l'écart exact entre deux objets de tout type, et entre deux couches
│   ├── gui.rs                                   la fenêtre (egui, avec la fonctionnalité gui) : dessine l'état et transmet ce que fait la personne
│   ├── lang.rs                                  les mots de la fenêtre dans les huit langues
│   ├── layers.rs                                la pile de couches : opacité, ordre, avertissements et une image logicielle
│   ├── lib.rs                                   la bibliothèque : ce que chaque commande utilise
│   ├── main.rs                                  la ligne de commande
│   ├── measure.rs                               une partie de la logique
│   ├── ruler.rs                                 la règle : accrochage aux sommets et centres de pastille, distance et angle
│   ├── scene.rs                                 une partie de la logique
│   ├── settings.rs                              les réglages du fichier de configuration, chacun avec sa plage
│   ├── shot.rs                                  le mode capture de la fenêtre (--shot) : ses arguments, lus et vérifiés sans écran
│   ├── svg.rs                                   une partie de la logique
│   ├── viewport.rs                              zoom et déplacement de l'image, en simples nombres
│   ├── window.rs                                l'état de la fenêtre sans écran : couches, paramètres, mesures, vérifications, export et état
│   ├── repeat.rs                                les copies d'une répétition, écrites avant de créer les formes
│   └── compose.rs                               une couche composée dans l'ordre : polarité claire, blocs, trous et macros
├── tests/
│   ├── fuzz.rs                                  tests à graine fixe : fichiers abîmés, coupures et nombres étranges
│   ├── golden.rs                                tests de la sortie des commandes sur les fichiers d'exemple, calculée à la main
│   ├── viewer.rs                                tests de la bibliothèque et de la ligne de commande
│   ├── window_cli.rs                            tests qu'une compilation sans la fonctionnalité gui reste une ligne de commande
│   ├── gap.rs                                   tests de l'écart : formules, contact, ordre et la commande
│   ├── layers.rs                                tests de la pile : opacité d'ensemble, ordre, limites et avertissements
│   ├── ruler.rs                                 tests de la règle : accrochage, tolérance, unités, angle et la commande
│   ├── settings.rs                              tests du fichier de configuration : plages, lignes, limites et copies abîmées
│   ├── reqs.rs                                  tests du registre des exigences : chacune nomme un test existant et un état cohérent
│   ├── project.rs                               tests du projet : branches, périmé, ligne de commande et fenêtre
│   ├── step_repeat.rs                           tests de la répétition : copies, limite et notes
│   └── compose.rs                               tests de la composition : découpes, trous, blocs, macros et limites
├── examples/
│   ├── sample.gtl                               un exemple pour essayer le programme
│   ├── sample.ncd                               un exemple pour essayer le programme
│   └── gerberview.cfg                           les réglages avec leurs valeurs par défaut, à copier et modifier
├── docs/
│   ├── architecture.json                        données de l'image d'Architecture
│   ├── NOT_YET.md                               de bonnes idées hors de cette version, avec pourquoi et quand
│   ├── REQUIREMENTS.md                          le registre des exigences : état, preuve et test de chacune
│   ├── SCOPE.md                                 à quoi il sert, ce qu'il ne fera pas et ce qu'il ne décide jamais
│   ├── STATUS.md                                ce qui existe, ce qui manque et ce qui reste ouvert
│   └── structure.json                           données de l'image de Structure
├── tools/                                       contrôle de la CI et du README et outils d'images
├── images/                                      bannière et images d'Architecture et de Structure du dépôt
├── .github/                                     workflows de CI et de publication, modèles d'issues et de pull requests
├── eh3d.project.json                            manifeste : version, rôle, maturité et commande de compilation
├── Cargo.toml Cargo.lock                        le workspace et ses dépendances verrouillées
├── rust-toolchain.toml                          la toolchain Rust épinglée
├── CHANGELOG.md                                 ce qui a changé dans chaque version
├── AGENTS.md                                    les règles pour qui modifie le dépôt
├── SECURITY.md SUPPORT.md                       signaler une vulnérabilité et poser des questions
└── CONTRIBUTING.md CODE_OF_CONDUCT.md LICENSE   contribuer, code de conduite et licence
```

## ⚙️ Configuration

Les valeurs que la personne règle vivent dans un fichier de configuration de lignes `clé = valeur` (`examples/gerberview.cfg` liste chaque clé avec sa valeur par défaut et sa plage) : la tolérance d'accrochage de la règle, l'unité d'une mesure, les opacités des couches et les limites de couches et de paires comparées. Il contient aussi la limite des copies de répétition (`step_repeat_max_commands`) ainsi que la composition d'une couche (`compose_layers`, `compose_max_items`, `compose_max_cuts`). Les commandes `render`, `info`, `measure`, `check`, `ruler` et `gap` le lisent avec `--config FICHIER` ; une valeur hors de sa plage, une clé inconnue ou une clé écrite deux fois est une erreur qui nomme sa ligne. Le reste est donné en arguments de la ligne de commande (voir Interfaces) et chaque valeur par défaut est écrite dans l'aide de la commande (`eh3d-gerberview help`). Les limites fixes sont des constantes nommées dans le code, couvertes par des tests.

## 🚀 Démarrage rapide

Il faut une chaîne d'outils Rust stable (1.89 ou plus récente).

```bash
cargo build --release
cargo test
cargo run --release -- info examples/sample.gtl examples/sample.ncd
cargo run --release --features gui   # the window
cargo run --release --features gui -- --shot screen.png examples/sample.gtl   # a picture of the window
```

Pour prendre une capture de la fenêtre sans l'ouvrir à la main, lancez-la avec `--shot FICHIER.png` (aussi `--size WxH`, `--theme forge|dark|light`, `--wait N`, `--lang CODE`, `--open FILE`, `--replace`) : elle s'ouvre à cette taille, enregistre le PNG, ne garde aucun réglage et se ferme toute seule (code de sortie 0 si le fichier a été écrit, 1 sinon, 2 si les arguments sont erronés).

## 🧪 Tests

La suite compte 284 tests (`cargo test`, exécutés sous Windows et Linux dans le CI). Ils vérifient les cas normaux, les cas limites et les entrées abîmées : fichiers vides, bruit et fichiers coupés ne font jamais paniquer. Le CI exécute aussi `cargo fmt --check`, `cargo clippy` avec les avertissements comme erreurs et `python -I tools/ci_validate.py`.

## 🏗️ Compilation et publication

La version se trouve dans `Cargo.toml` et `eh3d.project.json` ; chaque version a son entrée dans [CHANGELOG.md](CHANGELOG.md). `build.bat` / `build.sh` compilent le programme, `test.bat` / `test.sh` lancent les tests et `run.bat` / `run.sh` l'exécutent avec un exemple. Les versions sont publiées sur GitHub.

### Téléchargements

Chaque version contient le programme avec sa fenêtre pour Windows (64 et 32 bits), Linux (64 bits) et macOS (Apple silicon et Intel), sous la forme `<nom>-<version>-<système>.zip` (Windows) ou `.tar.gz` avec le programme, la licence, le lisez-moi, l'icône et les exemples. Les fichiers sont construits par GitHub Actions, listés dans `SHA256SUMS` et signés avec la clé d'EH3D. Pour vérifier un téléchargement, comparez son empreinte avec le fichier `.sha256` qui l'accompagne (`sha256sum -c`) et vérifiez sa signature avec le fichier `.sig` qui l'accompagne (`ssh-keygen -Y verify`).

## 📂 Structure du dépôt

<p align="center">
  <img src="images/repository-structure.svg" alt="Structure du dépôt EH3D-GERBERVIEWER" width="100%">
</p>

<details>
<summary>Version texte de l'arborescence</summary>

```text
EH3D-GERBERVIEWER/
├── src/
│   ├── align.rs                                 une partie de la logique
│   ├── browse.rs                                la liste des fichiers de la fenêtre d'ouverture d'un fichier
│   ├── cli_args.rs                              les arguments de la ligne de commande, le même fichier dans chaque petit utilitaire
│   ├── draw.rs                                  ce que dessine la fenêtre : les formes et les triangles des régions
│   ├── eh3dfile.rs                              le projet .eh3d : le travail entre, l'image va dans sa branche, le périmé est signalé
│   ├── gap.rs                                   l'écart exact entre deux objets de tout type, et entre deux couches
│   ├── gui.rs                                   la fenêtre (egui, avec la fonctionnalité gui) : dessine l'état et transmet ce que fait la personne
│   ├── lang.rs                                  les mots de la fenêtre dans les huit langues
│   ├── layers.rs                                la pile de couches : opacité, ordre, avertissements et une image logicielle
│   ├── lib.rs                                   la bibliothèque : ce que chaque commande utilise
│   ├── main.rs                                  la ligne de commande
│   ├── measure.rs                               une partie de la logique
│   ├── ruler.rs                                 la règle : accrochage aux sommets et centres de pastille, distance et angle
│   ├── scene.rs                                 une partie de la logique
│   ├── settings.rs                              les réglages du fichier de configuration, chacun avec sa plage
│   ├── shot.rs                                  le mode capture de la fenêtre (--shot) : ses arguments, lus et vérifiés sans écran
│   ├── svg.rs                                   une partie de la logique
│   ├── viewport.rs                              zoom et déplacement de l'image, en simples nombres
│   ├── window.rs                                l'état de la fenêtre sans écran : couches, paramètres, mesures, vérifications, export et état
│   ├── repeat.rs                                les copies d'une répétition, écrites avant de créer les formes
│   └── compose.rs                               une couche composée dans l'ordre : polarité claire, blocs, trous et macros
├── tests/
│   ├── fuzz.rs                                  tests à graine fixe : fichiers abîmés, coupures et nombres étranges
│   ├── golden.rs                                tests de la sortie des commandes sur les fichiers d'exemple, calculée à la main
│   ├── viewer.rs                                tests de la bibliothèque et de la ligne de commande
│   ├── window_cli.rs                            tests qu'une compilation sans la fonctionnalité gui reste une ligne de commande
│   ├── gap.rs                                   tests de l'écart : formules, contact, ordre et la commande
│   ├── layers.rs                                tests de la pile : opacité d'ensemble, ordre, limites et avertissements
│   ├── ruler.rs                                 tests de la règle : accrochage, tolérance, unités, angle et la commande
│   ├── settings.rs                              tests du fichier de configuration : plages, lignes, limites et copies abîmées
│   ├── reqs.rs                                  tests du registre des exigences : chacune nomme un test existant et un état cohérent
│   ├── project.rs                               tests du projet : branches, périmé, ligne de commande et fenêtre
│   ├── step_repeat.rs                           tests de la répétition : copies, limite et notes
│   └── compose.rs                               tests de la composition : découpes, trous, blocs, macros et limites
├── examples/
│   ├── sample.gtl                               un exemple pour essayer le programme
│   ├── sample.ncd                               un exemple pour essayer le programme
│   └── gerberview.cfg                           les réglages avec leurs valeurs par défaut, à copier et modifier
├── docs/
│   ├── architecture.json                        données de l'image d'Architecture
│   ├── NOT_YET.md                               de bonnes idées hors de cette version, avec pourquoi et quand
│   ├── REQUIREMENTS.md                          le registre des exigences : état, preuve et test de chacune
│   ├── SCOPE.md                                 à quoi il sert, ce qu'il ne fera pas et ce qu'il ne décide jamais
│   ├── STATUS.md                                ce qui existe, ce qui manque et ce qui reste ouvert
│   └── structure.json                           données de l'image de Structure
├── tools/                                       contrôle de la CI et du README et outils d'images
├── images/                                      bannière et images d'Architecture et de Structure du dépôt
├── .github/                                     workflows de CI et de publication, modèles d'issues et de pull requests
├── eh3d.project.json                            manifeste : version, rôle, maturité et commande de compilation
├── Cargo.toml Cargo.lock                        le workspace et ses dépendances verrouillées
├── rust-toolchain.toml                          la toolchain Rust épinglée
├── CHANGELOG.md                                 ce qui a changé dans chaque version
├── AGENTS.md                                    les règles pour qui modifie le dépôt
├── SECURITY.md SUPPORT.md                       signaler une vulnérabilité et poser des questions
└── CONTRIBUTING.md CODE_OF_CONDUCT.md LICENSE   contribuer, code de conduite et licence
```

</details>

## 🗺️ Feuille de route et limites connues

**Limites connues aujourd'hui**

* La fenêtre n'a pas encore été vue sur un écran.
* Il n'a été essayé ni sur une machine ni avec une collection de fichiers réels, et n'a pas eu de revue indépendante.
* Le plus petit espace à l'intérieur d'une couche (la commande `measure` et le bouton de la fenêtre qui mesure la couche) ne compare que les pastilles rondes et les pistes ; les pastilles rectangulaires et les régions sont comparées par la commande `gap`, entre deux couches.
* La fenêtre dessine les formes qui se chevauchent d'une couche l'une sur l'autre : l'opacité s'additionne là où elles se rencontrent.

**Ensuite**

* Voir la fenêtre sur un écran et la compléter : vérifier que les pastilles et les pistes qu'elle marque après une mesure sont les bonnes.
* Dessiner chaque couche avec son opacité d'un seul bloc, pour qu'elle ne s'additionne pas là où les formes d'une couche se chevauchent.
* L'essayer avec des fichiers réels et avec les autres programmes de la suite.

## 🌍 Langues

Le README et les textes existent en anglais, espagnol, français, italien, allemand, chinois, japonais et portugais européen.

## 🔗 Projets liés

* [EH3D-CORE-LIBS](https://github.com/JuanenRac/EH3D-CORE-LIBS): les lecteurs de Gerber, Excellon et G-code
* [EH3D-COMMON](https://github.com/JuanenRac/EH3D-COMMON): le conteneur de projet et les types partagés de la suite
* [EH3D-SUITE-LAUNCHER](https://github.com/JuanenRac/EH3D-SUITE-LAUNCHER): le centre qui trouve et lance les programmes de la suite
* [EH3D-ISOCAM](https://github.com/JuanenRac/EH3D-ISOCAM): le fraisage d'isolation du cuivre
* [EH3D-STENCILCAM](https://github.com/JuanenRac/EH3D-STENCILCAM): les pochoirs de pâte à braser

## 📚 Documentation

* [Journal des modifications](CHANGELOG.md)
* [Périmètre](docs/SCOPE.md): à quoi sert le programme, ce qu'il ne fera pas et ce qu'il ne décide jamais.
* [Exigences](docs/REQUIREMENTS.md): le registre des capacités, l'état de chacune et le test qui la montre.
* [État](docs/STATUS.md): ce qui existe, ce qui manque et ce qui reste ouvert.
* [Pas encore](docs/NOT_YET.md): de bonnes idées laissées de côté dans cette version.
* [Règles pour modifier le dépôt](AGENTS.md): les règles pour qui modifie le dépôt.
* [Données d'architecture et de structure](docs/architecture.json) : les données qui servent à dessiner les deux images.

## 🤝 Contribuer et communauté

* Avant une pull request, lancez `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` et `python -I tools/ci_validate.py` : tout doit passer. Voir [CONTRIBUTING.md](CONTRIBUTING.md) et le [code de conduite](CODE_OF_CONDUCT.md).
* Le README existe en huit langues : un changement de texte se fait dans les huit fichiers, et les deux images sont dessinées depuis `docs/architecture.json` et `docs/structure.json` par `tools/make_architecture.py` et `tools/make_structure.py`.
* Signalez une vulnérabilité en privé : [SECURITY.md](SECURITY.md). Questions, idées et rapports : electrohobby3d@gmail.com ([SUPPORT.md](SUPPORT.md)).

## 👤 AUTEUR

**JuanenRac (Electro Hobby 3D)** · electrohobby3d@gmail.com

## 📜 LICENCE

Logiciel : GPL-3.0-or-later. Voir [LICENSE](LICENSE). Les conceptions matérielles de la suite utilisent la CERN OHL-S.
