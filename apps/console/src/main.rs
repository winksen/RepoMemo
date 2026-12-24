//! `repomemo-console`: the RepoMemo admin console in a terminal.
//!
//! Signs in to a RepoMemo server and runs the same commands as System › Console
//! in the web app, through the same endpoint (`/v1/system/console`), so both
//! always offer the same commands with the same rights and audit records.
//! Without a command it opens an interactive console (logo, history, Tab
//! completion, usage hints); with one it runs it and exits, for scripts.
//!
//! Design: `mindmap/technical/admin-console.md`.

mod client;
mod prompt;
mod render;
mod templates;

use std::{
    io::{self, IsTerminal, Write},
    path::PathBuf,
    process::ExitCode,
};

use rustyline::error::ReadlineError;

use client::{Client, Failure};
use render::Paint;

const DEFAULT_SERVER: &str = "http://127.0.0.1:3020";

const USAGE: &str = "\
Usage: repomemo-console [options] [command...]

Opens the RepoMemo admin console. With a command, runs it once and exits.

Options:
  --server <url>   The server (default: REPOMEMO_SERVER_URL, else http://127.0.0.1:3020)
  --email <email>  Sign in as this account (default: REPOMEMO_EMAIL); the password is asked for
  -h, --help       Show this help
  -V, --version    Show the version

Environment:
  REPOMEMO_TOKEN   A personal access token (rmp_..., created in the web app under
                   Profile > API tokens) to use instead of signing in, for scripts.
                   A read-only token runs lookups and dry runs, not changes.

Exit codes: 0 done, 1 the server refused the command, 2 sign-in or connection problem.

With --json a command prints one JSON object: {command, summary, dry_run, view, data}, or
{command, error: {kind, message}} when it fails. An empty list is an empty data with exit code 0.

Examples:
  repomemo-console
  repomemo-console status
  repomemo-console jobs list --status failed --json
  repomemo-console settings set log_http_level debug --yes
  repomemo-console templates validate my-template.json     (checks a file here; needs no server)
";

/// The server refused the command (usage, rights, conflict).
const EXIT_REFUSED: u8 = 1;
/// Sign-in, connection or server trouble.
const EXIT_TROUBLE: u8 = 2;

struct Options {
    server: String,
    email: Option<String>,
    /// The words of a single command to run, or empty for the interactive console.
    command: Vec<String>,
}

fn non_empty_env(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|value| !value.trim().is_empty())
}

impl Options {
    /// Options come first; the first other word starts the command, and
    /// everything after it belongs to the command (`jobs list --status failed`).
    fn parse(mut args: impl Iterator<Item = String>) -> Result<Self, String> {
        let mut options = Options {
            server: non_empty_env("REPOMEMO_SERVER_URL").unwrap_or_else(|| DEFAULT_SERVER.to_owned()),
            email: non_empty_env("REPOMEMO_EMAIL"),
            command: Vec::new(),
        };
        while let Some(arg) = args.next() {
            if let Some(value) = arg.strip_prefix("--server=") {
                options.server = value.to_owned();
                continue;
            }
            if let Some(value) = arg.strip_prefix("--email=") {
                options.email = Some(value.to_owned());
                continue;
            }
            match arg.as_str() {
                "-h" | "--help" => {
                    print!("{USAGE}");
                    std::process::exit(0);
                }
                "-V" | "--version" => {
                    println!("repomemo-console {}", env!("CARGO_PKG_VERSION"));
                    std::process::exit(0);
                }
                "--server" => options.server = args.next().ok_or_else(|| "--server needs a URL.".to_owned())?,
                "--email" => options.email = Some(args.next().ok_or_else(|| "--email needs an address.".to_owned())?),
                "--" => {
                    options.command.extend(args.by_ref());
                    break;
                }
                _ => {
                    options.command.push(arg);
                    options.command.extend(args.by_ref());
                    break;
                }
            }
        }
        Ok(options)
    }
}

