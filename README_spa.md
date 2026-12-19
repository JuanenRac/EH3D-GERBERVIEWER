<p align="center">
  <img src="images/EH3D_BANNER.svg" alt="EH3D-GERBERVIEWER banner" width="100%">
</p>

# <img src="images/brand/icon-64.png" alt="" width="40" height="40" align="absmiddle"> EH3D-GERBERVIEWER
<p align="center"><a href="README.md">🇺🇸 English</a> | 🇪🇸 <b>Español</b> | <a href="README_fra.md">🇫🇷 Français</a> | <a href="README_ita.md">🇮🇹 Italiano</a> | <a href="README_deu.md">🇩🇪 Deutsch</a> | <a href="README_zho.md">🇨🇳 中文</a> | <a href="README_jpn.md">🇯🇵 日本語</a> | <a href="README_por.md">🇵🇹 Português</a></p>

### Un visor ligero de capas Gerber y ficheros de taladrado: imágenes, medidas y comprobación de alineación

<p align="center">
  <img src="https://img.shields.io/badge/License-GPL%203.0--or--later-blue.svg" alt="GPL 3.0 or later">
  <img src="https://img.shields.io/badge/Stack-Rust-DEA584.svg" alt="Rust">
  <img src="https://img.shields.io/badge/Languages-8-00E5FF.svg" alt="Languages">
  <img src="https://img.shields.io/badge/Version-0.1.5-0f6cbd.svg" alt="Version">
  <img src="https://img.shields.io/badge/Maturity-functional-4CAF50.svg" alt="Maturity">
</p>

---

**Comprobación de honestidad - lo que funciona hoy:** una biblioteca Rust y un programa de línea de comandos (`eh3d-gerberview`) con 284 pruebas que se ejecutan en un ordenador: dibuja capas Gerber y ficheros de taladrado como una imagen SVG, mide pistas y huecos y comprueba que las capas encajan. Tiene una ventana (se compila con `--features gui`) que muestra las capas una sobre otra con zoom y desplazamiento, pero esa ventana todavía no se ha visto en una pantalla; no se ha probado en una máquina y no se ha comprobado con una colección de ficheros reales.

---

> **Estado de seguridad:** este programa no controla ninguna máquina y no es un sistema de seguridad. Lo que produce debe revisarlo una persona antes de ejecutar nada en una máquina; nada de esto se ha ejecutado en hardware real.


## 📋 De un vistazo

| | |
|---|---|
| Versión | `0.1.5` |
| Madurez | Funcional |
| Pruebas | 284 |
| Pila tecnológica | Rust |
| En hardware real | No probado: nada de esto se ha ejecutado en una máquina |

