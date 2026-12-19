<p align="center">
  <img src="images/EH3D_BANNER.svg" alt="EH3D-GERBERVIEWER banner" width="100%">
</p>

# <img src="images/brand/icon-64.png" alt="" width="40" height="40" align="absmiddle"> EH3D-GERBERVIEWER
<p align="center"><a href="README.md">🇺🇸 English</a> | <a href="README_spa.md">🇪🇸 Español</a> | <a href="README_fra.md">🇫🇷 Français</a> | <a href="README_ita.md">🇮🇹 Italiano</a> | <a href="README_deu.md">🇩🇪 Deutsch</a> | 🇨🇳 <b>中文</b> | <a href="README_jpn.md">🇯🇵 日本語</a> | <a href="README_por.md">🇵🇹 Português</a></p>

### Gerber 层和钻孔文件的轻量查看器：图像、测量和对齐检查

<p align="center">
  <img src="https://img.shields.io/badge/License-GPL%203.0--or--later-blue.svg" alt="GPL 3.0 or later">
  <img src="https://img.shields.io/badge/Stack-Rust-DEA584.svg" alt="Rust">
  <img src="https://img.shields.io/badge/Languages-8-00E5FF.svg" alt="Languages">
  <img src="https://img.shields.io/badge/Version-0.1.5-0f6cbd.svg" alt="Version">
  <img src="https://img.shields.io/badge/Maturity-functional-4CAF50.svg" alt="Maturity">
</p>

---

**诚实检查 - 当前真正能运行的内容：** 一个 Rust 库和一个命令行程序（`eh3d-gerberview`），有 284 个在电脑上运行的测试：把 Gerber 层和钻孔文件绘制成 SVG 图，测量走线和间距，并检查各层是否对齐。它有一个窗口（用 `--features gui` 构建），可把各层叠加显示并缩放和平移，但窗口尚未在屏幕上看过，没有在机器上试过，也没有用大量真实文件验证过。

---

> **安全状态：** 本程序不控制任何机器，也不是安全系统。它的输出在机器上运行之前必须由人检查；这里的任何内容都没有在真实硬件上运行过。


## 📋 速览

| | |
|---|---|
| 版本 | `0.1.5` |
| 成熟度 | 可用 |
| 测试 | 284 |
| 技术栈 | Rust |
| 真实硬件 | 未试过：这里的任何内容都没有在机器上运行过 |

