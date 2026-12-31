<!-- =============================================================================
EH3D-GERBERVIEWER
Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
GPL-3.0-or-later - see LICENSE
============================================================================= -->

<p align="center">
  <img src="images/EH3D_BANNER.svg" alt="EH3D-GERBERVIEWER banner" width="100%">
</p>

# <img src="images/brand/icon-64.png" alt="" width="40" height="40" align="absmiddle"> EH3D-GERBERVIEWER
<p align="center"><a href="README.md">🇺🇸 English</a> | <a href="README_spa.md">🇪🇸 Español</a> | <a href="README_fra.md">🇫🇷 Français</a> | <a href="README_ita.md">🇮🇹 Italiano</a> | <a href="README_deu.md">🇩🇪 Deutsch</a> | <a href="README_zho.md">🇨🇳 中文</a> | <a href="README_jpn.md">🇯🇵 日本語</a> | 🇵🇹 <b>Português</b></p>

### Um visualizador leve de camadas Gerber e ficheiros de furação: imagens, medições e verificação de alinhamento

<p align="center">
  <img src="https://img.shields.io/badge/License-GPL%203.0--or--later-blue.svg" alt="GPL 3.0 or later">
  <img src="https://img.shields.io/badge/Stack-Rust-DEA584.svg" alt="Rust">
  <img src="https://img.shields.io/badge/Languages-8-00E5FF.svg" alt="Languages">
  <img src="https://img.shields.io/badge/Version-0.2.1-0f6cbd.svg" alt="Version">
  <img src="https://img.shields.io/badge/Maturity-functional-4CAF50.svg" alt="Maturity">
</p>

---

**Verificação de honestidade - o que funciona hoje:** uma biblioteca Rust e um programa de linha de comandos (`eh3d-gerberview`) com 288 testes que correm num computador: desenha camadas Gerber e ficheiros de furação como imagem SVG, mede pistas e folgas e verifica se as camadas se alinham. Tem uma janela (compilada com `--features gui`) que mostra as camadas umas sobre as outras com zoom e deslocamento, mas que ainda não foi vista num ecrã; não foi experimentado numa máquina e não foi verificado com uma coleção de ficheiros reais.

---

> **Estado de segurança:** este programa não controla nenhuma máquina e não é um sistema de segurança. O que produz deve ser verificado por uma pessoa antes de se executar algo numa máquina; nada disto correu em hardware real.


## 📋 Num relance

| | |
|---|---|
| Versão | `0.2.1` |
| Maturidade | Funcional |
| Testes | 288 |
| Tecnologias | Rust |
| Em hardware real | Não experimentado: nada disto correu numa máquina |

