//! `migrate-db --to <address>`: what moving this server's SQLite database to PostgreSQL would do (V0.12.120), and with `--copy`
//! the move itself (V0.12.121).

use anyhow::{bail, Context, Result};
use repomemo_storage::{move_to_postgres, plan_move};

use crate::config::ServerConfig;

/// Runs the command and returns its exit code.
pub fn migrate_db_command(arguments: &[String]) -> i32 {
    let outcome = tokio::runtime::Runtime::new()
        .context("the command could not be started")
        .and_then(|runtime| runtime.block_on(migrate(arguments)));
    match outcome {
        Ok(done) => i32::from(!done),
        Err(error) => {
            eprintln!("migrate-db: {error:#}");
            1
        }
    }
}

/// The address given with `--to`, or with `--to-file` so that its password is not on a command line.
fn target(arguments: &[String]) -> Result<String> {
    let value = |name: &str| {
        let at = arguments.iter().position(|argument| argument == name)?;
        arguments.get(at + 1).filter(|value| !value.starts_with("--"))
    };
    match (value("--to"), value("--to-file")) {
        (Some(url), None) => Ok(url.clone()),
        (None, Some(file)) => Ok(std::fs::read_to_string(file)
            .with_context(|| format!("{file} could not be read"))?
            .trim()
            .to_owned()),
        _ => bail!("give the PostgreSQL database: --to postgres://user:password@host:5432/database, or --to-file FILE with that address in it"),
    }
}

async fn migrate(arguments: &[String]) -> Result<bool> {
    let url = target(arguments)?;
    let config = ServerConfig::from_env()?;
    if config.database_url.is_some() {
        bail!("REPOMEMO_DATABASE_URL is set, so this server is on PostgreSQL already. Leave it out to move the SQLite database of the data folder");
    }
    let data_dir = config.data_dir;
    let db_dir = config
        .db_dir
        .or_else(|| data_dir.clone())
        .context("set REPOMEMO_SERVER_DATA_DIR to the environment to move")?;
    let plan = plan_move(&db_dir, &url, config.postgres.allow_superuser).await?;
    println!(
        "From  {} ({} MiB)",
        plan.source.display(),
        plan.bytes.div_ceil(1024 * 1024)
    );
    println!("To    {}", plan.target);
    for (table, rows) in &plan.tables {
        println!("  {table:<40} {rows:>12}");
    }
    println!(
        "{} tables, {} rows.",
        plan.tables.len(),
        plan.tables.iter().map(|(_, rows)| rows).sum::<i64>()
    );
    // PostgreSQL does not say how much room its disk has.
    println!(
        "Make sure the database's disk has {} MiB free: three times the size of the SQLite file.",
        plan.bytes.div_ceil(1024 * 1024) * 3
    );
    if !plan.problems.is_empty() {
        for problem in &plan.problems {
            eprintln!("migrate-db: {problem}");
        }
        return Ok(false);
    }
    if !arguments.iter().any(|argument| argument == "--copy") {
        println!("Nothing stands in the way. This was a dry run: nothing was changed. Stop the server and add --copy to move.");
        return Ok(true);
    }
    // A server that is still running would go on writing to the database that is left behind.
    let _lock = match &data_dir {
        Some(dir) => crate::data_lock::take(dir)?,
        None => None,
    };
    let moved = move_to_postgres(&db_dir, &url, config.postgres.allow_superuser, &mut |line| {
        println!("{line}");
    })
    .await?;
    println!(
        "Moved {} tables and {} rows; each was read back and is the same.",
        moved.tables, moved.rows
    );
    if moved.cleaned_texts > 0 {
        println!(
            "{} texts held a NUL character, which PostgreSQL does not store; it was taken out of them.",
            moved.cleaned_texts
        );
    }
    println!("Now set REPOMEMO_DATABASE_URL to the new database, leave REPOMEMO_DB_DIR out, and start the server.");
    println!(
        "The stored files and the key stay where they are. {} was not changed: it is your way back until people work on the new database.",
        plan.source.display()
    );
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_address_is_given_once() {
        let given = |words: &[&str]| target(&words.iter().map(|word| (*word).to_owned()).collect::<Vec<_>>());
        assert_eq!(given(&["--to", "postgres://db/team"]).unwrap(), "postgres://db/team");
        assert!(given(&[]).is_err());
        assert!(given(&["--to"]).is_err());
        assert!(given(&["--to", "--to-file"]).is_err());
        assert!(given(&["--to", "a", "--to-file", "b"]).is_err());
    }
}