**跳转到：** [概述](#-概述) · [架构](#-架构) · [快速开始](#-快速开始) · [测试](#-测试) · [结构](#-仓库结构) · [相关项目](#-相关项目)

## 🚦 项目状态

每一行是本仓库的一个部分，灯号表示它今天做到了哪一步。内容依据仓库能够展示的证据（测试、构建、运行），而不是计划。

🟢 已完成并验证 · 🟡 可用，有已知限制 · 🟠 部分完成或尚未验证 · 🔴 未完成或不可用

| 领域 | 状态 | 在这里的含义 |
|---|---|---|
| 核心 | 🟡 | 把 Gerber 层和钻孔文件绘制成 SVG 图，测量走线和间距，并检查各层是否对齐；已在电脑上用正常和损坏的输入测试，未用大量真实文件验证。 |
| 命令行 | 🟡 | `eh3d-gerberview` 运行与库相同的函数并打印结果；每个错误都以消息和非零退出码返回。 |
| 测试 | 🟡 | 284 个测试通过（`cargo test`），包含正常情况、边界情况和损坏的输入。 |
| 安全 | 🟡 | 纯安全 Rust（`forbid(unsafe_code)`）：处理收到的文件时不会 panic，错误的值会返回带原因的错误；没有独立审查。 |
| 窗口 | 🟠 | 已编写（egui，`--features gui`）：添加或拖入多个层和钻孔文件、显示或隐藏每一层、缩放和平移、测量、检查对齐、将图片导出为 SVG；其逻辑已测试，但尚未构建，也尚未在屏幕上看过。 |
| 真实硬件 | 🔴 | 未试过：这里的任何内容都没有在机器上运行过。 |
| 文档 | 🟡 | 八种语言的 README、更新日志，以及由 `docs/` 绘制的两张图。 |

## 🎯 概述

* **图形**（`src/scene.rs`，`eh3d-geometry`）：焊盘（圆形、矩形、长圆形）、带宽度的走线、区域和圆弧，无论文件单位如何，一律用毫米；钻孔文件的孔按刀具直径变成圆盘。步进重复块按其各个副本绘制，最多 `step_repeat_max_commands` 条命令。副本先沿 Y、再沿 X 生成，每个副本都以块开始时的光圈、极性和变换开始。清除极性按文件顺序去除铜箔，块光圈在每次曝光处绘制，光圈孔、多边形光圈和所有宏图元（包括清除类、莫尔和热焊盘）按实际形状生成（`compose_layers`）；被切割的图形变为区域，每个孔用一条零宽度的缝与外轮廓相连。无法精确绘制的内容（无法读取的宏、超过上限的重复或合成、负片图像）会各列出一次。 用矩形光圈绘制的走线是扫过的矩形（线段与光圈组成的多边形），而不是圆头线。
* **图像**（`src/svg.rs`）：每一层是一个带自己颜色（按文件扩展名）和透明度的分组，板子从上往下看，y 轴向上；层列表为空时得到一张小的空图，名称和颜色会被转义并检查。
* **测量与检查**（`src/measure.rs`、`src/align.rs`）：最窄的走线、两个焊盘之间的距离、圆形焊盘和走线之间的最小间距（边到边，接触处为 0）、中心偏移的层，以及不在铜箔内的孔。没有可比较的层时，`check` 会如实说明而不是声称各层对齐；`measure` 只接受一个层。 所有命令还接受 `--max-bytes N`（更大的文件在读取前即被拒绝，信息使用系统语言）和 `--arc-tolerance MM`（圆弧的跟随精度）。 钻孔与铜层进行核对，铜层由 `.FileFunction` 属性或文件名识别（`copper_layer_by_role`）。 层按其 `.FileFunction` 属性着色（顶层、底层或内层铜，阻焊，丝印，锡膏，外形），`render` 用该功能命名；没有属性或 `colour_by_attribute` 关闭时使用扩展名。
* **可能缺失的内容会明确指出：** 窗口显示读取器的警告（使用界面语言）以及文件中未精确绘制的内容，`measure`、`ruler` 和 `gap` 将其写到错误输出，`--exact` 还会拒绝没有结束指令或没有单位的文件，以及坐标格式或零省略方式只能靠推定的文件。`check` 会报告没有任何可绘制内容的层、没有任何孔的钻孔文件以及铜外的槽孔；当某一层可能缺少铜时，`gap --min` 不会判为通过。

## 🧩 在 EH3D 中的角色

EH3D-GERBERVIEWER 是 EH3D Fabrication Suite 的一个程序。它以库和命令行的形式工作，用 `--features gui` 构建时还是一个与套件其他程序外观一致的窗口。它读写简单的文件，因此可以单独使用，也可以用在其他程序之间。

## 🏛️ 架构

<p align="center">
  <img src="images/architecture.svg" alt="EH3D-GERBERVIEWER 的架构：谁在使用、包含什么、依赖什么" width="100%">
</p>


本仓库各部分如何配合：谁使用它、它包含什么、它依赖什么。图由 `docs/architecture.json` 绘制并与代码核对。

## ✨ 功能

* **库加命令行：** `eh3d-gerberview` 的每个命令都是库中的函数，套件中的其他程序无需启动进程即可调用。
* **损坏输入的测试：** 测试还会输入空文件、乱码、巨大数字和被截断的文件，任何情况都不允许 panic。
* **不猜测：** 没有意义的值是一个说明哪个值、为什么的错误，绝不是只是看起来正确的结果。
* **没有 unsafe 代码：** 库和程序中都有 `#![forbid(unsafe_code)]`。
* **按文件头识别钻孔文件，并用公开文件检查图层：** 以 `M48` 开头的文件无论扩展名是什么（`.txt`、`.nc`、没有）都按钻孔文件读取，`check` 只比较图层的中心（所以比铜层更大的阻焊层也算对齐），测试会把读取器的公开 Gerber 文件绘制在其摘要所预期的范围之内。

## 🔒 安全与防护

| 威胁 | 防御 |
|---|---|
| 损坏、被截断或为空的文件 | 不会 panic：测试在每个位置截断有效输入并输入乱码 |
| 没有意义的数字（负数、非有限值、过大的数） | 以指出该值的错误拒绝；不会被舍入成看似合理的值 |
| 不安全的内存使用 | 带 `forbid(unsafe_code)` 的纯安全 Rust |

**没有防御的内容：** 无错误产生的结果不等于经过验证的结果。这里没有任何内容了解机器的极限，程序也没有经过独立审查。请私下报告漏洞（见 [SECURITY.md](SECURITY.md)）。

**套件项目。** `.eh3d` 文件为每个程序保存一个分支。`project info FILE.eh3d` 显示作业（`manufacturing/` 分支中的图层，即一个 `.eh3dproj` 包）以及项目中保存的图片；`project render FILE.eh3d` 绘制作业图层，并把图片保存到 `gerberviewer/` 分支，同时记录所用图层的副本及其来源分支的内容。其他分支保持不变。之后作业如有改动，`project info` 会提示图片已过期，并以 2 结束。

在窗口中，每个图层有自己的不透明度和叠放顺序，被遮挡或几乎看不见的图层会给出警告；标尺在所选图层上点击两次，从捕捉到的焊盘或顶点进行测量（毫米、英寸或 mil）；拖入 `.cfg` 文件即读取设置；拖入 `.eh3d` 文件会打开其作业图层，并可把图片保存回项目。

## 🔌 接口

库为 `eh3d_gerberviewer`（`use eh3d_gerberviewer::...`），命令行为 `eh3d-gerberview`。命令如下；每个命令把结果打印到标准输出，把错误以非零退出码报告到标准错误。没有网络访问。

退出码遵循套件的约定：运行顺利为 0，检查未通过或工作失败（例如文件无法读取）为 1，命令行用法错误（未知的命令或选项，或命令所需内容缺失）为 2。`gap --min` 在间距低于最小值时以 1 结束：检查已运行但未通过。 `check` 未通过时以 1 结束；如果什么都没发现、但文件的一部分未能检查（未能精确绘出或可能被截断的层、没有可对照铜层的钻孔文件、没有可比较的内容），同样以 1 结束：该结果无法定论，不算通过。在 `--config` 文件中写 `inconclusive_exit_zero = yes` 可让无法定论的运行以 0 结束，输出仍会说明。

```text
EH3D-GERBERVIEWER/
├── src/
│   ├── align.rs                                 逻辑的一部分
│   ├── browse.rs                                打开文件窗口的文件列表
│   ├── cli_args.rs                              命令行参数：每个小工具中的同一个文件
│   ├── draw.rs                                  窗口绘制的内容：图形和区域的三角形
│   ├── eh3dfile.rs                              .eh3d 项目：读入作业，图片存入自己的分支，过期时提示
│   ├── gap.rs                                   任意类型两个对象之间以及两个图层之间的精确间距
│   ├── gui.rs                                   窗口（egui，gui 特性）：绘制状态并传递用户的操作
│   ├── lang.rs                                  窗口的文字（八种语言）
│   ├── layers.rs                                图层堆栈：不透明度、顺序、警告和软件渲染图像
│   ├── lib.rs                                   库：每个命令所使用的部分
│   ├── main.rs                                  命令行
│   ├── measure.rs                               逻辑的一部分
│   ├── ruler.rs                                 标尺：吸附到顶点和焊盘中心，距离和角度
│   ├── scene.rs                                 逻辑的一部分
│   ├── settings.rs                              配置文件中的设置，每项都有范围
│   ├── shot.rs                                  窗口的截图模式（--shot）：无需屏幕即可读取和检查其参数
│   ├── svg.rs                                   逻辑的一部分
│   ├── viewport.rs                              图像的缩放和平移（纯数值）
│   ├── window.rs                                无需屏幕的窗口状态：层、参数、测量、检查、导出和状态
│   ├── repeat.rs                                步进重复的副本：在生成图形之前展开
│   └── compose.rs                               按顺序合成的图层：清除极性、块光圈、孔和宏
├── tests/
│   ├── fuzz.rs                                  固定种子的测试：损坏的文件、截断和异常数字
│   ├── golden.rs                                示例文件上各命令输出的测试，结果为手工算出
│   ├── viewer.rs                                库和命令行的测试
│   ├── window_cli.rs                            测试没有 gui 特性的构建仍然只是命令行
│   ├── gap.rs                                   间距测试：公式、接触、顺序和命令
│   ├── layers.rs                                堆栈测试：整体不透明度、顺序、限制和警告
│   ├── ruler.rs                                 标尺测试：吸附、容差、单位、角度和命令
│   ├── settings.rs                              配置文件测试：范围、行号、限制和损坏的副本
│   ├── reqs.rs                                  需求登记表的测试：每项都指明存在的测试和一致的状态
│   ├── project.rs                               项目测试：分支、过期、命令行和窗口
│   ├── step_repeat.rs                           步进重复测试：副本、上限和提示
│   └── compose.rs                               合成测试：切割、孔、块、宏和限制
├── examples/
│   ├── sample.gtl                               试用的示例
│   ├── sample.ncd                               试用的示例
│   └── gerberview.cfg                           带默认值的设置，可复制后修改
├── docs/
│   ├── architecture.json                        架构图数据
│   ├── NOT_YET.md                               本版本暂不包含的好想法及其原因和时机
│   ├── REQUIREMENTS.md                          需求登记表：每项的状态、证据和测试
│   ├── SCOPE.md                                 用途、不做什么以及永远不由它决定的事
│   ├── STATUS.md                                已有的、缺少的和仍未决定的
│   └── structure.json                           结构图数据
├── tools/                                       CI 和 README 检查及绘图工具
├── images/                                      横幅图以及架构和仓库结构图片
├── .github/                                     CI 与发布工作流、Issue 和 PR 模板
├── eh3d.project.json                            清单：版本、角色、成熟度和构建命令
├── Cargo.toml Cargo.lock                        工作区及其锁定的依赖
├── rust-toolchain.toml                          固定的 Rust 工具链
├── CHANGELOG.md                                 每个版本的变更
├── AGENTS.md                                    修改本仓库的人需要遵守的规则
├── SECURITY.md SUPPORT.md                       如何报告漏洞及在哪里提问
└── CONTRIBUTING.md CODE_OF_CONDUCT.md LICENSE   参与贡献、行为准则和许可证
```

## ⚙️ 配置

用户调整的值保存在由 `键 = 值` 行组成的配置文件中（`examples/gerberview.cfg` 列出每个键及其默认值和范围）：标尺的吸附容差、测量单位、图层的不透明度，以及图层数和比较对数的上限。它还包含步进重复副本的上限（`step_repeat_max_commands`）以及图层合成的设置（`compose_layers`、`compose_max_items`、`compose_max_cuts`）。命令 `render`、`info`、`measure`、`check`、`ruler` 和 `gap` 用 `--config 文件` 读取它；超出范围的值、未知的键或重复写的键都会报错并指出所在行。其余内容通过命令行参数给出（见接口），每个默认值都写在命令的帮助中（`eh3d-gerberview help`）。固定的限制是代码中的具名常量，并有测试覆盖。

## 🚀 快速开始

需要稳定版 Rust 工具链（1.89 或更新）。

```bash
cargo build --release
cargo test
cargo run --release -- info examples/sample.gtl examples/sample.ncd
cargo run --release --features gui   # the window
cargo run --release --features gui -- --shot screen.png examples/sample.gtl   # a picture of the window
```

要在不手动打开窗口的情况下截取窗口图像，请使用 `--shot FILE.png` 运行（还可用 `--size WxH`, `--theme forge|dark|light`, `--wait N`, `--lang CODE`, `--open FILE`, `--replace`）：它按该尺寸打开，保存 PNG，不保留任何设置并自动关闭（写入文件成功时退出码为 0，否则为 1，参数错误时为 2）。

## 🧪 测试

测试套件有 284 个测试（`cargo test`，CI 在 Windows 和 Linux 上运行）。它们检查正常情况、边界情况和损坏的输入：空文件、乱码和被截断的文件绝不会 panic。CI 还运行 `cargo fmt --check`、把警告当作错误的 `cargo clippy` 以及 `python -I tools/ci_validate.py`。

## 🏗️ 构建与发布

版本号位于 `Cargo.toml` 和 `eh3d.project.json`；每个版本在 [CHANGELOG.md](CHANGELOG.md) 中都有条目。`build.bat` / `build.sh` 构建程序，`test.bat` / `test.sh` 运行测试，`run.bat` / `run.sh` 用示例运行。版本发布在 GitHub 上。

### 下载

每个版本都提供带窗口的程序，适用于 Windows（64 位和 32 位）、Linux（64 位）和 macOS（Apple silicon 和 Intel），文件名为 `<名称>-<版本>-<系统>.zip`（Windows）或 `.tar.gz`，内含程序、许可证、自述文件、图标和示例。这些文件由 GitHub Actions 构建，列在 `SHA256SUMS` 中，并使用 EH3D 的密钥签名。要检查下载的文件，请将其哈希与旁边的 `.sha256` 文件比较（`sha256sum -c`），并用旁边的 `.sig` 文件检查签名（`ssh-keygen -Y verify`）。

## 📂 仓库结构

<p align="center">
  <img src="images/repository-structure.svg" alt="EH3D-GERBERVIEWER 的仓库结构" width="100%">
</p>

<details>
<summary>目录树的文本版</summary>

```text
EH3D-GERBERVIEWER/
├── src/
│   ├── align.rs                                 逻辑的一部分
│   ├── browse.rs                                打开文件窗口的文件列表
│   ├── cli_args.rs                              命令行参数：每个小工具中的同一个文件
│   ├── draw.rs                                  窗口绘制的内容：图形和区域的三角形
│   ├── eh3dfile.rs                              .eh3d 项目：读入作业，图片存入自己的分支，过期时提示
│   ├── gap.rs                                   任意类型两个对象之间以及两个图层之间的精确间距
│   ├── gui.rs                                   窗口（egui，gui 特性）：绘制状态并传递用户的操作
│   ├── lang.rs                                  窗口的文字（八种语言）
│   ├── layers.rs                                图层堆栈：不透明度、顺序、警告和软件渲染图像
│   ├── lib.rs                                   库：每个命令所使用的部分
│   ├── main.rs                                  命令行
│   ├── measure.rs                               逻辑的一部分
│   ├── ruler.rs                                 标尺：吸附到顶点和焊盘中心，距离和角度
│   ├── scene.rs                                 逻辑的一部分
│   ├── settings.rs                              配置文件中的设置，每项都有范围
│   ├── shot.rs                                  窗口的截图模式（--shot）：无需屏幕即可读取和检查其参数
│   ├── svg.rs                                   逻辑的一部分
│   ├── viewport.rs                              图像的缩放和平移（纯数值）
│   ├── window.rs                                无需屏幕的窗口状态：层、参数、测量、检查、导出和状态
│   ├── repeat.rs                                步进重复的副本：在生成图形之前展开
│   └── compose.rs                               按顺序合成的图层：清除极性、块光圈、孔和宏
├── tests/
│   ├── fuzz.rs                                  固定种子的测试：损坏的文件、截断和异常数字
│   ├── golden.rs                                示例文件上各命令输出的测试，结果为手工算出
│   ├── viewer.rs                                库和命令行的测试
│   ├── window_cli.rs                            测试没有 gui 特性的构建仍然只是命令行
│   ├── gap.rs                                   间距测试：公式、接触、顺序和命令
│   ├── layers.rs                                堆栈测试：整体不透明度、顺序、限制和警告
│   ├── ruler.rs                                 标尺测试：吸附、容差、单位、角度和命令
│   ├── settings.rs                              配置文件测试：范围、行号、限制和损坏的副本
│   ├── reqs.rs                                  需求登记表的测试：每项都指明存在的测试和一致的状态
│   ├── project.rs                               项目测试：分支、过期、命令行和窗口
│   ├── step_repeat.rs                           步进重复测试：副本、上限和提示
│   └── compose.rs                               合成测试：切割、孔、块、宏和限制
├── examples/
│   ├── sample.gtl                               试用的示例
│   ├── sample.ncd                               试用的示例
│   └── gerberview.cfg                           带默认值的设置，可复制后修改
├── docs/
│   ├── architecture.json                        架构图数据
│   ├── NOT_YET.md                               本版本暂不包含的好想法及其原因和时机
│   ├── REQUIREMENTS.md                          需求登记表：每项的状态、证据和测试
│   ├── SCOPE.md                                 用途、不做什么以及永远不由它决定的事
│   ├── STATUS.md                                已有的、缺少的和仍未决定的
│   └── structure.json                           结构图数据
├── tools/                                       CI 和 README 检查及绘图工具
├── images/                                      横幅图以及架构和仓库结构图片
├── .github/                                     CI 与发布工作流、Issue 和 PR 模板
├── eh3d.project.json                            清单：版本、角色、成熟度和构建命令
├── Cargo.toml Cargo.lock                        工作区及其锁定的依赖
├── rust-toolchain.toml                          固定的 Rust 工具链
├── CHANGELOG.md                                 每个版本的变更
├── AGENTS.md                                    修改本仓库的人需要遵守的规则
├── SECURITY.md SUPPORT.md                       如何报告漏洞及在哪里提问
└── CONTRIBUTING.md CODE_OF_CONDUCT.md LICENSE   参与贡献、行为准则和许可证
```

</details>

## 🗺️ 路线图与已知限制

**目前已知的限制**

* 窗口尚未在屏幕上看过。
* 没有在机器上试过，也没有用大量真实文件验证过，也没有独立审查。
* 单个层内的最小间距（`measure` 命令和窗口中测量该层的按钮）只比较圆形焊盘和走线；矩形焊盘和区域由 `gap` 命令在两个层之间比较。
* 窗口把同一层中重叠的图形逐个叠加绘制，因此重叠处的不透明度会累加。

**下一步**

* 在屏幕上查看窗口并完善它：检查测量后标出的焊盘和走线是否正确。
* 把每一层连同其不透明度作为整体绘制，使同一层的图形重叠处不再累加不透明度。
* 用真实文件和套件的其他程序进行试用。

## 🌍 语言

README 和文本提供英语、西班牙语、法语、意大利语、德语、汉语、日语和欧洲葡萄牙语版本。

## 🔗 相关项目

* [EH3D-CORE-LIBS](https://github.com/JuanenRac/EH3D-CORE-LIBS): Gerber、Excellon 和 G 代码的读取器
* [EH3D-COMMON](https://github.com/JuanenRac/EH3D-COMMON): 项目容器和套件共用类型
* [EH3D-SUITE-LAUNCHER](https://github.com/JuanenRac/EH3D-SUITE-LAUNCHER): 查找并启动套件程序的中心
* [EH3D-ISOCAM](https://github.com/JuanenRac/EH3D-ISOCAM): 铜箔隔离铣削
* [EH3D-STENCILCAM](https://github.com/JuanenRac/EH3D-STENCILCAM): 锡膏钢网

## 📚 文档

* [更新日志](CHANGELOG.md)
* [范围](docs/SCOPE.md)： 程序的用途、不做什么，以及永远不由它决定的事。
* [需求](docs/REQUIREMENTS.md)： 功能登记表、每项的状态以及证明它的测试。
* [状态](docs/STATUS.md)： 已有的、缺少的和仍未决定的。
* [暂不包含](docs/NOT_YET.md)： 本版本暂不包含的好想法。
* [修改仓库的规则](AGENTS.md)： 修改本仓库的人需要遵守的规则。
* [架构与结构数据](docs/architecture.json)：绘制两张图所用的数据。

## 🤝 参与贡献与社区

* 提交拉取请求前请运行 `cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`、`cargo test` 和 `python -I tools/ci_validate.py`：必须全部通过。见 [CONTRIBUTING.md](CONTRIBUTING.md) 和[行为准则](CODE_OF_CONDUCT.md)。
* README 有八种语言：修改文字要在八个文件中同时进行，两张图由 `tools/make_architecture.py` 和 `tools/make_structure.py` 根据 `docs/architecture.json` 和 `docs/structure.json` 绘制。
* 请私下报告漏洞：[SECURITY.md](SECURITY.md)。问题、想法和报告：electrohobby3d@gmail.com（[SUPPORT.md](SUPPORT.md)）。

## 👤 作者

**JuanenRac (Electro Hobby 3D)** · electrohobby3d@gmail.com

## 📜 许可证

软件：GPL-3.0-or-later。见 [LICENSE](LICENSE)。套件的硬件设计使用 CERN OHL-S。
