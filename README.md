# NotepadX

NotepadX 是一个使用 **Rust + eframe/egui 0.29** 编写的桌面文本编辑器，界面与交互参照经典 Notepad++ 工作区设计，所有界面元素（菜单、工具栏、标签栏、编辑区、弹窗、文件对话框与侧边面板）均由 egui 绘制，不依赖系统原生对话框。

![main](shots/release_main.png)

## 功能概览

### 文件与工作区
- 新建、打开、保存、另存为、另存副本、全部保存、关闭、重新载入、最近文件、恢复最近关闭的文件（Ctrl+Shift+T）
- 关闭多个文档（除当前 / 除已固定 / 左侧 / 右侧 / 未修改）
- 重命名、移到回收站、用默认程序/浏览器打开、在 cmd 中打开、加载/保存会话
- 打印（交给 Windows 默认打印机）
- 设置持久化：主题、字号、Tab 宽、大文件限制、换行/空白显示、最近文件、日期格式等保存在 `%APPDATA%\NotepadX\config.ini`

### 编辑
- 撤销/重做、剪切/复制/粘贴、全选、首尾选择
- 行缩进/取消缩进、单行注释/取消注释（Ctrl+K / Ctrl+Shift+K）、块注释切换与取消注释
- 大小写转换（大写/小写/首字母/句首/反转/随机）、排序（字典、忽略大小写、整数、小数、长度、随机）、去重、空行、反转行、合并/拆分行、行移动/复制/删除
- 首尾去空白、空白转空格、Tab 与空格互转、EOL 转换（CRLF/LF/CR）
- 插入日期时间（短/长/自定义格式）
- 复制当前路径/文件名/目录、复制所有文件名/路径
- 只读控制（当前/全部/取消/Windows 只读属性）
- 自动完成：单词补全、函数补全、路径补全、函数参数提示
- 多选编辑（Multi-select All / Next / Skip / Undo）与列编辑（Column Mode、Alt+拖动列选、Column Editor 文本/编号插入）
- 代码折叠（括号/缩进折叠、Fold All、Unfold All、按层级折叠/展开、Hide Lines）

### 查找与替换
- 查找/替换（普通、扩展 `\n` 等、正则表达式、匹配大小写、全词、循环、选区）
- 在文件中查找、查找全部到新文档、搜索结果面板（F7，F4 / Shift+F4 跳转）
- 增量查找（Ctrl+Alt+I）、Volatile 查找（Ctrl+Alt+F3）
- 标记（Ctrl+M）与 5 种样式 + Find Mark 高亮、样式跳转与复制、变更历史、括号内全选、书签与书签行操作

### 视图与面板
- 置顶、全屏、空白/EOL 显示、缩进参考线、缩放、自动换行
- 分屏视图（Move/Clone to Other View、Focus on Another View、同步滚动）与新建实例打开
- 侧边面板：Folder as Workspace、Document List、Document Map、Character Panel、Clipboard History、Function List、Search Results
- Post-It（F12 置顶）、Distraction Free Mode、Monitoring（tail -f 自动重载）
- 标签页切换/移动（Ctrl+PgUp/PgDn、Ctrl+Num1-9）与标签着色

### 编码与语言
- 基础编码：ANSI、UTF-8、UTF-8-BOM、UTF-16 LE/BE 及互转
- Character sets：46 种代码页（Windows-125x、ISO-8859-x、OEM、KOI8、Big5、GB2312、Shift-JIS、EUC-KR、TIS-620 等）
- 语法高亮 45 种语言（C/C++/C#/Java/JS/TS/JSON/Go/Lua/Markdown/PHP/Python/Ruby/Rust/SQL/YAML/Bash/Batch/INI/Perl/Makefile/HTML/XML/CSS，以及 PowerShell、R、Haskell、D、Fortran、COBOL、LaTeX、Diff、CMake、CoffeeScript、GDScript、TOML、Properties、Visual Basic、TCL、Scheme、VHDL、Verilog、Registry、LISP）

### 工具与宏
- MD5 / SHA-1 / SHA-256 / SHA-512：对当前文档、文件或选区生成摘要
- 宏录制/播放/多次运行/保存/删除
- Run...（F5）运行外部命令
- 原生 About、Debug Info、Command Line Arguments、Summary 对话框

## 构建与运行

需要 Rust（stable）。在 Windows 上默认即可构建：

```bash
cd app
cargo build --release
./target/release/notepadx.exe
```

或直接在当前仓库根目录（与 `Cargo.toml` 同级）：

```bash
cargo build --release
cargo test
```

命令行参数：

```
notepadx [files...]                      打开文件
notepadx --screenshot <out.png> [files...]  离屏渲染窗口并保存 PNG 后退出
notepadx --help                          显示帮助
```

> 说明：原工作区中的 `.cargo/config.toml` 包含本机工具链的绝对链接器路径，未纳入仓库；`rust-toolchain.toml` 指定了 `stable-x86_64-pc-windows-gnu` 工具链，如在其它平台构建请按本机环境调整。

## 打包与安装

`scripts/` 目录提供打包与安装脚本，以下命令均在仓库根目录（即 `app/`，与 `Cargo.toml` 同级）执行。

### 方式一：便携 ZIP + PowerShell 安装脚本（无需额外工具）

```powershell
powershell -ExecutionPolicy Bypass -File .\scripts\package.ps1
```

脚本会自动运行 `cargo test` 与 `cargo build --release`（均带 `--locked`），然后生成：

