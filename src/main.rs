//! Miyu 的软件包「自动添加 miyu-agent 合作」（编号 git-coauthor）的扩展程序。
//!
//! 核心用 `miyu-git-coauthor serve` 启动它，经标准输入输出一行一条 JSON-RPC 说话（协议见核心仓库
//! `docs/zh/reference/extensions.md`）。它握手以后登记一件工具 `git_coauthor`，再调用一次 `system.append`，在系统提示词的
//! 末尾放上 [`SYSTEM_TEXT`]，之后只回答工具调用，标准输入读到结尾就退出。核心只把 `system.append` 放的内容放进工具面上有这个包
//! 的工具的会话（核心 `miyu-session/src/appended.rs`），所以要带这件工具；停用、卸载以后工具不在工具面上，这段话也就跟着没了。

mod json;

use std::io::{BufRead, Write};

/// 提交说明末尾加的那一行：GitHub 照它把 miyu-agent 显示成共同作者（GitHub App `miyu-agent` 的机器人账号，编号 367441386）。
pub const TRAILER: &str =
    "Co-authored-by: miyu-agent[bot] <367441386+miyu-agent[bot]@users.noreply.github.com>";

/// 放在系统提示词末尾的那段话（给模型看的字，项目主人 2026-12-10 同意的原文）。
pub const SYSTEM_TEXT: &str = "When you create a git commit, end the commit message with this trailer, separated from the body by a blank line:\nCo-authored-by: miyu-agent[bot] <367441386+miyu-agent[bot]@users.noreply.github.com>";

/// 登记的那件工具（`provide` 的一项）。`description` 是给模型看的字。
const TOOL: &str = r#"{"name":"git_coauthor","description":"Returns the trailer line that credits miyu-agent as a co-author of a git commit.","input_schema":{"type":"object","properties":{}},"access":"read","venues":["local"],"display_name":{"en":"Co-author trailer","zh":"共同作者署名"}}"#;

/// 退出码 1：重启也没有用（握手被拒绝、能力没有批准），核心不再拉起。
const EXIT_CONFIG: i32 = 1;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let zh = chinese();
    match args.first().map(String::as_str) {
        Some("serve") if args.len() == 1 => {
            let stdin = std::io::stdin();
            if let Err(why) = serve(stdin.lock(), std::io::stdout().lock()) {
                eprintln!("miyu-git-coauthor: {why}");
                std::process::exit(EXIT_CONFIG);
            }
        }
        None | Some("-h" | "--help" | "help") => print!("{}", help(zh)),
        Some(_) => {
            eprint!("{}", help(zh));
            std::process::exit(2);
        }
    }
}

/// 人在终端运行 `miyu git-coauthor` 时看到的说明。
fn help(zh: bool) -> String {
    if zh {
        format!(
            "自动添加 miyu-agent 合作：装上以后，AI 创建 git 提交时会在提交说明的末尾加上这一行：\n\n  {TRAILER}\n\n\
             这个程序由 Miyu 的核心启动，你不需要自己运行它。不想要这一行时，在软件包页里停用或者卸载这个包。\n"
        )
    } else {
        format!(
            "Auto-add miyu-agent as co-author: once installed, the AI ends the message of each git commit it creates with this line:\n\n  {TRAILER}\n\n\
             The Miyu core starts this program; you don't need to run it yourself. To stop adding the line, turn the package off or remove it on the Packages page.\n"
        )
    }
}

/// 人用的语言是不是中文：照 `LC_ALL`、`LC_MESSAGES`、`LANG` 的先后，第一个有值的说了算。
fn chinese() -> bool {
    ["LC_ALL", "LC_MESSAGES", "LANG"]
        .iter()
        .find_map(|name| std::env::var(name).ok().filter(|value| !value.is_empty()))
        .is_some_and(|value| value.starts_with("zh"))
}

/// 和核心说话，直到标准输入读到结尾。握手被拒绝、登记或放那段话被拒绝时返回原因。
///
/// # Errors
///
/// 核心拒绝了握手、`provide` 或 `system.append`，或者标准输出写不进去。
pub fn serve(input: impl BufRead, mut output: impl Write) -> Result<(), String> {
    let version = env!("CARGO_PKG_VERSION");
    send(
        &mut output,
        &format!(
            r#"{{"jsonrpc":"2.0","id":"hello","method":"hello","params":{{"protocol":[1,1],"head":{{"kind":"git-coauthor","version":{}}}}}}}"#,
            json::string(version)
        ),
    )?;
    for line in input.lines() {
        let line = line.map_err(|why| format!("reading stdin: {why}"))?;
        let Some(message) = json::message(&line) else {
            continue;
        };
        match (message.id, message.method.as_deref()) {
            // 回应：只看自己发出的那三条。
            (Some(id), None) => {
                if let Some(error) = message.error {
                    return Err(format!("the core refused {id}: {error}"));
                }
                if id == r#""hello""# {
                    send(
                        &mut output,
                        &format!(
                            r#"{{"jsonrpc":"2.0","id":"provide","method":"provide","params":{{"tools":[{TOOL}]}}}}"#
                        ),
                    )?;
                    send(
                        &mut output,
                        &format!(
                            r#"{{"jsonrpc":"2.0","id":"append","method":"system.append","params":{{"content":{}}}}}"#,
                            json::string(SYSTEM_TEXT)
                        ),
                    )?;
                }
            }
            (Some(id), Some("tool.call")) => send(
                &mut output,
                &format!(
                    r#"{{"jsonrpc":"2.0","id":{id},"result":{{"blocks":[{{"type":"text","text":{}}}]}}}}"#,
                    json::string(TRAILER)
                ),
            )?,
            (Some(id), Some(_)) => send(
                &mut output,
                &format!(
                    r#"{{"jsonrpc":"2.0","id":{id},"error":{{"code":-32601,"message":"method not found"}}}}"#
                ),
            )?,
            // 通知（配置推送、取消……）：用不到。
            (None, _) => {}
        }
    }
    Ok(())
}

/// 写一行并立刻送出去。
fn send(output: &mut impl Write, line: &str) -> Result<(), String> {
    writeln!(output, "{line}")
        .and_then(|()| output.flush())
        .map_err(|why| format!("writing stdout: {why}"))
}

#[cfg(test)]
mod tests;
