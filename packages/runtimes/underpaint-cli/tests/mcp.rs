//! Talks to the real program as an agent does.

use std::io::{BufRead as _, BufReader, Write as _};
use std::process::{Command, Stdio};

#[test]
fn an_agent_gets_the_tools_and_an_answer() {
    let folder = std::env::temp_dir().join(format!("underpaint-mcp-{}", std::process::id()));
    let mut server = Command::new(env!("CARGO_BIN_EXE_underpaint"))
        .arg("mcp")
        .env("UNDERPAINT_SOUNDS", &folder)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let asked = concat!(
        r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"test","version":"1"}}}"#,
        "\n",
        r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#,
        "\n",
        r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#,
        "\n",
        r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"sound_sources","arguments":{}}}"#,
        "\n",
    );
    // The input stays open until the last answer is there, or the server would hang up before it.
    let mut input = server.stdin.take().unwrap();
    input.write_all(asked.as_bytes()).unwrap();
    let output = BufReader::new(server.stdout.take().unwrap());
    let said: Vec<String> = output.lines().take(3).map(Result::unwrap).collect();
    drop(input);
    assert!(server.wait().unwrap().success());
    std::fs::remove_dir_all(folder).unwrap();
    let said = said.join("\n");
    for word in ["find_sounds", "hear_sounds", "take_sounds", "add_sound", "sound_credits", "incompetech"] {
        assert!(said.contains(word), "{word} is missing in {said}");
    }
}
