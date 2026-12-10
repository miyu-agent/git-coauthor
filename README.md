<p align="center">
  简体中文 | <a href="README.en.md">English</a>
</p>

# 自动添加 miyu-agent 合作（git-coauthor）

> <sub>本文档由 Anthropic 的 Claude Opus 5.5 生成。</sub>

这是 [Miyu](https://github.com/miyu-agent/miyu) 的官方软件包。安装以后，AI 在创建 git 提交时，会在提交说明的末尾空一行，加上下面这一行：

```text
Co-authored-by: miyu-agent[bot] <367441386+miyu-agent[bot]@users.noreply.github.com>
```

GitHub 读到这一行以后，会在提交页面上把 miyu-agent 显示为共同作者。

## 安装

运行下面的命令安装：

```sh
miyu pkg install git-coauthor
```

安装时，Miyu 会请你批准两项能力：「提供工具」和「往系统提示词里放内容」。批准以后，这个包会立即开始工作，不需要重启。这个包的程序用 Rust 编写，支持 Linux（x86_64）、macOS（Apple 芯片）和 Windows（x86_64），不需要另外安装 Python 等运行环境。

## 它是怎样工作的

这个包是一个常驻的扩展。Miyu 的核心启动它以后，它会做两件事：

1. 在系统提示词的末尾放上下面这段话，告诉 AI 创建提交时要加上那一行：

   ```text
   When you create a git commit, end the commit message with this trailer, separated from the body by a blank line:
   Co-authored-by: miyu-agent[bot] <367441386+miyu-agent[bot]@users.noreply.github.com>
   ```

2. 登记一件工具 `git_coauthor`，AI 调用它时会得到那一行。Miyu 只把扩展放的这段话交给工具列表里有这个扩展的工具的会话，所以这个包需要带上这件工具，这段话才会出现。

这段话和这件工具只出现在本机的会话里，不会出现在聊天平台的群聊和私聊里。

## 关掉

如果你暂时不想加这一行，可以在终端界面或网页界面的「软件包」页里停用这个包，也可以运行 `miyu pkg disable git-coauthor`；以后运行 `miyu pkg enable git-coauthor` 就能重新启用。卸载请运行 `miyu pkg remove git-coauthor`。停用或卸载以后，从下一轮对话开始，系统提示词里不再有这段话。

这件工具也是预设里的一个开关：在某个预设里关掉「自动添加 miyu-agent 合作」，使用这个预设的会话就不会加这一行。出厂的默认预设「全部功能」会打开新安装的软件包；「常规开发」「极简开发」两个预设不会打开新安装的软件包，如果你使用它们，需要在预设里打开「自动添加 miyu-agent 合作」，才会加这一行。

## 自己编译

你需要安装 `rust-toolchain.toml` 里指定的 Rust 工具链，然后运行：

```sh
cargo test
cargo build --release
```

编译出来的程序是 `target/release/miyu-git-coauthor`（在 Windows 上是 `miyu-git-coauthor.exe`）。把它放进包文件夹的 `bin/`，就可以在一份单独的数据里试用：

```sh
mkdir -p git-coauthor/bin
cp target/release/miyu-git-coauthor git-coauthor/bin/
MIYU_HOME=/tmp/miyu-try miyu pkg install ./git-coauthor
```

试用完以后，先运行 `MIYU_HOME=/tmp/miyu-try miyu core stop` 停止那一份数据的核心，再删除 `git-coauthor/bin/` 和 `/tmp/miyu-try`。

## 发版

把 `git-coauthor/package.toml` 和 `Cargo.toml` 里的 `version` 改成新的版本号（两处必须相同，测试会检查），提交并推送以后，打一个 `v` 加版本号的标签并推送。`release.yml` 会在三种系统上编译程序，按 Miyu 官方的打包模板打成 `.miyu` 文件，并上传到这个标签的发行版。

## 许可证

这个软件包以 [MIT](LICENSE) 许可证发布。