- `dist/NotepadX-1.0.0-win64.zip`：便携包，内含 `notepadx.exe`、`install.ps1`、`uninstall.ps1`、`README.md`、`LICENSE`、`samples/`、`version.txt`
- `dist/SHA256SUMS.txt`：产物 SHA-256 校验值

解压 ZIP 后运行安装脚本（按当前用户安装，无需管理员权限）：

```powershell
cd NotepadX-1.0.0-win64
powershell -ExecutionPolicy Bypass -File .\install.ps1
```

默认安装到 `%LOCALAPPDATA%\Programs\NotepadX`，创建开始菜单快捷方式，注册“Win+R → notepadx”与“打开方式”，并在“设置 → 应用”中注册卸载项（卸载程序为安装目录下的 `uninstall.ps1`）。常用参数：

| 参数 | 作用 |
| --- | --- |
| `-DesktopShortcut` | 创建桌面快捷方式 |
| `-AddToPath` | 将安装目录加入当前用户 PATH |
| `-ContextMenu` | 在文件右键菜单添加 “Open with NotepadX” |
| `-InstallDir <目录>` | 自定义安装目录 |
| `-Force` | 安装/卸载前强制关闭正在运行的 NotepadX |
| `-NoLaunch` | 安装完成后不自动启动 |
| `-NoPause` | 结束时不等待按回车（便于脚本或自动化调用） |

卸载：在“设置 → 应用 → 已安装的应用”中卸载，或运行安装目录下的 `uninstall.ps1`（加 `-Quiet` 可在脚本中静默卸载；加 `-PurgeConfig` 会同时删除 `%APPDATA%\NotepadX` 下的用户设置，默认保留）。

### 方式二：标准 Windows 安装向导（Inno Setup，可选）

安装 [Inno Setup](https://jrsoftware.org/isdl.php) 6 或 7（提供 `ISCC.exe`，可在 PATH 中或默认安装目录）后运行：

```powershell
powershell -ExecutionPolicy Bypass -File .\scripts\package.ps1 -Setup
```

除 ZIP 外还会生成 `dist\NotepadX-Setup-1.0.0-win64.exe`：标准安装向导，可选择桌面快捷方式、右键菜单、“打开方式”注册，并在“设置 → 应用”注册由 Inno Setup 管理的卸载程序；安装范围支持当前用户或所有用户。脚本会自动搜索 `ISCC.exe`，也可用 `-IsccPath <路径>` 显式指定。

`package.ps1` 其它参数：`-SkipTests` 跳过测试、`-SkipBuild` 复用已有 `target\release\notepadx.exe`、`-NoZip` 不生成 ZIP、`-OutputDir <目录>` 指定输出目录（默认 `dist\`）、`-Version <x.y.z>` 覆盖版本号（默认读取 `Cargo.toml`）。

> 说明：发布版 `notepadx.exe` 已静态链接 GNU 运行时，单文件即可运行；`target/`、`dist/` 均不纳入 Git。脚本内提示文字为英文，以避免 Windows PowerShell 5.1 的编码问题。

## 目录结构

```
Cargo.toml / Cargo.lock
src/
  main.rs        程序入口与命令行参数
  app.rs         应用状态、动作分发、对话框、设置持久化
  editor.rs      编辑器绘制、输入、选择、折叠、列/多选交互
  doc.rs         文档模型、行索引、撤销重做、编码、查找样式、折叠
  chrome.rs      菜单栏、工具栏、标签栏、状态栏、菜单命令状态
  menus.rs       来自原版资源重建的完整菜单树
  filedlg.rs     纯 egui 文件对话框（打开/保存/覆盖确认/目录与程序选择）
  dlg.rs         对话框控件绘制辅助
  panels.rs      侧边面板与增量查找栏
  search.rs      搜索（普通/扩展/正则）与替换
  lang.rs        语言定义、分词器、配色
  keywords.rs    各语言关键字表
  hashes.rs      MD5/SHA-1/SHA-256/SHA-512 实现
  charsets.rs    Windows 代码页编解码
scripts/         打包与安装脚本
  package.ps1      测试 + 发布构建 + 生成 ZIP / Inno Setup 安装包
  install.ps1      按当前用户安装（快捷方式、PATH、右键菜单、卸载项）
  uninstall.ps1    卸载脚本（由安装脚本复制到安装目录）
  installer/NotepadX.iss  Inno Setup 安装向导脚本（可选）
samples/         示例文件
shots/           界面截图（菜单、对话框、面板等）
MECHANICS.md     原版行为核对与实现说明
mechanics.json   机制核对表
```

## 测试

```bash
cargo test
```

包含文档模型、编码/字符集、哈希测试向量、搜索、文件对话框、菜单交互（无窗口 egui 测试）、函数列表、折叠、列编辑与多选等测试。

## 说明与限制

- 本项目为独立重写的编辑器，与原版 Notepad++ 无代码关联；界面布局、菜单名称与快捷键尽量对齐原版。
- 尚未实现、菜单中保持置灰的项：文本方向 RTL/LTR、Paste/Copy Special（HTML/RTF/二进制剪贴板）、插件系统、UDL 自定义语言编辑器、Shortcut Mapper、Edit Popup ContextMenu、Find characters in range、Find on Internet，以及其余约 50 种语言高亮。
- 部分功能为近似实现：Clone to Other View 使用独立缓冲区副本；列选区按字节列计算且拖动不自动滚屏；Monitoring 仅监视当前未修改文档；打印通过系统 `notepad /p` 完成。
- 详细的原版函数地址、证据编号与行为规则见 `MECHANICS.md`。

## License

MIT（见 LICENSE）。
