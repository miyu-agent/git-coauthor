use super::*;

fn run(input: &str) -> (Result<(), String>, Vec<String>) {
    let mut output = Vec::new();
    let result = serve(input.as_bytes(), &mut output);
    let text = String::from_utf8(output).expect("utf-8");
    (result, text.lines().map(str::to_string).collect())
}

#[test]
fn says_hello_then_provides_and_appends_once() {
    let input = [
        r#"{"jsonrpc":"2.0","id":"hello","result":{"protocol":1,"config":{},"language":"zh"}}"#,
        r#"{"jsonrpc":"2.0","id":"provide","result":{"tools":1}}"#,
        r#"{"jsonrpc":"2.0","id":"append","result":{}}"#,
        r#"{"jsonrpc":"2.0","method":"extension.config","params":{"keys":{}}}"#,
        r#"{"jsonrpc":"2.0","id":7,"method":"tool.call","params":{"session":"s","call_id":"c","tool":"git_coauthor","args":{}}}"#,
        r#"{"jsonrpc":"2.0","id":"m1","method":"method.call","params":{"method":"x"}}"#,
        "not json",
    ]
    .join("\n");
    let (result, lines) = run(&input);
    assert_eq!(result, Ok(()));
    assert_eq!(lines.len(), 5, "{lines:#?}");
    assert_eq!(
        lines[0],
        format!(
            r#"{{"jsonrpc":"2.0","id":"hello","method":"hello","params":{{"protocol":[1,1],"head":{{"kind":"git-coauthor","version":"{}"}}}}}}"#,
            env!("CARGO_PKG_VERSION")
        )
    );
    assert!(lines[1].starts_with(r#"{"jsonrpc":"2.0","id":"provide","method":"provide","params":{"tools":[{"name":"git_coauthor","#));
    assert_eq!(
        lines[2],
        r#"{"jsonrpc":"2.0","id":"append","method":"system.append","params":{"content":"When you create a git commit, end the commit message with this trailer, separated from the body by a blank line:\nCo-authored-by: miyu-agent[bot] <367441386+miyu-agent[bot]@users.noreply.github.com>"}}"#
    );
    assert_eq!(
        lines[3],
        r#"{"jsonrpc":"2.0","id":7,"result":{"blocks":[{"type":"text","text":"Co-authored-by: miyu-agent[bot] <367441386+miyu-agent[bot]@users.noreply.github.com>"}]}}"#
    );
    assert_eq!(
        lines[4],
        r#"{"jsonrpc":"2.0","id":"m1","error":{"code":-32601,"message":"method not found"}}"#
    );
}

#[test]
fn every_line_sent_is_one_json_object() {
    let (_, lines) = run(r#"{"jsonrpc":"2.0","id":"hello","result":{}}"#);
    assert_eq!(lines.len(), 3);
    for line in &lines {
        assert!(json::message(line).is_some(), "{line}");
    }
    assert!(json::message(TOOL).is_some());
}

#[test]
fn a_refused_handshake_or_append_stops_for_good() {
    let (result, lines) =
        run(r#"{"jsonrpc":"2.0","id":"hello","error":{"code":-32000,"message":"bad hello"}}"#);
    assert!(result.expect_err("refused").contains("bad hello"));
    assert_eq!(lines.len(), 1);
    let input = [
        r#"{"jsonrpc":"2.0","id":"hello","result":{}}"#,
        r#"{"jsonrpc":"2.0","id":"append","error":{"code":-32000,"message":"x","data":{"reason":"needs_approval","capabilities":["context.system"]}}}"#,
    ]
    .join("\n");
    let (result, _) = run(&input);
    assert!(result.expect_err("refused").contains("needs_approval"));
}

#[test]
fn stops_quietly_when_stdin_ends() {
    let (result, lines) = run("");
    assert_eq!(result, Ok(()));
    assert_eq!(lines.len(), 1);
}

#[test]
fn the_system_text_ends_with_the_trailer_on_its_own_line() {
    assert!(SYSTEM_TEXT.ends_with(&format!("\n{TRAILER}")));
    assert_eq!(SYSTEM_TEXT.lines().count(), 2);
    // system.append 收 1 到 4000 个字符（核心 docs/zh/reference/extensions.md）。
    assert!(SYSTEM_TEXT.chars().count() <= 4000);
}

#[test]
fn manifest_version_matches() {
    let manifest = include_str!("../git-coauthor/package.toml");
    let version = manifest
        .lines()
        .find_map(|line| line.strip_prefix("version = \""))
        .and_then(|rest| rest.strip_suffix('"'))
        .expect("version in package.toml");
    assert_eq!(version, env!("CARGO_PKG_VERSION"));
    assert!(manifest.contains(r#"program = "miyu-git-coauthor""#));
}

#[test]
fn help_shows_the_trailer() {
    assert!(help(true).contains(TRAILER));
    assert!(help(false).contains(TRAILER));
}
