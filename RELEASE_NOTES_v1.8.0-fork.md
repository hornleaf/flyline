# Flyline v1.8.0-fork 发行说明

本仓库是 [HalFrgrd/flyline](https://github.com/HalFrgrd/flyline) 的 fork，在中文界面、宽字符渲染、退格性能与卸载稳定性方面做了增强。

本次发行把基底从上游 v1.5.0 一次性跟到 **v1.8.0**，并修掉了自 `v1.5.0-fork` 以来一直存在的**两个卸载段错误/功能失效**。

---

## ⚠️ 强烈建议升级

如果你在用 `v1.5.0-fork`，这次修复了两个会导致 **bash 直接崩溃（SIGSEGV）或 readline 失效**的问题：

| 问题 | 症状 | 触发方式 |
|---|---|---|
| readline 未恢复 | shell 还活着、命令能跑，但**提示符和行编辑没了**，只能 `Ctrl+D` 退出 | 从 `eval` / `source` / 命令替换里执行 `enable -d flyline` |
| SIGSEGV 崩溃 | bash **直接段错误退出**（退出码 11） | `echo "enable -d flyline" > flyline.test` 后 `. flyline.test`（相对路径 source） |

两者都只发生在卸载路径上，日常输入不受影响，因此可能一直没被注意到。

---

## 新增

- **中文界面（i18n）**：教程、CLI 帮助、右键菜单、补全项描述、快捷键动作描述均支持中文
  - 语言优先级：`FLYLINE_LANG` > `LC_ALL` > `LC_MESSAGES` > `LANG`
  - CLI 帮助在运行时重建 clap 命令树后再输出，因此 `--help` 也是中文
- **`--no-custom-cursor`**：关闭 flyline 自定义光标，把光标渲染完全交给终端（等价于 `flyline set-cursor --backend terminal`）
- **`FLYLINE_CURSOR_BACKEND` 环境变量**：无需改配置即可全局切换光标后端，取值 `terminal` / `flyline`（也接受 `native`/`custom`/`on`/`off`/`1`/`0`）
- **宽字符渲染修复**：中文与 emoji 在补全列表、右键菜单、教程界面中不再错位或溢出

---

## 修复

- **卸载路径加固（`enable -d flyline`）**，覆盖顶层、`eval`、`source`、命令替换、函数内嵌套、`runBashCommand` 键绑定等全部场景：
  1. **恢复原始输入流回调**，而不是重建 stdin 流。推迟卸载发生在 bash 仍在展开嵌套输入源（如 `eval` 的字符串流）时，此时重建 `bash_input` 会让 bash 与自己的解析器状态脱节 —— 命令能跑但 readline 再也回不来。
  2. **不再改写保存的流栈**。bash 的 `pop_stream()` 会把保存的 `bash_input` 原样拷回，之前把栈节点的 getter 清成 `None`，导致 bash 回到顶层后拿空 getter 读输入 → 段错误。加载时 bash 自己压入的 readline 流本来就完好，无需干预。
- **i18n 语言不再被进程级缓存**：`current_language()` 改为每次调用重新探测，载入 flyline 之后再改 `FLYLINE_LANG` / `LANG` 立即生效（此前必须新开 shell）
- **右键菜单跟随 `flyline mouse --mode`**：`disabled` 时 flyline 不请求鼠标捕获，右键事件交还终端处理
- **长按退格卡顿**：限制对 Bash `type` 的查询频率并跳过超长命令词，改善 PATH 较慢（如 WSL）环境下的退格响应

---

## 上游同步（v1.5.0 → v1.8.0，99 个提交）

- 新增 Bash `extglob`、字符类与通配符的补全预览
- 新增 JSONL 历史后端，支持跨会话同步与富元数据；`Alt+↑` / `Alt+↓` 浏览当前会话历史；右键可查看历史条目详情
- 环境变量自动建议（命令位置，如输入 `DEBUG=` 提示 `DEBUG=1 my_prog.sh`）
- 花括号 `{}` 自动配对与删除
- 无参数运行子命令时显示格式化帮助，而非静默退出
- 调整终端 raw 模式前先排空待处理事件，避免泄漏 escape 码
- 词法分析器并入 flyline；工作区拆分为 `crates/flybuffer` + `crates/flycontent`；bash FFI 从 `lib.rs` 拆到 `src/bash_builtin.rs` 与 `src/shell/`
- 移除内嵌的 ratatui 副本，改回 git 依赖。经逐文件比对确认，原先内嵌的副本只是上游 `inline_viewport_improvments` 分支的一个旧快照（`ratatui-core/src/buffer/buffer.rs` 完全一致），宽字符逻辑本就是上游的；跟随 git 依赖后反而拿到了上游后续的更多修复

---

## 下载

本页每个 `libflyline-v1.8.0-fork-<target>.tar.gz` 对应一个架构，均附 `.sha256` 校验文件。

| 目标 | 架构 | 适用场景 |
|---|---|---|
| `x86_64-unknown-linux-gnu` | x86-64 | 绝大多数 x86_64 Linux 发行版 |
| `x86_64-unknown-linux-musl` | x86-64 | musl 发行版（Alpine 等） |
| `aarch64-unknown-linux-musl` | ARM64 | ARM64 服务器 / 容器 |
| `armv7-unknown-linux-gnueabihf` | ARMv7 | 树莓派等 32 位 ARM |
| `i686-unknown-linux-gnu` | i386 | 32 位 x86 |
| `riscv64gc-unknown-linux-gnu` | RISC-V 64 | RISC-V 平台 |
| `powerpc64le-unknown-linux-gnu` | PowerPC64 LE | ppc64le 平台 |
| `x86_64-unknown-linux-gnu_pre_bash_4_4` | x86-64 | **Bash < 4.4**（如 CentOS 7 的 Bash 4.2） |

> **未包含 macOS**（`x86_64-apple-darwin` / `aarch64-apple-darwin`）：需要 macOS runner 与 Apple SDK，无法在 Linux 上交叉编译。有需要请在 GitHub Actions 的 `macos-latest` 上构建。

### 安装

```bash
tar xzf libflyline-v1.8.0-fork-x86_64-unknown-linux-gnu.tar.gz
enable -f ./libflyline.so.1.8.0 flyline
```

把 `enable` 那行写进 `~/.bashrc` 即可持久化；建议随后运行 `flyline run-tutorial` 完成首次配置。
若把库装到 `BASH_LOADABLES_PATH` 覆盖的目录（如 `/usr/local/lib/bash`），可直接 `enable flyline`。

### 校验

```bash
sha256sum -c libflyline-v1.8.0-fork-x86_64-unknown-linux-gnu.tar.gz.sha256
```

---

## 说明

- **Bash 版本**：`x86_64-unknown-linux-gnu_pre_bash_4_4` 专为 Bash < 4.4 构建；该变体不包含卸载功能（受 `pre_bash_4_4` 特性条件编译），因此也不受上述卸载修复影响。
- **兼容性**：配置与既有用法保持不变，`v1.5.0-fork` 上升级只需替换 `.so` 后重新 `enable`。

---

## 构建与验证

全部产物由 `cross`（Docker）交叉编译，使用与 CI 一致的 release profile（`lto = true`、`panic = "unwind"`、`overflow-checks = true`）。

- `cargo fmt --all -- --check`、`cargo clippy --workspace --all-features`、`cargo doc` 干净
- `cargo test --lib`：**862 通过**。另有 3 个与文件系统/git 布局相关的失败，在**未经修改的上游 master** 上同样失败（环境性，非本次改动引入）
- 在真实 bash 5.3 PTY 中实测：中文界面、卸载与重载全流程、以及上面表格里的两个崩溃/失效场景均已修复
- 产物逐个校验：ELF 架构正确；bash 符号（`with_input_from_stdin`、`bash_input`、`stream_list`）保持 `UND` 未定义，由宿主 bash 在加载时解析（loadable builtin 的正常机制）；musl 产物按项目约定为**动态**链接，不会破坏加载

---

## 致谢

- 上游项目 [HalFrgrd/flyline](https://github.com/HalFrgrd/flyline) 及其维护者
- [ratatui](https://github.com/ratatui/ratatui) 终端 UI 框架
- [termina](https://github.com/HalFrgrd/termina)、[flycomp](https://github.com/HalFrgrd/flycomp)、[flash](https://github.com/HalFrgrd/flash)、[skim](https://github.com/lotabout/skim) 等生态项目

本项目为多重许可：源代码以 [MIT License](LICENSE-MIT) 授权；由于该内建动态加载并链接 GNU Bash（GPLv3）符号，分发的编译产物受 [GNU General Public License v3](LICENSE-GPLv3) 约束。