**Ir a:** [Resumen](#-resumen) · [Arquitectura](#-arquitectura) · [Inicio rápido](#-inicio-rápido) · [Pruebas](#-pruebas) · [Estructura](#-estructura-del-repositorio) · [Relacionados](#-proyectos-relacionados)

## 🚦 Estado del proyecto

Cada línea es una parte de este repositorio y la luz dice hasta dónde llega hoy. Se escribe con lo que el repositorio puede demostrar (pruebas, compilaciones, ejecuciones), no con lo previsto.

🟢 Hecho y verificado · 🟡 Funciona, con límites conocidos · 🟠 Hecho a medias o sin verificar · 🔴 Sin hacer o sin funcionar

| Área | Estado | Qué significa aquí |
|---|---|---|
| Núcleo | 🟡 | dibuja capas Gerber y ficheros de taladrado como una imagen SVG, mide pistas y huecos y comprueba que las capas encajan; probado en un ordenador con entradas normales y dañadas, no con una colección de ficheros reales. |
| Línea de comandos | 🟡 | `eh3d-gerberview` ejecuta las mismas funciones que la biblioteca e imprime el resultado; cada error vuelve como mensaje y un código de salida distinto de cero. |
| Pruebas | 🟡 | 284 pruebas pasan (`cargo test`), con casos normales, casos límite y entradas dañadas. |
| Seguridad | 🟡 | Rust seguro y simple (`forbid(unsafe_code)`): nada entra en pánico con los ficheros recibidos y un valor malo es un error con su motivo; sin revisión independiente. |
| Ventana | 🟠 | Escrita (egui, `--features gui`): añadir o soltar varias capas y ficheros de taladros, mostrar u ocultar cada una, zoom y desplazamiento, medir, comprobar la alineación, exportar la imagen en SVG; su lógica está probada, pero todavía no se ha compilado ni visto en una pantalla. |
| Hardware real | 🔴 | No probado: nada de esto se ha ejecutado en una máquina. |
| Documentación | 🟡 | README en ocho idiomas, el registro de cambios y las dos imágenes dibujadas desde `docs/`. |

## 🎯 Resumen

* **Las formas** (`src/scene.rs`, `eh3d-geometry`): pads (redondos, rectangulares, ovalados), pistas con su ancho, regiones y arcos, todo en milímetros sean cuales sean las unidades del fichero; los agujeros de un fichero de taladrado son discos del diámetro de su herramienta. Los bloques de repetición se dibujan como sus copias, hasta `step_repeat_max_commands` órdenes. Las copias se hacen primero a lo largo de Y y después de X, y cada una empieza con la apertura, la polaridad y las transformaciones con las que empezó el bloque. La polaridad clara quita cobre en el orden del fichero, las aperturas de bloque se dibujan en cada estampado, y los agujeros de apertura, las aperturas poligonales y todas las primitivas de macro (también las que borran, moiré y thermal) se hacen como son (`compose_layers`); una forma recortada pasa a ser una región, y cada hueco se une a su contorno con una ranura de ancho cero. Lo que no se puede dibujar con exactitud (una macro ilegible, una repetición o una composición por encima de su límite, una imagen negativa) se lista, una vez cada cosa. Una pista trazada con una apertura rectangular es el rectángulo barrido (el segmento y la apertura, un polígono), no una línea de extremos redondos.
* **La imagen** (`src/svg.rs`): cada capa es un grupo con su color (por la extensión del fichero) y su transparencia, la placa vista desde arriba con y hacia arriba; una lista vacía de capas da una imagen pequeña vacía, y los nombres y colores se escapan y comprueban.
* **Medidas y comprobaciones** (`src/measure.rs`, `src/align.rs`): la pista más estrecha, la distancia entre dos pads, el hueco mínimo entre pads redondos y pistas (de borde a borde, 0 donde se tocan), las capas con el centro desplazado y los agujeros que no caen dentro del cobre. `check` avisa cuando no hay capas que comparar en vez de afirmar que coinciden, y `measure` toma exactamente una capa. Todos los comandos aceptan además `--max-bytes N` (un fichero mayor se rechaza antes de leerlo, con el mensaje en el idioma del sistema) y `--arc-tolerance MM` (la precisión de los arcos). Los agujeros se comprueban contra la capa de cobre, reconocida por su atributo `.FileFunction` o por su nombre (`copper_layer_by_role`). Una capa se colorea según lo que dice su atributo `.FileFunction` (cobre de arriba, de abajo o interior, máscara, serigrafía, pasta, contorno) y `render` la nombra con esa función; si no lo hay, o `colour_by_attribute` está apagado, se usa la extensión.
* **Se dice lo que puede faltar:** la ventana muestra los avisos de los lectores (en su idioma) y lo que de un fichero no se dibuja exactamente, `measure`, `ruler` y `gap` lo escriben en la salida de errores, y `--exact` rechaza además un fichero sin orden de fin o sin unidades, o cuyo formato de coordenadas o ceros hubo que suponer. `check` informa de las capas sin nada que dibujar, de un fichero de taladros sin ningún taladro y de una ranura fuera del cobre, y `gap --min` no da por buena la comprobación cuando puede faltar cobre en una capa.

## 🧩 Papel en EH3D

EH3D-GERBERVIEWER es un programa de la EH3D Fabrication Suite. Funciona como biblioteca y línea de comandos y, compilado con `--features gui`, como ventana con el aspecto que comparten los demás programas de la suite. Lee y escribe ficheros simples, así que puede usarse solo o entre los demás programas.

## 🏛️ Arquitectura

<p align="center">
  <img src="images/architecture.svg" alt="Arquitectura de EH3D-GERBERVIEWER: quién lo usa, qué contiene y de qué depende" width="100%">
</p>


Cómo encajan las partes de este repositorio: quién lo usa, qué contiene y de qué depende. La imagen se dibuja desde `docs/architecture.json` y se comprueba con el código.

## ✨ Funciones

* **Biblioteca y línea de comandos:** cada orden de `eh3d-gerberview` es una función de la biblioteca, así que otro programa de la suite puede llamarla sin lanzar un proceso.
* **Pruebas con entradas dañadas:** las pruebas también dan ficheros vacíos, basura, números enormes y ficheros cortados, y ninguna puede provocar un pánico.
* **Sin adivinar:** un valor que no tiene sentido es un error que dice cuál y por qué, nunca un resultado que solo lo parece.
* **Sin código unsafe:** `#![forbid(unsafe_code)]` en la biblioteca y el programa.
* **Un fichero de taladros se reconoce por su cabecera, y las capas se comprueban con ficheros públicos:** un fichero que empieza por `M48` se lee como de taladros sea cual sea su extensión (`.txt`, `.nc`, ninguna), `check` compara solo los centros de las capas (así una máscara de soldadura mayor que el cobre encaja) y una prueba dibuja los ficheros Gerber públicos de los lectores dentro de la caja que esperan sus resúmenes.

## 🔒 Seguridad y protección

| Amenaza | Defensa |
|---|---|
| Un fichero dañado, cortado o vacío | sin pánico: las pruebas cortan una entrada válida en cada posición y dan basura |
| Un número sin sentido (negativo, no finito, absurdamente grande) | se rechaza con un error que nombra el valor; nada se redondea hasta parecer plausible |
| Uso inseguro de memoria | Rust seguro y simple con `forbid(unsafe_code)` |

**Lo que no se defiende:** un resultado producido sin errores no es un resultado verificado. Nada de esto conoce los límites de una máquina y el programa no ha tenido revisión independiente. Informe de una vulnerabilidad en privado (véase [SECURITY.md](SECURITY.md)).

**El proyecto de la suite.** Un fichero `.eh3d` tiene una rama por programa. `project info FICHERO.eh3d` muestra el trabajo (las capas de la rama `manufacturing/`, que es un paquete `.eh3dproj`) y la imagen guardada en el proyecto, y `project render FICHERO.eh3d` dibuja las capas del trabajo y guarda la imagen en la rama `gerberviewer/`, con una copia de las capas de las que sale y el contenido de la rama de la que vienen. Ninguna otra rama cambia. Si el trabajo cambia después, `project info` avisa de que la imagen está desactualizada y termina con 2.

En la ventana, cada capa tiene su propia opacidad y su sitio en la pila, se avisa de la capa tapada o casi invisible, la regla toma dos clics sobre la capa elegida y mide desde el pad o vértice que atrapa (mm, pulgadas o milésimas), un fichero `.cfg` soltado da los ajustes y un `.eh3d` soltado abre las capas de su trabajo para guardar la imagen en el proyecto.

## 🔌 Interfaces

La biblioteca es `eh3d_gerberviewer` (`use eh3d_gerberviewer::...`); la línea de comandos es `eh3d-gerberview`. Las órdenes son estas; cada una imprime su resultado por la salida estándar e informa de un error por la salida de errores con un código de salida distinto de cero. No hay acceso a la red.

El código de salida sigue la convención de la suite: 0 si la ejecución fue bien, 1 si una comprobación no se supera o falló el trabajo (por ejemplo un fichero que no se puede leer) y 2 si la línea de comandos se usó mal (un comando u opción desconocidos, o algo que un comando necesita y falta). `gap --min` termina con 1 si la separación es menor que el mínimo: la comprobación se hizo y no se superó. `check` termina con 1 cuando no se supera, y también cuando no encuentra nada pero no ha podido comprobar una parte de los ficheros (una capa que no se dibuja exactamente o que puede estar cortada, ficheros de taladros sin capa de cobre contra la que comprobar los agujeros, nada que comparar): ese resultado no es concluyente, no es un aprobado. `inconclusive_exit_zero = yes` en el fichero de `--config` termina con 0 una ejecución no concluyente, y la salida lo sigue diciendo.

```text
EH3D-GERBERVIEWER/
├── src/
│   ├── align.rs                                 una parte de la lógica
│   ├── browse.rs                                la lista de ficheros de la ventana que abre un fichero
│   ├── cli_args.rs                              los argumentos de la línea de comandos, el mismo fichero en cada utilidad pequeña
│   ├── draw.rs                                  lo que dibuja la ventana: las formas y los triángulos de las regiones
│   ├── eh3dfile.rs                              el proyecto .eh3d: entra el trabajo, la imagen queda en su rama y se avisa si queda vieja
│   ├── gap.rs                                   la separación exacta entre dos objetos de cualquier tipo, y entre dos capas
│   ├── gui.rs                                   la ventana (egui, con la característica gui): dibuja el estado y transmite lo que hace la persona
│   ├── lang.rs                                  las palabras de la ventana en los ocho idiomas
│   ├── layers.rs                                la pila de capas: opacidad, orden, avisos y una imagen por software
│   ├── lib.rs                                   la biblioteca: lo que usa cada orden
│   ├── main.rs                                  la línea de comandos
│   ├── measure.rs                               una parte de la lógica
│   ├── ruler.rs                                 la regla: ajuste a vértices y centros de pad, distancia y ángulo
│   ├── scene.rs                                 una parte de la lógica
│   ├── settings.rs                              los ajustes del fichero de configuración, con un rango para cada uno
│   ├── shot.rs                                  el modo de captura de la ventana (--shot): sus argumentos, leídos y comprobados sin pantalla
│   ├── svg.rs                                   una parte de la lógica
│   ├── viewport.rs                              zoom y desplazamiento de la imagen, en números simples
│   ├── window.rs                                el estado de la ventana sin pantalla: capas, parámetros, medidas, comprobaciones, exportación y estado
│   ├── repeat.rs                                las copias de una repetición, escritas antes de crear las formas
│   └── compose.rs                               una capa compuesta en orden: polaridad clara, bloques, agujeros y macros
├── tests/
│   ├── fuzz.rs                                  pruebas con semilla fija: ficheros dañados, cortes y números raros
│   ├── golden.rs                                tests de la salida de las órdenes con los ficheros de ejemplo, calculada a mano
│   ├── viewer.rs                                pruebas de la biblioteca y la línea de comandos
│   ├── window_cli.rs                            pruebas de que una compilación sin la característica gui sigue siendo solo línea de comandos
│   ├── gap.rs                                   pruebas de la separación: fórmulas, contacto, orden y el comando
│   ├── layers.rs                                pruebas de la pila: opacidad completa, orden, límites y avisos
│   ├── ruler.rs                                 pruebas de la regla: ajuste, tolerancia, unidades, ángulo y el comando
│   ├── settings.rs                              pruebas del fichero de configuración: rangos, líneas, límites y copias dañadas
│   ├── reqs.rs                                  pruebas del registro de requisitos: cada uno nombra una prueba que existe y un estado coherente
│   ├── project.rs                               pruebas del proyecto: ramas, desactualizado, línea de comandos y ventana
│   ├── step_repeat.rs                           pruebas de la repetición: copias, límite y avisos
│   └── compose.rs                               pruebas de la composición: cortes, huecos, bloques, macros y límites
├── examples/
│   ├── sample.gtl                               una muestra para probar el programa
│   ├── sample.ncd                               una muestra para probar el programa
│   └── gerberview.cfg                           los ajustes con sus valores por defecto, para copiar y cambiar
├── docs/
│   ├── architecture.json                        datos de la imagen de Arquitectura
│   ├── NOT_YET.md                               buenas ideas fuera de esta versión, con el porqué y el cuándo
│   ├── REQUIREMENTS.md                          el registro de requisitos: estado, evidencia y la prueba de cada uno
│   ├── SCOPE.md                                 para qué sirve, qué no hará y qué no decide nunca
│   ├── STATUS.md                                qué existe, qué falta y qué sigue abierto
│   └── structure.json                           datos de la imagen de Estructura
├── tools/                                       comprobación del CI y del README y herramientas de imágenes
├── images/                                      banner y las imágenes de Arquitectura y Estructura del repositorio
├── .github/                                     flujos de CI y de publicación, plantillas de issues y pull requests
├── eh3d.project.json                            manifiesto: versión, rol, madurez y comando de compilación
├── Cargo.toml Cargo.lock                        el workspace y sus dependencias fijadas
├── rust-toolchain.toml                          la toolchain de Rust fijada
├── CHANGELOG.md                                 qué cambió en cada versión
├── AGENTS.md                                    las reglas para quien cambie el repositorio
├── SECURITY.md SUPPORT.md                       cómo informar de una vulnerabilidad y dónde preguntar
└── CONTRIBUTING.md CODE_OF_CONDUCT.md LICENSE   cómo contribuir, el código de conducta y la licencia
```

## ⚙️ Configuración

Los valores que la persona ajusta viven en un fichero de configuración de líneas `clave = valor` (`examples/gerberview.cfg` lista cada clave con su valor por defecto y su rango): la tolerancia de ajuste de la regla, la unidad de una medida, las opacidades de las capas y los límites de capas y de pares comparados. También lleva el límite de las copias de repetición (`step_repeat_max_commands`) y la composición de una capa (`compose_layers`, `compose_max_items`, `compose_max_cuts`). Las órdenes `render`, `info`, `measure`, `check`, `ruler` y `gap` lo leen con `--config FICHERO`; un valor fuera de su rango, una clave desconocida o una clave escrita dos veces es un error que nombra su línea. Lo demás se da como argumentos de la línea de comandos (véase Interfaces) y cada valor por defecto está escrito en la ayuda de la orden (`eh3d-gerberview help`). Los límites fijos están en el código como constantes con nombre y las pruebas los cubren.

## 🚀 Inicio rápido

Necesita una cadena de herramientas Rust estable (1.89 o más reciente).

```bash
cargo build --release
cargo test
cargo run --release -- info examples/sample.gtl examples/sample.ncd
cargo run --release --features gui   # the window
cargo run --release --features gui -- --shot screen.png examples/sample.gtl   # a picture of the window
```

Para sacar una captura de la ventana sin abrirla a mano, ejecútelo con `--shot FICHERO.png` (también `--size WxH`, `--theme forge|dark|light`, `--wait N`, `--lang CODE`, `--open FILE`, `--replace`): se abre con ese tamaño, guarda el PNG, no guarda ajustes y se cierra solo (código de salida 0 si se escribió el fichero, 1 si no, 2 si los argumentos están mal).

## 🧪 Pruebas

El conjunto tiene 284 pruebas (`cargo test`, ejecutadas en Windows y Linux en el CI). Comprueban los casos normales, los casos límite y las entradas dañadas: ficheros vacíos, basura y ficheros cortados nunca provocan un pánico. El CI ejecuta además `cargo fmt --check`, `cargo clippy` con las advertencias como errores y `python -I tools/ci_validate.py`.

## 🏗️ Compilación y publicación

La versión está en `Cargo.toml` y en `eh3d.project.json`; cada versión tiene su entrada en [CHANGELOG.md](CHANGELOG.md). `build.bat` / `build.sh` compilan el programa, `test.bat` / `test.sh` ejecutan las pruebas y `run.bat` / `run.sh` lo ejecutan con un ejemplo. Las versiones se publican en GitHub.

### Descargas

Cada versión trae el programa con su ventana para Windows (64 y 32 bits), Linux (64 bits) y macOS (Apple silicon e Intel), como `<nombre>-<versión>-<sistema>.zip` (Windows) o `.tar.gz` con el programa, la licencia, el léame, el icono y los ejemplos. Los ficheros los construye GitHub Actions, van en `SHA256SUMS` y están firmados con la clave de EH3D. Para comprobar una descarga, compara su hash con el fichero `.sha256` que la acompaña (`sha256sum -c`) y comprueba su firma con el fichero `.sig` que la acompaña (`ssh-keygen -Y verify`).

## 📂 Estructura del repositorio

<p align="center">
  <img src="images/repository-structure.svg" alt="Estructura del repositorio EH3D-GERBERVIEWER" width="100%">
</p>

<details>
<summary>Versión en texto del árbol</summary>

```text
EH3D-GERBERVIEWER/
├── src/
│   ├── align.rs                                 una parte de la lógica
│   ├── browse.rs                                la lista de ficheros de la ventana que abre un fichero
│   ├── cli_args.rs                              los argumentos de la línea de comandos, el mismo fichero en cada utilidad pequeña
│   ├── draw.rs                                  lo que dibuja la ventana: las formas y los triángulos de las regiones
│   ├── eh3dfile.rs                              el proyecto .eh3d: entra el trabajo, la imagen queda en su rama y se avisa si queda vieja
│   ├── gap.rs                                   la separación exacta entre dos objetos de cualquier tipo, y entre dos capas
│   ├── gui.rs                                   la ventana (egui, con la característica gui): dibuja el estado y transmite lo que hace la persona
│   ├── lang.rs                                  las palabras de la ventana en los ocho idiomas
│   ├── layers.rs                                la pila de capas: opacidad, orden, avisos y una imagen por software
│   ├── lib.rs                                   la biblioteca: lo que usa cada orden
│   ├── main.rs                                  la línea de comandos
│   ├── measure.rs                               una parte de la lógica
│   ├── ruler.rs                                 la regla: ajuste a vértices y centros de pad, distancia y ángulo
│   ├── scene.rs                                 una parte de la lógica
│   ├── settings.rs                              los ajustes del fichero de configuración, con un rango para cada uno
│   ├── shot.rs                                  el modo de captura de la ventana (--shot): sus argumentos, leídos y comprobados sin pantalla
│   ├── svg.rs                                   una parte de la lógica
│   ├── viewport.rs                              zoom y desplazamiento de la imagen, en números simples
│   ├── window.rs                                el estado de la ventana sin pantalla: capas, parámetros, medidas, comprobaciones, exportación y estado
│   ├── repeat.rs                                las copias de una repetición, escritas antes de crear las formas
│   └── compose.rs                               una capa compuesta en orden: polaridad clara, bloques, agujeros y macros
├── tests/
│   ├── fuzz.rs                                  pruebas con semilla fija: ficheros dañados, cortes y números raros
│   ├── golden.rs                                tests de la salida de las órdenes con los ficheros de ejemplo, calculada a mano
│   ├── viewer.rs                                pruebas de la biblioteca y la línea de comandos
│   ├── window_cli.rs                            pruebas de que una compilación sin la característica gui sigue siendo solo línea de comandos
│   ├── gap.rs                                   pruebas de la separación: fórmulas, contacto, orden y el comando
│   ├── layers.rs                                pruebas de la pila: opacidad completa, orden, límites y avisos
│   ├── ruler.rs                                 pruebas de la regla: ajuste, tolerancia, unidades, ángulo y el comando
│   ├── settings.rs                              pruebas del fichero de configuración: rangos, líneas, límites y copias dañadas
│   ├── reqs.rs                                  pruebas del registro de requisitos: cada uno nombra una prueba que existe y un estado coherente
│   ├── project.rs                               pruebas del proyecto: ramas, desactualizado, línea de comandos y ventana
│   ├── step_repeat.rs                           pruebas de la repetición: copias, límite y avisos
│   └── compose.rs                               pruebas de la composición: cortes, huecos, bloques, macros y límites
├── examples/
│   ├── sample.gtl                               una muestra para probar el programa
│   ├── sample.ncd                               una muestra para probar el programa
│   └── gerberview.cfg                           los ajustes con sus valores por defecto, para copiar y cambiar
├── docs/
│   ├── architecture.json                        datos de la imagen de Arquitectura
│   ├── NOT_YET.md                               buenas ideas fuera de esta versión, con el porqué y el cuándo
│   ├── REQUIREMENTS.md                          el registro de requisitos: estado, evidencia y la prueba de cada uno
│   ├── SCOPE.md                                 para qué sirve, qué no hará y qué no decide nunca
│   ├── STATUS.md                                qué existe, qué falta y qué sigue abierto
│   └── structure.json                           datos de la imagen de Estructura
├── tools/                                       comprobación del CI y del README y herramientas de imágenes
├── images/                                      banner y las imágenes de Arquitectura y Estructura del repositorio
├── .github/                                     flujos de CI y de publicación, plantillas de issues y pull requests
├── eh3d.project.json                            manifiesto: versión, rol, madurez y comando de compilación
├── Cargo.toml Cargo.lock                        el workspace y sus dependencias fijadas
├── rust-toolchain.toml                          la toolchain de Rust fijada
├── CHANGELOG.md                                 qué cambió en cada versión
├── AGENTS.md                                    las reglas para quien cambie el repositorio
├── SECURITY.md SUPPORT.md                       cómo informar de una vulnerabilidad y dónde preguntar
└── CONTRIBUTING.md CODE_OF_CONDUCT.md LICENSE   cómo contribuir, el código de conducta y la licencia
```

</details>

## 🗺️ Hoja de ruta y límites conocidos

**Límites conocidos hoy**

* La ventana todavía no se ha visto en una pantalla.
* No se ha probado en una máquina ni con una colección de ficheros reales y no ha tenido revisión independiente.
* El menor hueco dentro de una capa (la orden `measure` y el botón de la ventana que mide la capa) solo compara pads redondos y pistas; los pads rectangulares y las regiones los compara la orden `gap`, entre dos capas.
* La ventana dibuja las formas de una capa que se solapan una sobre otra, así que la opacidad se suma donde se encuentran.

**Siguiente**

* Ver la ventana en una pantalla y completarla: comprobar que los pads y las pistas que marca tras una medida son los correctos.
* Dibujar cada capa con su opacidad como un todo, para que no se sume donde se solapan las formas de una capa.
* Probarlo con ficheros reales y con los demás programas de la suite.

## 🌍 Idiomas

El README y los textos existen en inglés, español, francés, italiano, alemán, chino, japonés y portugués de Portugal.

## 🔗 Proyectos relacionados

* [EH3D-CORE-LIBS](https://github.com/JuanenRac/EH3D-CORE-LIBS): los lectores de Gerber, Excellon y G-code
* [EH3D-COMMON](https://github.com/JuanenRac/EH3D-COMMON): el contenedor de proyecto y los tipos compartidos de la suite
* [EH3D-SUITE-LAUNCHER](https://github.com/JuanenRac/EH3D-SUITE-LAUNCHER): el centro que encuentra y arranca los programas de la suite
* [EH3D-ISOCAM](https://github.com/JuanenRac/EH3D-ISOCAM): el fresado de aislamiento del cobre
* [EH3D-STENCILCAM](https://github.com/JuanenRac/EH3D-STENCILCAM): las plantillas de pasta de soldadura

## 📚 Documentación

* [Registro de cambios](CHANGELOG.md)
* [Alcance](docs/SCOPE.md): para qué sirve el programa, qué no hará y qué no decide nunca.
* [Requisitos](docs/REQUIREMENTS.md): el registro de capacidades, el estado de cada una y la prueba que la muestra.
* [Estado](docs/STATUS.md): qué existe, qué falta y qué sigue abierto.
* [Todavía no](docs/NOT_YET.md): buenas ideas que quedan fuera de esta versión.
* [Reglas para cambiar el repositorio](AGENTS.md): las reglas para quien cambie el repositorio.
* [Datos de arquitectura y estructura](docs/architecture.json): los datos con los que se dibujan las dos imágenes.

## 🤝 Contribuir y comunidad

* Antes de una pull request ejecute `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` y `python -I tools/ci_validate.py`: todo debe pasar. Véanse [CONTRIBUTING.md](CONTRIBUTING.md) y el [código de conducta](CODE_OF_CONDUCT.md).
* El README existe en ocho idiomas: un cambio de texto se hace en los ocho ficheros, y las dos imágenes se dibujan desde `docs/architecture.json` y `docs/structure.json` con `tools/make_architecture.py` y `tools/make_structure.py`.
* Informe de una vulnerabilidad en privado: [SECURITY.md](SECURITY.md). Preguntas, ideas e informes: electrohobby3d@gmail.com ([SUPPORT.md](SUPPORT.md)).

## 👤 AUTOR

**JuanenRac (Electro Hobby 3D)** · electrohobby3d@gmail.com

## 📜 LICENCIA

Software: GPL-3.0-or-later. Véase [LICENSE](LICENSE). Los diseños de hardware de la suite usan CERN OHL-S.