/// Rebuilds one line from the shell's words, quoting those the shell unquoted.
fn join_words(words: &[String]) -> String {
    words
        .iter()
        .map(|word| {
            match (
                word.is_empty() || word.chars().any(char::is_whitespace),
                word.contains('"'),
            ) {
                (false, _) => word.clone(),
                (true, false) => format!("\"{word}\""),
                (true, true) => format!("'{word}'"),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// `--json` is handled here, as in the web console: the server never sees it. What stands in quotes is left as it is.
fn strip_json(line: &str) -> (String, bool) {
    let mut quote = None;
    let mut words = vec![String::new()];
    for character in line.chars() {
        match quote {
            Some(open) if character == open => quote = None,
            None if character == '"' || character == '\'' => quote = Some(character),
            None if character.is_whitespace() => {
                words.push(String::new());
                continue;
            }
            _ => {}
        }
        if let Some(word) = words.last_mut() {
            word.push(character);
        }
    }
    let raw = words.iter().any(|word| word == "--json");
    if !raw {
        return (line.to_owned(), false);
    }
    words.retain(|word| word != "--json" && !word.is_empty());
    (words.join(" "), true)
}

/// What `--json` prints when a command fails (V0.12.203): the same `command` as an answer, and `error` in place of the rest.
fn failure_json(command: &str, kind: &str, message: &str) -> String {
    let command = command.split(" --").next().unwrap_or(command);
    let failure = serde_json::json!({ "command": command, "error": { "kind": kind, "message": message } });
    serde_json::to_string_pretty(&failure).unwrap_or_default()
}

fn describe(failure: &Failure, client: &Client) -> String {
    match failure {
        Failure::Refused(message) | Failure::Server(message) => message.clone(),
        Failure::Expired => "Your session has ended. Sign in again.".to_owned(),
        Failure::Unreachable(detail) => format!(
            "Cannot reach the RepoMemo server at {} ({detail}). Is it running? Use --server or REPOMEMO_SERVER_URL for another address.",
            client.base()
        ),
    }
}

fn history_path() -> Option<PathBuf> {
    let home = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME"))?;
    Some(PathBuf::from(home).join(".repomemo").join("console-history.txt"))
}

fn ask(label: &str) -> Result<String, ExitCode> {
    print!("{label}");
    let _ = io::stdout().flush();
    let mut answer = String::new();
    match io::stdin().read_line(&mut answer) {
        Ok(0) | Err(_) => Err(ExitCode::from(EXIT_TROUBLE)),
        Ok(_) => Ok(answer.trim().to_owned()),
    }
}

/// Asks for the email (unless given) and the password, hidden. Three tries.
async fn sign_in(client: &mut Client, options: &Options, paint: &Paint) -> Result<(), ExitCode> {
    if !io::stdin().is_terminal() {
        eprintln!("{}", paint.error("Signing in needs a terminal. For scripts, set REPOMEMO_TOKEN to a personal access token (Profile > API tokens in the web app)."));
        return Err(ExitCode::from(EXIT_TROUBLE));
    }
    println!(
        "{}",
        paint.muted(&format!(
            "Sign in to {} with a system or app administrator account.",
            client.base()
        ))
    );
    for _ in 0..3 {
        let email = match &options.email {
            Some(email) => {
                println!("Email: {email}");
                email.clone()
            }
            None => ask("Email: ")?,
        };
        let password = rpassword::prompt_password("Password: ").map_err(|_| ExitCode::from(EXIT_TROUBLE))?;
        match client.sign_in(&email, &password).await {
            Ok(()) => return Ok(()),
            Err(failure @ Failure::Unreachable(_)) => {
                eprintln!("{}", paint.error(&describe(&failure, client)));
                return Err(ExitCode::from(EXIT_TROUBLE));
            }
            Err(failure) => eprintln!("{}", paint.error(&describe(&failure, client))),
        }
    }
    Err(ExitCode::from(EXIT_TROUBLE))
}

enum Outcome {
    Done,
    Refused,
    Expired,
    Trouble,
}

/// `logs --follow`: shows the latest events, then new ones as they arrive,
/// until Ctrl-C. The server hands out only events newer than `--after`.
async fn follow_logs(client: &mut Client, paint: &Paint, command: &str) -> Outcome {
    let mut after: Option<u64> = None;
    loop {
        let line = match after {
            Some(sequence) => format!("{command} --after {sequence}"),
            None if command.split_whitespace().any(|word| word == "--limit") => command.to_owned(),
            None => format!("{command} --limit 20"),
        };
        match client.run(&line).await {
            Ok(response) => {
                let mut records = response["data"].as_array().cloned().unwrap_or_default();
                // Newest first on the wire; a followed log reads downwards.
                records.reverse();
                for record in &records {
                    println!("{}", render::log_line(paint, record));
                    after = after.max(record["sequence"].as_u64());
                }
            }
            Err(Failure::Refused(message)) => {
                eprintln!("{}", paint.error(&message));
                return Outcome::Refused;
            }
            Err(Failure::Expired) => return Outcome::Expired,
            Err(failure) => {
                eprintln!("{}", paint.error(&describe(&failure, client)));
                return Outcome::Trouble;
            }
        }
        tokio::select! {
            _ = tokio::time::sleep(std::time::Duration::from_secs(2)) => {}
            _ = tokio::signal::ctrl_c() => return Outcome::Done,
        }
    }
}

/// Whether a line is `logs … --follow`, and the line without the flag.
fn follow_request(line: &str) -> Option<String> {
    let words = line.split_whitespace().collect::<Vec<_>>();
    if words.first() != Some(&"logs") || !words.contains(&"--follow") {
        return None;
    }
    Some(
        words
            .into_iter()
            .filter(|word| *word != "--follow")
            .collect::<Vec<_>>()
            .join(" "),
    )
}

/// `templates validate <file>`: the file is on this machine, so it is checked here with the server's own rules.
fn validate_template(paint: &Paint, path: &str) -> Outcome {
    match templates::validate_file(path) {
        Ok(said) => {
            println!("{} {said}", paint.accent("ok"));
            Outcome::Done
        }
        Err(problems) => {
            for problem in &problems {
                eprintln!("{}", paint.error(problem));
            }
            Outcome::Refused
        }
    }
}

/// Runs one line and prints its answer. With `--json` an answer and a refusal are both one JSON object on standard output.
async fn execute(client: &mut Client, paint: &Paint, line: &str) -> Outcome {
    if let Some(path) = templates::validate_request(line) {
        return validate_template(paint, &path);
    }
    if let Some(command) = follow_request(line) {
        return follow_logs(client, paint, &command).await;
    }
    let (command, raw) = strip_json(line);
    let failure = match client.run(&command).await {
        Ok(response) => {
            if raw {
                println!("{}", serde_json::to_string_pretty(&response).unwrap_or_default());
            } else {
                print!("{}", render::answer(paint, &response));
            }
            return Outcome::Done;
        }
        Err(failure) => failure,
    };
    let message = describe(&failure, client);
    let (outcome, kind) = match failure {
        Failure::Refused(_) => (Outcome::Refused, "refused"),
        Failure::Expired => (Outcome::Expired, "session_ended"),
        Failure::Unreachable(_) => (Outcome::Trouble, "unreachable"),
        Failure::Server(_) => (Outcome::Trouble, "server"),
    };
    if raw {
        println!("{}", failure_json(&command, kind, &message));
    } else if !matches!(outcome, Outcome::Expired) {
        eprintln!("{}", paint.error(&message));
    }
    outcome
}

async fn interactive(client: &mut Client, paint: &Paint, options: &Options, welcome: &client::Welcome) -> ExitCode {
    let mut editor = match prompt::editor(prompt::ConsoleHelper::new(&welcome.commands, paint.enabled())) {
        Ok(editor) => editor,
        Err(error) => {
            eprintln!("{}", paint.error(&format!("The console could not open: {error}")));
            return ExitCode::from(EXIT_TROUBLE);
        }
    };
    let history = history_path();
    if let Some(path) = &history {
        let _ = editor.load_history(path);
    }
    loop {
        match editor.readline(prompt::PROMPT) {
            Ok(line) => {
                let line = line.trim();
                if line.is_empty() {
                    continue;
                }
                let _ = editor.add_history_entry(line);
                match line {
                    "exit" | "quit" => break,
                    "clear" | "cls" => {
                        let _ = editor.clear_screen();
                        continue;
                    }
                    _ => {}
                }
                if let Outcome::Expired = execute(client, paint, line).await {
                    println!("{}", paint.warning("Your session has ended."));
                    if sign_in(client, options, paint).await.is_err() {
                        break;
                    }
                    execute(client, paint, line).await;
                }
                println!();
            }
            Err(ReadlineError::Interrupted) => println!("{}", paint.muted("Type exit or press Ctrl+D to leave.")),
            Err(ReadlineError::Eof) => break,
            Err(error) => {
                eprintln!("{}", paint.error(&error.to_string()));
                break;
            }
        }
    }
    if let Some(path) = &history {
        if let Some(folder) = path.parent() {
            let _ = std::fs::create_dir_all(folder);
        }
        let _ = editor.save_history(path);
    }
    println!("{}", paint.muted("Bye."));
    ExitCode::SUCCESS
}

/// The host of a plain `http://` server address that is not this machine.
fn insecure_remote_host(server: &str) -> Option<String> {
    let rest = server.strip_prefix("http://")?;
    let authority = rest.split('/').next().unwrap_or(rest);
    let host = match authority.strip_prefix('[') {
        Some(bracketed) => bracketed.split(']').next().unwrap_or(bracketed),
        None => authority.rsplit_once(':').map_or(authority, |(host, _)| host),
    };
    let local = host.eq_ignore_ascii_case("localhost")
        || host
            .parse::<std::net::IpAddr>()
            .is_ok_and(|address| address.is_loopback());
    (!local).then(|| host.to_owned())
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> ExitCode {
    let options = match Options::parse(std::env::args().skip(1)) {
        Ok(options) => options,
        Err(message) => {
            eprintln!("{message}\n\n{USAGE}");
            return ExitCode::from(EXIT_TROUBLE);
        }
    };
    let paint = Paint::detect();
    if let Some(host) = insecure_remote_host(&options.server) {
        eprintln!(
            "{}",
            paint.warning(&format!("Warning: {host} is reached over plain http://, so your password and tokens travel unencrypted. Use https:// for a server on another machine."))
        );
    }
    let single = !options.command.is_empty();
    // A file on this machine is checked here: no server, no sign-in.
    if single {
        if let Some(path) = templates::validate_request(&join_words(&options.command)) {
            return match validate_template(&paint, &path) {
                Outcome::Done => ExitCode::SUCCESS,
                _ => ExitCode::from(EXIT_REFUSED),
            };
        }
    }
    let mut client = Client::new(&options.server, non_empty_env("REPOMEMO_TOKEN"));
    if !single {
        println!("\n{}", render::banner(&paint));
    }
    if !client.is_signed_in() {
        if let Err(code) = sign_in(&mut client, &options, &paint).await {
            return code;
        }
    }
    let welcome = match client.welcome().await {
        Ok(welcome) => welcome,
        Err(failure) => {
            eprintln!("{}", paint.error(&describe(&failure, &client)));
            return ExitCode::from(if matches!(failure, Failure::Refused(_)) {
                EXIT_REFUSED
            } else {
                EXIT_TROUBLE
            });
        }
    };
    if single {
        return match execute(&mut client, &paint, &join_words(&options.command)).await {
            Outcome::Done => ExitCode::SUCCESS,
            Outcome::Refused => ExitCode::from(EXIT_REFUSED),
            Outcome::Expired => {
                eprintln!("{}", paint.error(&describe(&Failure::Expired, &client)));
                ExitCode::from(EXIT_TROUBLE)
            }
            Outcome::Trouble => ExitCode::from(EXIT_TROUBLE),
        };
    }
    println!("{}", render::greeting(&paint, &welcome, client.base()));
    interactive(&mut client, &paint, &options, &welcome).await
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(list: &[&str]) -> Vec<String> {
        list.iter().map(|word| (*word).to_owned()).collect()
    }

    #[test]
    fn a_failure_in_json_names_the_command_and_the_kind() {
        let failure: serde_json::Value =
            serde_json::from_str(&failure_json("jobs list --status lost", "refused", "No such status.")).unwrap();
        assert_eq!(failure["command"], "jobs list");
        assert_eq!(failure["error"]["kind"], "refused");
        assert!(failure.get("data").is_none());
    }

    #[test]
    fn follow_is_recognised_only_for_logs() {
        assert_eq!(
            follow_request("logs --level warn --follow"),
            Some("logs --level warn".to_owned())
        );
        assert_eq!(follow_request("logs --limit 5"), None);
        assert_eq!(follow_request("jobs list --follow"), None);
    }

    #[test]
    fn plain_http_to_another_machine_is_flagged() {
        assert_eq!(
            insecure_remote_host("http://memo.example.com:3020"),
            Some("memo.example.com".to_owned())
        );
        assert_eq!(insecure_remote_host("http://127.0.0.1:3020"), None);
        assert_eq!(insecure_remote_host("http://localhost:3020/"), None);
        assert_eq!(insecure_remote_host("http://[::1]:3020"), None);
        assert_eq!(insecure_remote_host("https://memo.example.com"), None);
    }

    #[test]
    fn options_come_before_the_command() {
        let options =
            Options::parse(words(&["--server", "http://host:3020", "jobs", "list", "--status", "failed"]).into_iter())
                .unwrap();
        assert_eq!(options.server, "http://host:3020");
        assert_eq!(options.command, words(&["jobs", "list", "--status", "failed"]));
        let options = Options::parse(words(&["--email=a@b.c", "--", "--json", "status"]).into_iter()).unwrap();
        assert_eq!(
            (options.email.as_deref(), options.command),
            (Some("a@b.c"), words(&["--json", "status"]))
        );
        assert!(Options::parse(words(&["--server"]).into_iter()).is_err());
    }

    #[test]
    fn shell_words_become_one_line_again() {
        assert_eq!(
            join_words(&words(&["logs", "--grep", "sign in failed"])),
            r#"logs --grep "sign in failed""#
        );
        assert_eq!(
            join_words(&words(&["logs", "--grep", r#"say "hi" now"#])),
            r#"logs --grep 'say "hi" now'"#
        );
        assert_eq!(strip_json("jobs list --json"), ("jobs list".to_owned(), true));
        assert_eq!(
            strip_json(r#"logs --json --grep "two  words --json""#),
            (r#"logs --grep "two  words --json""#.to_owned(), true)
        );
        assert_eq!(strip_json("status"), ("status".to_owned(), false));
    }
}