**Ir para:** [Visão geral](#-visão-geral) · [Arquitetura](#-arquitetura) · [Início rápido](#-início-rápido) · [Testes](#-testes) · [Estrutura](#-estrutura-do-repositório) · [Relacionados](#-projetos-relacionados)

## 🚦 Estado do projeto

Cada linha é uma parte deste repositório e a luz diz até onde chega hoje. É escrita com o que o repositório consegue demonstrar (testes, compilações, execuções), não com o que está previsto.

🟢 Feito e verificado · 🟡 Funciona, com limites conhecidos · 🟠 Feito a meio ou ainda por verificar · 🔴 Por fazer ou a não funcionar

| Área | Estado | O que significa aqui |
|---|---|---|
| Núcleo | 🟡 | desenha camadas Gerber e ficheiros de furação como imagem SVG, mede pistas e folgas e verifica se as camadas se alinham; testado num computador com entradas normais e danificadas, não com uma coleção de ficheiros reais. |
| Linha de comandos | 🟡 | `eh3d-gerberview` executa as mesmas funções da biblioteca e imprime o resultado; cada erro volta como mensagem e código de saída diferente de zero. |
| Testes | 🟡 | 288 testes passam (`cargo test`), com casos normais, casos-limite e entradas danificadas. |
| Segurança | 🟡 | Rust seguro e simples (`forbid(unsafe_code)`): nada entra em pânico com os ficheiros recebidos e um valor mau é um erro com o seu motivo; sem revisão independente. |
| Janela | 🟠 | Escrita (egui, `--features gui`): adicionar ou largar várias camadas e ficheiros de furação, mostrar ou ocultar cada uma, zoom e deslocamento, medir, verificar o alinhamento, exportar a imagem em SVG; a sua lógica está testada, mas ainda não foi vista num ecrã. |
| Hardware real | 🔴 | Não experimentado: nada disto foi executado numa máquina. |
| Documentação | 🟡 | README em oito idiomas, o registo de alterações e as duas imagens desenhadas a partir de `docs/`. |

## 🎯 Visão geral

* **As formas** (`src/scene.rs`, `eh3d-geometry`): pads (redondos, retangulares, ovais), pistas com a sua largura, regiões e arcos, tudo em milímetros sejam quais forem as unidades do ficheiro; os furos de um ficheiro de furação são discos do diâmetro da sua ferramenta. Os blocos de repetição são desenhados como as suas cópias, até `step_repeat_max_commands` comandos. As cópias são feitas primeiro ao longo de Y e depois de X, e cada uma começa com a abertura, a polaridade e as transformações com que o bloco começou. A polaridade clara retira cobre pela ordem do ficheiro, as aberturas de bloco são desenhadas em cada disparo, e os furos de abertura, as aberturas poligonais e todas as primitivas de macro (incluindo as que apagam, moiré e thermal) são feitos tal como são (`compose_layers`); uma forma cortada passa a ser uma região, e cada furo é ligado ao seu contorno por uma ranhura de largura nula. O que não se consegue desenhar com exatidão (uma macro ilegível, uma repetição ou composição acima do seu limite, uma imagem negativa que não se consegue inverter) é listado, uma vez cada. Uma pista traçada com uma abertura retangular é o retângulo varrido (o segmento e a abertura, um polígono), não uma linha de pontas redondas.
* **A imagem** (`src/svg.rs`): cada camada é um grupo com a sua cor (pela extensão do ficheiro) e transparência, a placa vista de cima com y para cima; uma lista vazia de camadas dá uma imagem pequena vazia, e os nomes e cores são escapados e verificados.
* **Medições e verificações** (`src/measure.rs`, `src/align.rs`): a pista mais estreita, a distância entre dois pads, a folga mínima entre pads redondos e pistas (de borda a borda, 0 onde se tocam), as camadas com o centro deslocado e os furos que não caem dentro do cobre. O `check` diz quando não há camadas para comparar em vez de afirmar que coincidem, e o `measure` aceita exatamente uma camada. Todos os comandos aceitam ainda `--max-bytes N` (um ficheiro maior é recusado antes de ser lido, com a mensagem na língua do sistema) e `--arc-tolerance MM` (o rigor dos arcos). Os furos são verificados contra a camada de cobre, reconhecida pelo atributo `.FileFunction` ou pelo nome (`copper_layer_by_role`). Uma camada é colorida pelo que diz o seu atributo `.FileFunction` (cobre de cima, de baixo ou interior, máscara, serigrafia, pasta, contorno) e o `render` dá-lhe o nome dessa função; sem atributo, ou com `colour_by_attribute` desligado, usa-se a extensão.
* **O que pode faltar é dito:** a janela mostra os avisos dos leitores (no seu idioma) e o que de um ficheiro não é desenhado com exatidão, `measure`, `ruler` e `gap` escrevem-no na saída de erros, e `--exact` recusa também um ficheiro sem comando de fim ou sem unidades, ou cujo formato de coordenadas ou zeros teve de ser assumido. `check` assinala camadas sem nada para desenhar, um ficheiro de furação sem nenhum furo e um rasgo fora do cobre, e `gap --min` não é dado como superado quando pode faltar cobre numa camada.

## 🧩 Papel no EH3D

EH3D-GERBERVIEWER é um programa da EH3D Fabrication Suite. Funciona como biblioteca e linha de comandos e, compilado com `--features gui`, como janela com o aspeto que os outros programas da suíte partilham. Lê e escreve ficheiros simples, por isso pode ser usado sozinho ou entre os outros programas.

## 🏛️ Arquitetura

<p align="center">
  <img src="images/architecture.svg" alt="Arquitetura de EH3D-GERBERVIEWER: quem o usa, o que contém e de que depende" width="100%">
</p>


Como as partes deste repositório se encaixam: quem o usa, o que contém e de que depende. A imagem é desenhada a partir de `docs/architecture.json` e verificada com o código.

## 🖼️ Capturas de ecrã

<p align="center">
  <img src="images/screens/gerberview-01-window.png" alt="a janela com a camada e o ficheiro de furação de exemplo" width="100%">
</p>

<p align="center"><em>A janela com a camada de cobre e o ficheiro de furação de amostra de `examples/`, com as camadas e os parâmetros à esquerda. A imagem foi escrita pelo modo de imagem (`--shot`) do programa publicado.</em></p>

## ✨ Funcionalidades

* **Biblioteca e linha de comandos:** cada comando de `eh3d-gerberview` é uma função da biblioteca, por isso outro programa da suíte pode chamá-la sem lançar um processo.
* **Testes com entradas danificadas:** os testes também dão ficheiros vazios, lixo, números enormes e ficheiros cortados, e nenhum pode entrar em pânico.
* **Sem adivinhar:** um valor sem sentido é um erro que diz qual e porquê, nunca um resultado que apenas parece certo.
* **Sem código unsafe:** `#![forbid(unsafe_code)]` na biblioteca e no programa.
* **Um ficheiro de furação reconhece-se pelo cabeçalho, e as camadas verificam-se com ficheiros públicos:** um ficheiro que começa por `M48` é lido como de furação qualquer que seja a extensão (`.txt`, `.nc`, nenhuma), `check` compara só os centros das camadas (assim uma máscara de soldadura maior do que o cobre alinha) e um teste desenha os ficheiros Gerber públicos dos leitores dentro da caixa que os seus resumos esperam.

## 🔒 Segurança e proteção

| Ameaça | Defesa |
|---|---|
| Um ficheiro danificado, cortado ou vazio | sem pânico: os testes cortam uma entrada válida em cada posição e dão lixo |
| Um número sem sentido (negativo, não finito, absurdamente grande) | recusado com um erro que nomeia o valor; nada é arredondado para algo plausível |
| Uso inseguro de memória | Rust seguro e simples com `forbid(unsafe_code)` |

**O que não é defendido:** um resultado produzido sem erros não é um resultado verificado. Nada aqui conhece os limites de uma máquina e o programa não teve revisão independente. Comunique uma vulnerabilidade em privado (ver [SECURITY.md](SECURITY.md)).

**O projeto da suite.** Um ficheiro `.eh3d` tem um ramo por programa. `project info FICHEIRO.eh3d` mostra o trabalho (as camadas do ramo `manufacturing/`, um pacote `.eh3dproj`) e a imagem guardada no projeto, e `project render FICHEIRO.eh3d` desenha as camadas do trabalho e guarda a imagem no ramo `gerberviewer/`, com uma cópia das camadas usadas e o conteúdo do ramo de onde vêm. Nenhum outro ramo muda. Se o trabalho mudar depois, `project info` avisa que a imagem está desatualizada e termina com 1.

Na janela, cada camada tem a sua opacidade e o seu lugar na pilha, uma camada tapada ou quase invisível é avisada, a régua toma dois cliques na camada escolhida e mede a partir do pad ou vértice apanhado (mm, polegadas ou mils), um ficheiro `.cfg` largado dá as definições e um `.eh3d` largado abre as camadas do seu trabalho para guardar a imagem no projeto. A janela preenche todas as regiões, incluindo um plano de cobre cortado com milhares de vértices, até ao trabalho de `window_fill_max_work`; para além disso, uma região é desenhada como contorno e a camada di-lo. Com a régua ativa, o ponto que um clique apanharia é rodeado, a medida segue o ponteiro até ao segundo clique e mostra o seu comprimento, os pads e pistas apanhados são pintados na cor de destaque, e Esc ou um clique direito apaga-a. A janela compara a camada selecionada com um ficheiro mais recente (`Comparar com...`): o que se mantém fica cinzento, o removido vermelho e o acrescentado verde, com as duas áreas; permite ainda dizer o que é uma camada (cobre superior, inferior ou interior, máscara, serigrafia, pasta, contorno) quando o ficheiro não o diz ou diz mal. A janela lembra a função escolhida à mão para cada ficheiro e repõe-na quando ele volta a ser aberto; `Conforme o ficheiro` esquece-a, um ficheiro que agora diz outra coisa é lido como diz, e um ficheiro de escolhas danificado não é usado (`gerberview-functions.txt` na pasta de definições do utilizador). Os comandos `diff` e `--function` fazem o mesmo que a janela, mas não guardam nada; as áreas são tão exatas quanto o píxel usado, e ninguém viu este desenho num ecrã.

## 🔌 Interfaces

A biblioteca é `eh3d_gerberviewer` (`use eh3d_gerberviewer::...`); a linha de comandos é `eh3d-gerberview`. Os comandos são estes; cada um imprime o resultado na saída padrão e comunica um erro na saída de erros com um código de saída diferente de zero. Não há acesso à rede.

O código de saída segue a convenção da suite: 0 se a execução correu bem, 1 se uma verificação não passou ou o trabalho falhou (por exemplo um ficheiro que não se consegue ler) e 2 se a linha de comandos foi mal utilizada (um comando ou uma opção desconhecidos, ou algo de que um comando precisa e que falta). `gap --min` termina com 1 quando a separação é inferior ao mínimo: a verificação foi feita e não foi superada. `check` termina com 1 quando não passa, e também quando não encontra nada mas não pôde verificar uma parte dos ficheiros (uma camada não desenhada com exatidão ou talvez cortada, ficheiros de furação sem camada de cobre para os furos, nada para comparar): o resultado é inconclusivo, não é uma aprovação. `inconclusive_exit_zero = yes` no ficheiro de `--config` termina com 0 uma execução inconclusiva, e a saída continua a dizê-lo.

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

## ⚙️ Configuração

Os valores que a pessoa ajusta vivem num ficheiro de configuração de linhas `chave = valor` (`examples/gerberview.cfg` lista cada chave com o seu valor por omissão e o seu intervalo): a tolerância de ajuste da régua, a unidade de uma medida, as opacidades das camadas e os limites de camadas e de pares comparados. Contém também o limite das cópias de repetição (`step_repeat_max_commands`) e a composição de uma camada (`compose_layers`, `compose_max_items`, `compose_max_cuts`, `window_fill_max_work`). Os comandos `render`, `info`, `measure`, `check`, `ruler` e `gap` leem-no com `--config FICHEIRO`; um valor fora do seu intervalo, uma chave desconhecida ou uma chave escrita duas vezes é um erro que indica a sua linha. O resto é dado como argumentos da linha de comandos (ver Interfaces) e cada valor por omissão está escrito na ajuda do comando (`eh3d-gerberview help`). Os limites fixos são constantes com nome no código, cobertas por testes.

## 🚀 Início rápido

Precisa de uma cadeia de ferramentas Rust estável (1.89 ou mais recente).

```bash
cargo build --release
cargo test
cargo run --release -- info examples/sample.gtl examples/sample.ncd
cargo run --release --features gui   # the window
cargo run --release --features gui -- --shot screen.png examples/sample.gtl   # a picture of the window
```

Para tirar uma captura da janela sem a abrir à mão, execute-o com `--shot FICHEIRO.png` (também `--size WxH`, `--theme forge|dark|light`, `--wait N`, `--lang CODE`, `--open FILE`, `--replace`): abre-se com esse tamanho, guarda o PNG, não guarda definições e fecha-se sozinho (código de saída 0 se o ficheiro foi escrito, 1 se não, 2 se os argumentos estiverem errados).

## 🧪 Testes

O conjunto tem 288 testes (`cargo test`, executados em Windows e Linux no CI). Verificam os casos normais, os casos-limite e as entradas danificadas: ficheiros vazios, lixo e ficheiros cortados nunca provocam pânico. O CI executa ainda `cargo fmt --check`, `cargo clippy` com avisos como erros e `python -I tools/ci_validate.py`.

## 🏗️ Compilação e publicação

A versão está em `Cargo.toml` e em `eh3d.project.json`; cada versão tem a sua entrada em [CHANGELOG.md](CHANGELOG.md). `build.bat` / `build.sh` compilam o programa, `test.bat` / `test.sh` executam os testes e `run.bat` / `run.sh` executam-no com um exemplo. As versões são publicadas no GitHub.

### Transferências

Cada versão traz o programa com a sua janela para Windows (64 e 32 bits), Linux (64 bits) e macOS (Apple silicon e Intel), como `<nome>-<versão>-<sistema>.zip` (Windows) ou `.tar.gz` com o programa, a licença, o leia-me, o ícone e os exemplos. Os ficheiros são construídos pelo GitHub Actions, constam, com o seu SHA-256, de `eh3d-release.json` e estão assinados com a chave da EH3D. Para verificar uma transferência, compare o seu hash com o ficheiro `.sha256` que a acompanha (`sha256sum -c`) e verifique a assinatura com o ficheiro `.sig` que a acompanha (`ssh-keygen -Y verify`). Cada versão tem também um ficheiro `SHA256SUMS` com o SHA-256 de todos os seus ficheiros (`sha256sum -c --ignore-missing SHA256SUMS`); as versões publicadas antes de este ficheiro ser acrescentado não o têm.

## 📂 Estrutura do repositório

<p align="center">
  <img src="images/repository-structure.svg" alt="Estrutura do repositório EH3D-GERBERVIEWER" width="100%">
</p>

<details>
<summary>Versão em texto da árvore</summary>

```text
EH3D-GERBERVIEWER/
├── src/
│   ├── align.rs                                 uma parte da lógica
│   ├── cli_args.rs                              os argumentos da linha de comandos, o mesmo ficheiro em cada utilitário pequeno
│   ├── diff.rs                                  o que duas revisões de uma camada acrescentam e removem
│   ├── draw.rs                                  o que a janela desenha: as formas e os triângulos das regiões
│   ├── eh3dfile.rs                              o projeto .eh3d: entra o trabalho, a imagem fica no seu ramo e avisa se fica desatualizada
│   ├── function.rs                              a função de uma camada escolhida à mão
│   ├── gap.rs                                   a separação exata entre dois objetos de qualquer tipo, e entre duas camadas
│   ├── gui.rs                                   a janela (egui, com a funcionalidade gui): desenha o estado e transmite o que a pessoa faz
│   ├── lang.rs                                  as palavras da janela nos oito idiomas
│   ├── layers.rs                                a pilha de camadas: opacidade, ordem, avisos e uma imagem por software
│   ├── lib.rs                                   a biblioteca: o que cada comando usa
│   ├── main.rs                                  a linha de comandos
│   ├── measure.rs                               uma parte da lógica
│   ├── remember.rs                              as funções escolhidas à mão, guardadas por ficheiro
│   ├── ruler.rs                                 a régua: ajuste a vértices e centros de pad, distância e ângulo
│   ├── scene.rs                                 uma parte da lógica
│   ├── settings.rs                              as definições do ficheiro de configuração, cada uma com o seu intervalo
│   ├── svg.rs                                   uma parte da lógica
│   ├── window.rs                                o estado da janela sem ecrã: camadas, parâmetros, medidas, verificações, exportação e estado
│   ├── repeat.rs                                as cópias de uma repetição, escritas antes de criar as formas
│   └── compose.rs                               uma camada composta por ordem: polaridade clara, blocos, furos e macros
├── tests/
│   ├── fuzz.rs                                  testes com semente fixa: ficheiros danificados, cortes e números estranhos
│   ├── golden.rs                                testes da saída dos comandos com os ficheiros de exemplo, calculada à mão
│   ├── revisions.rs                             testes da comparação de revisões e da função escolhida
│   ├── remember.rs                              testes das funções de camada guardadas
│   ├── viewer.rs                                testes da biblioteca e da linha de comandos
│   ├── window_cli.rs                            testes de que uma compilação sem a funcionalidade gui continua a ser só linha de comandos
│   ├── gap.rs                                   testes da separação: fórmulas, contacto, ordem e o comando
│   ├── layers.rs                                testes da pilha: opacidade no todo, ordem, limites e avisos
│   ├── ruler.rs                                 testes da régua: ajuste, tolerância, unidades, ângulo e o comando
│   ├── settings.rs                              testes do ficheiro de configuração: intervalos, linhas, limites e cópias danificadas
│   ├── reqs.rs                                  testes do registo de requisitos
│   ├── project.rs                               testes do projeto: ramos, desatualizado, linha de comandos e janela
│   ├── step_repeat.rs                           testes da repetição: cópias, limite e notas
│   ├── compose.rs                               testes da composição: cortes, furos, blocos, macros e limites
│   ├── atomic.rs                                testes de que `render` escreve a imagem inteira e nunca sobre uma camada
│   ├── attribute_colour.rs                      testes da cor e do nome de uma camada a partir do seu `.FileFunction`
│   ├── behaviour.rs                             testes no limite exato de cada regra: zoom e deslocamento, a lista de ficheiros, as definições
│   ├── doubts.rs                                testes do que não pode passar em silêncio: um ficheiro talvez cortado, sem unidades
│   ├── exact.rs                                 testes de que `render` e `check` dizem o que não é desenhado exatamente e `--exact` recusa
│   ├── exit_codes.rs                            testes dos códigos de saída da suite: 0, 1 e 2
│   ├── more.rs                                  mais testes: os limites das medidas e os furos fora do cobre
│   ├── private_corpus.rs                        testes dos leitores sobre uma coleção privada de ficheiros de amostra
│   └── readme.rs                                testes que executam o que o README promete, linha a linha, nos ficheiros de examples/
├── examples/
│   ├── sample.gtl                               um exemplo para experimentar o programa
│   ├── sample.ncd                               um exemplo para experimentar o programa
│   └── gerberview.cfg                           as definições com os valores por omissão, para copiar e alterar
├── docs/
│   ├── architecture.json                        dados da imagem de Arquitetura
│   ├── NOT_YET.md                               boas ideias fora desta versão, com o porquê e o quando
│   ├── REQUIREMENTS.md                          o registo de requisitos: estado, evidência e teste de cada um
│   ├── SCOPE.md                                 para que serve, o que não fará e o que nunca decide
│   ├── STATUS.md                                o que existe, o que falta e o que continua em aberto
│   ├── THREAT_MODEL.md                          o modelo de ameaças: o que se protege e em que não se confia
│   ├── structure.json                           dados da imagem de Estrutura
│   └── THIRD_PARTY_NOTICES                      os avisos de terceiros: os crates com que o programa é compilado e as suas licenças
├── tools/                                       verificação da CI e do README e ferramentas de imagens
├── images/                                      banner e as imagens de Arquitetura e Estrutura do repositório
├── .github/                                     fluxos de CI e de publicação, modelos de issues e pull requests
├── eh3d.project.json                            manifesto: versão, papel, maturidade e comando de compilação
├── Cargo.toml Cargo.lock                        o workspace e as suas dependências fixadas
├── rust-toolchain.toml                          a toolchain de Rust fixada
├── CHANGELOG.md                                 o que mudou em cada versão
├── AGENTS.md                                    as regras para quem altera o repositório
├── SECURITY.md SUPPORT.md                       como comunicar uma vulnerabilidade e onde perguntar
└── CONTRIBUTING.md CODE_OF_CONDUCT.md LICENSE   como contribuir, o código de conduta e a licença
```

</details>

## 🗺️ Roteiro e limites conhecidos

**Limites conhecidos hoje**

* A janela ainda não foi vista num ecrã.
* Não foi experimentado numa máquina nem com uma coleção de ficheiros reais e não teve revisão independente.
* A menor folga dentro de uma camada (o comando `measure` e o botão da janela que mede a camada) compara apenas pads redondos e pistas; os pads retangulares e as regiões são comparados pelo comando `gap`, entre duas camadas.
* A janela desenha as formas sobrepostas de uma camada umas sobre as outras, pelo que a opacidade se soma onde se encontram.

**A seguir**

* Ver a janela num ecrã e completá-la: verificar que os pads e as pistas que marca depois de uma medida são os certos.
* Desenhar cada camada com a sua opacidade como um todo, para que não se some onde as formas de uma camada se sobrepõem.
* Experimentá-lo com ficheiros reais e com os outros programas da suíte.

## 🌍 Idiomas

O README e os textos existem em inglês, espanhol, francês, italiano, alemão, chinês, japonês e português europeu.

## 🔗 Projetos relacionados

* [EH3D-CORE-LIBS](https://github.com/JuanenRac/EH3D-CORE-LIBS): os leitores de Gerber, Excellon e G-code
* [EH3D-COMMON](https://github.com/JuanenRac/EH3D-COMMON): o contentor de projeto e os tipos partilhados da suíte
* [EH3D-SUITE-LAUNCHER](https://github.com/JuanenRac/EH3D-SUITE-LAUNCHER): o centro que encontra e arranca os programas da suíte
* [EH3D-ISOCAM](https://github.com/JuanenRac/EH3D-ISOCAM): a fresagem de isolamento do cobre
* [EH3D-STENCILCAM](https://github.com/JuanenRac/EH3D-STENCILCAM): os stencils de pasta de solda

## 📚 Documentação

* [Registo de alterações](CHANGELOG.md)
* [Âmbito](docs/SCOPE.md): para que serve o programa, o que não fará e o que nunca decide.
* [Requisitos](docs/REQUIREMENTS.md): o registo das capacidades, o estado de cada uma e o teste que a mostra.
* [Estado](docs/STATUS.md): o que existe, o que falta e o que continua em aberto.
* [Modelo de ameaças](docs/THREAT_MODEL.md): o que o programa protege, em que não confia e o que fica em aberto.
* [Ainda não](docs/NOT_YET.md): boas ideias que ficam fora desta versão.
* [Regras para alterar o repositório](AGENTS.md): as regras para quem altera o repositório.
* [Dados de arquitetura e estrutura](docs/architecture.json): os dados a partir dos quais as duas imagens são desenhadas.
* [Avisos de terceiros](docs/THIRD_PARTY_NOTICES): os crates com que o programa é compilado, as suas licenças e os seus avisos de direitos de autor.

## 🤝 Contribuir e comunidade

* Antes de um pull request execute `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` e `python -I tools/ci_validate.py`: tudo tem de passar. Veja [CONTRIBUTING.md](CONTRIBUTING.md) e o [código de conduta](CODE_OF_CONDUCT.md).
* O README existe em oito idiomas: uma alteração ao texto faz-se nos oito ficheiros, e as duas imagens são desenhadas a partir de `docs/architecture.json` e `docs/structure.json` por `tools/make_architecture.py` e `tools/make_structure.py`.
* Comunique uma vulnerabilidade em privado: [SECURITY.md](SECURITY.md). Perguntas, ideias e relatos: electrohobby3d@gmail.com ([SUPPORT.md](SUPPORT.md)).

## 👤 AUTOR

**JuanenRac (Electro Hobby 3D)** · electrohobby3d@gmail.com

## 📜 LICENÇA

Software: GPL-3.0-or-later. Ver [LICENSE](LICENSE). Os projetos de hardware da suite usam a CERN OHL-S.
