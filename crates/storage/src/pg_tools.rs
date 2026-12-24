//! Dumping a PostgreSQL database with the client tools of PostgreSQL itself (V0.12.114): they are not part of the server, so
//! they are looked for on the `PATH`.

use std::{ffi::OsStr, process::Stdio};

use super::*;

/// The address without its password, and the password: a program's arguments can be read by anyone on the machine.
fn split_password(url: &str) -> (String, Option<String>) {
    let start = url.find("://").map_or(0, |at| at + 3);
    let end = url[start..].find(['/', '?', '#']).map_or(url.len(), |at| start + at);
    let Some(at) = url[start..end].rfind('@').map(|at| start + at) else {
        return (url.to_owned(), None);
    };
    match url[start..at].split_once(':') {
        Some((user, password)) => (
            format!("{}{user}{}", &url[..start], &url[at..]),
            Some(percent_decoded(password)),
        ),
        None => (url.to_owned(), None),
    }
}

fn percent_decoded(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut at = 0;
    while at < bytes.len() {
        let value = (bytes[at] == b'%')
            .then(|| text.get(at + 1..at + 3))
            .flatten()
            .and_then(|digits| u8::from_str_radix(digits, 16).ok());
        decoded.push(value.unwrap_or(bytes[at]));
        at += if value.is_some() { 3 } else { 1 };
    }
    String::from_utf8_lossy(&decoded).into_owned()
}

/// Runs `pg_dump` or `pg_restore` against the database at `url`.
async fn run(tool: &str, url: &str, arguments: &[&OsStr]) -> Result<()> {
    let (address, password) = split_password(url);
    let mut command = tokio::process::Command::new(tool);
    command
        .arg("--no-password")
        .arg(format!("--dbname={address}"))
        .args(arguments)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    if let Some(password) = password {
        command.env("PGPASSWORD", password);
    }
    // The server knows the public authorities by itself; the tools (16 and later) do when told to.
    if url.contains("sslmode=verify-full") && !url.contains("sslrootcert=") {
        command.env("PGSSLROOTCERT", "system");
    }
    let output = match command.output().await {
        Ok(output) => output,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => bail!(
            "{tool} was not found. Install PostgreSQL's client tools, of the database's version or later, on the server's PATH"
        ),
        Err(error) => return Err(error).with_context(|| format!("{tool} could not be started")),
    };
    if !output.status.success() {
        let said = String::from_utf8_lossy(&output.stderr);
        let said = said.trim();
        let start = said.char_indices().rev().nth(1_500).map_or(0, |(at, _)| at);
        bail!("{tool} failed: {}", &said[start..]);
    }
    Ok(())
}

/// Dumps `schema` of the database at `url` into the file `target`, as of one moment, while the server works.
pub(crate) async fn dump(url: &str, schema: &str, target: &Path) -> Result<()> {
    let mut file = std::ffi::OsString::from("--file=");
    file.push(target);
    // The option takes a pattern: quoted, the name stands for itself.
    let schema = format!("--schema=\"{}\"", schema.replace('"', "\"\""));
    run(
        "pg_dump",
        url,
        &[
            "--format=custom".as_ref(),
            "--no-owner".as_ref(),
            "--no-privileges".as_ref(),
            schema.as_ref(),
            file.as_ref(),
        ],
    )
    .await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_password_leaves_the_address() {
        assert_eq!(
            split_password("postgres://repomemo:p%40ss%3a%25é@db:5432/team?sslmode=require"),
            (
                "postgres://repomemo@db:5432/team?sslmode=require".to_owned(),
                Some("p@ss:%é".to_owned())
            )
        );
        for whole in [
            "postgres://repomemo@db/team",
            "postgres://db/team?application_name=a:b@c",
            "postgres:///team?host=/run/postgresql",
        ] {
            assert_eq!(split_password(whole), (whole.to_owned(), None));
        }
        assert_eq!(percent_decoded("100%"), "100%");
    }

    #[tokio::test]
    async fn a_missing_tool_is_named() {
        let error = run("repomemo-no-such-tool", "postgres://a:s3cret@db/team", &[])
            .await
            .unwrap_err()
            .to_string();
        assert!(error.contains("client tools") && !error.contains("s3cret"), "{error}");
    }
}
