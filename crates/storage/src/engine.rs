//! Opening the database and what the engine does for every area.

use super::*;

impl StorageEngine {
    pub async fn open(config: StorageConfig) -> Result<Self> {
        Self::open_with(config, true).await
    }

    /// Opens a database that this release has yet to bring up to date, as it is, so it can be looked at and backed up first
    /// (V0.12.130). `None` when there is nothing to update: a new database, or one that is up to date. Close it before
    /// [`open`](Self::open).
    pub async fn open_before_upgrade(config: StorageConfig) -> Result<Option<Self>> {
        let db_dir = config.db_dir.as_ref().unwrap_or(&config.data_dir);
        if config.database_url.is_none() && !db_dir.join(DATABASE_FILE).exists() {
            return Ok(None);
        }
        let engine = Self::open_with(config, false).await?;
        let (applied, newest) = if engine.on_postgres() {
            // Nothing was made yet, so the table may be missing. The cast is because a flag is read as a whole number.
            let exists = engine
                .db
                .read("SELECT CAST(CASE WHEN to_regclass('_sqlx_migrations') IS NULL THEN 0 ELSE 1 END AS BIGINT)")
                .scalar::<bool>()
                .await?;
            if !exists {
                engine.db.close().await;
                return Ok(None);
            }
            (engine.newest_applied().await?, POSTGRES_MIGRATOR.iter().last())
        } else {
            (engine.newest_applied().await?, MIGRATOR.iter().last())
        };
        if applied.is_some() && applied < newest.map(|migration| migration.version) {
            return Ok(Some(engine));
        }
        engine.db.close().await;
        Ok(None)
    }

    async fn newest_applied(&self) -> Result<Option<i64>> {
        Ok(self
            .db
            .read("SELECT MAX(version) FROM _sqlx_migrations")
            .scalar::<Option<i64>>()
            .await?)
    }

    async fn open_with(config: StorageConfig, update: bool) -> Result<Self> {
        tokio::fs::create_dir_all(&config.data_dir).await?;

        let db_dir = config.db_dir.clone().unwrap_or_else(|| config.data_dir.clone());
        tokio::fs::create_dir_all(&db_dir).await?;
        let blob_dir = config.blob_dir.clone().unwrap_or_else(|| config.data_dir.join("blobs"));
        tokio::fs::create_dir_all(&blob_dir).await?;
        // Received files wait beside the stored ones when those are elsewhere, so storing one stays a rename.
        let staging_dir = match config.blob_dir {
            Some(_) => blob_dir.join(STAGING_DIR),
            None => config.data_dir.join("tmp"),
        };
        let backup_dir = config
            .backup_dir
            .clone()
            .unwrap_or_else(|| config.data_dir.join("backups"));
        // Files that were being received when the last process stopped.
        staging::clear_staging(&staging_dir).await;

        let files = FileStore::open(blob_dir, &config.data_dir, config.bucket.clone()).await?;

        let secrets = SecretBox::load(&config.data_dir, config.master_key.as_deref())?;

        let db = match &config.database_url {
            Some(url) => open_postgres(url, &config.postgres, update).await,
            None => open_sqlite(&config, &db_dir, update).await,
        }
        .map_err(|error| newer::with_backup(error, &backup_dir))?;

        let engine = Self {
            db,
            database_url: config.database_url,
            data_dir: config.data_dir,
            db_dir,
            files,
            staging_dir,
            backup_dir,
            secrets,
            blob_lock: Arc::new(tokio::sync::Mutex::new(())),
            vectors: Arc::new(vectors::VectorCache::new(
                config.vector_index_mb,
                config.vector_precision,
            )),
            vector_changes: Arc::new(vectors::VectorChanges::default()),
            job_observer: Arc::new(RwLock::new(None)),
            activity_observer: Arc::new(RwLock::new(None)),
            account_observer: Arc::new(RwLock::new(None)),
        };
        if !update {
            return Ok(engine);
        }
        // PostgreSQL has no folder of its own; this server's says which release used it last.
        newer::leave_marker(&engine.db_dir);
        // A starting server owns its database alone: a run that was waiting for a model when the last one stopped is gone.
        engine.clear_agent_run_reservations().await?;
        let sealed = engine.seal_plaintext_provider_keys().await?;
        if sealed > 0 {
            tracing::info!(count = sealed, "Encrypted AI provider API keys stored in plain text");
        }
        Ok(engine)
    }

    /// Folds the write-ahead log back and closes every connection, so the
    /// environment folder can be left, moved or attached again. Clones of
    /// this engine fail afterwards.
    pub async fn close(&self) {
        if !self.on_postgres() {
            if let Err(error) = self.optimize().await {
                tracing::warn!(error = %error, "Could not fold the write-ahead log before closing");
            }
        }
        self.db.close().await;
    }

    /// SQLite's full integrity check, used by isolated restore drills.
    pub async fn check_integrity(&self) -> Result<()> {
        let verdict = self.db.check_integrity().await?;
        if verdict != "ok" {
            bail!("Restored database failed integrity_check: {verdict}");
        }
        Ok(())
    }

    /// Claims a piece of scheduled work (`maintenance`, `backup`) for as long as the answer is kept; `None` when another server on
    /// the same database is doing it (V0.12.100).
    pub async fn exclusive(&self, work: &str) -> Result<Option<db::Exclusive>> {
        Ok(self.db.exclusive(work).await?)
    }

    /// What the database's own clock says; none for SQLite, which has this machine's.
    pub async fn database_time(&self) -> Result<Option<chrono::DateTime<Utc>>> {
        if !self.on_postgres() {
            return Ok(None);
        }
        let now: String = self
            .db
            .read("SELECT to_char(clock_timestamp() AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS.MS\"Z\"')")
            .scalar()
            .await?;
        Ok(Some(chrono::DateTime::parse_from_rfc3339(&now)?.to_utc()))
    }

    /// Checks that the database answers, for readiness probes.
    pub async fn ping(&self) -> Result<()> {
        self.db.read("SELECT 1").scalar::<i64>().await?;
        Ok(())
    }

    /// Refreshes the database's query-planner statistics and, on SQLite, folds
    /// the write-ahead log back into the database file, so the log does not grow
    /// without bound on a server that is never idle. Safe to run at any time.
    /// Answers what was done and found, a line each.
    pub async fn optimize(&self) -> Result<Vec<String>> {
        Ok(self.db.optimize().await?)
    }

    pub fn data_dir(&self) -> &Path {
        &self.data_dir
    }

    /// The folder that holds the database file.
    pub fn db_dir(&self) -> &Path {
        &self.db_dir
    }

    /// The release that last opened this database, as the marker beside it says; `unknown` when there is none.
    pub fn last_version(&self) -> String {
        newer::last_version(&self.db_dir)
    }

    /// Whether the data is in PostgreSQL rather than in SQLite.
    pub fn on_postgres(&self) -> bool {
        self.database_url.is_some()
    }

    /// The folder backups are made in.
    pub fn backup_dir(&self) -> &Path {
        &self.backup_dir
    }

    pub fn blob_dir(&self) -> &Path {
        self.files.dir()
    }

    /// Install a job observer that receives every job insert/update. Replaces
    /// any previously registered observer. The default is unset (no-op).
    pub fn set_job_observer(&self, observer: Arc<dyn JobObserver>) {
        if let Ok(mut guard) = self.job_observer.write() {
            *guard = Some(observer);
        }
    }

    /// Install an activity observer that receives every workspace activity
    /// insert. Replaces any previously registered observer.
    pub fn set_activity_observer(&self, observer: Arc<dyn ActivityObserver>) {
        if let Ok(mut guard) = self.activity_observer.write() {
            *guard = Some(observer);
        }
    }

    /// Install the observer of what happens to accounts. Replaces any previously registered observer.
    pub fn set_account_observer(&self, observer: Arc<dyn AccountObserver>) {
        if let Ok(mut guard) = self.account_observer.write() {
            *guard = Some(observer);
        }
    }

    pub(crate) fn emit_account(&self, user_id: &str, change: AccountChange) {
        if let Ok(guard) = self.account_observer.read() {
            if let Some(observer) = guard.as_ref() {
                observer.on_account_change(user_id, change);
            }
        }
    }

    pub(crate) fn emit_job(&self, job: &IndexingJobStatus) {
        if let Ok(guard) = self.job_observer.read() {
            if let Some(observer) = guard.as_ref() {
                observer.on_job_changed(job);
            }
        }
    }

    pub(crate) fn emit_activity(&self, event: &WorkspaceActivityEvent) {
        if let Ok(guard) = self.activity_observer.read() {
            if let Some(observer) = guard.as_ref() {
                observer.on_activity_recorded(event);
            }
        }
    }

    pub fn content_hash(bytes: &[u8]) -> String {
        let digest = Sha256::digest(bytes);
        hex::encode(digest)
    }

    /// Where a content is on the disk, for tests that damage or delete it.
    pub fn blob_path_for_hash(&self, content_hash: &str) -> PathBuf {
        self.blob_path(content_hash)
    }

    pub(crate) async fn count_for_workspace(&self, table: &str, workspace_id: &str) -> Result<i64> {
        let sql = format!("SELECT COUNT(*) FROM {table} WHERE workspace_id = ?1");
        let count = self.db.read(sql).bind(workspace_id).scalar::<i64>().await?;

        Ok(count)
    }

    pub(crate) fn blob_path(&self, content_hash: &str) -> PathBuf {
        self.files.path(content_hash)
    }

    pub(crate) fn blob_storage_uri(&self, content_hash: &str) -> String {
        format!("blobs/{}/{}/{}", &content_hash[0..2], &content_hash[2..4], content_hash)
    }
}

/// The longest a PostgreSQL statement of a request may run; past it the statement is ended and its connection is free again.
const REQUEST_STATEMENT_TIMEOUT: &str = "30s";

/// The same for background work: maintenance, indexing, backups, migrations.
const BACKGROUND_STATEMENT_TIMEOUT: &str = "1h";

/// A PostgreSQL address as it may be shown and logged: who, where and which database, never the password. An error for one that
/// is not an address, which does not repeat it.
pub fn database_name(url: &str) -> Result<String> {
    if !url.starts_with("postgres://") && !url.starts_with("postgresql://") {
        bail!("The database address must start with postgres://");
    }
    let options: sqlx::postgres::PgConnectOptions = url.parse().context(
        "The database address could not be read; write it as postgres://user:password@host:5432/database, with special characters of the password percent-encoded",
    )?;
    let place = match options.get_socket() {
        Some(socket) => socket.display().to_string(),
        None => format!("{}:{}", options.get_host(), options.get_port()),
    };
    let user = options.get_username();
    Ok(format!(
        "postgres://{user}@{place}/{}",
        options.get_database().unwrap_or(user)
    ))
}

/// What is weak about how the address reaches the database: over a network, only `verify-ca` and `verify-full` prove that the
/// server answering is the right one. Nothing for a database on this machine.
pub fn database_tls_warning(url: &str) -> Option<String> {
    use sqlx::postgres::PgSslMode;
    let options: sqlx::postgres::PgConnectOptions = url.parse().ok()?;
    let host = options.get_host();
    let local = options.get_socket().is_some()
        || host == "localhost"
        || host
            .trim_matches(['[', ']'])
            .parse::<std::net::IpAddr>()
            .is_ok_and(|address| address.is_loopback());
    if local {
        return None;
    }
    match options.get_ssl_mode() {
        // Turned off on purpose for a name without a domain: a container beside this one.
        PgSslMode::Disable if !host.contains(['.', ':']) => None,
        PgSslMode::VerifyCa | PgSslMode::VerifyFull => None,
        PgSslMode::Require => Some(format!(
            "the connection to {host} is encrypted but its certificate is not checked; use sslmode=verify-full, with sslrootcert=<file> for an authority of your own"
        )),
        _ => Some(format!(
            "the connection to {host} may be unencrypted; add sslmode=verify-full to the database address, with sslrootcert=<file> for an authority of your own"
        )),
    }
}

/// The oldest PostgreSQL RepoMemo runs on (ADR 0011).
const OLDEST_POSTGRES: i32 = 15;

/// What the database lacks to hold RepoMemo, one line each with its fix; empty when it can start. Changes nothing. A new
/// environment asks for a database (or schema) with no RepoMemo in it yet.
pub async fn check_database(url: &str, allow_superuser: bool, must_be_new: bool) -> Result<Vec<String>> {
    let name = database_name(url)?;
    let pool = sqlx::postgres::PgPoolOptions::new()
        .max_connections(1)
        .acquire_timeout(std::time::Duration::from_secs(10))
        .connect(url)
        .await
        .with_context(|| format!("The database {name} could not be opened"))?;
    let mut missing = missing_requirements(&pool).await?;
    let (superuser, in_use): (bool, bool) =
        sqlx::query_as("SELECT current_setting('is_superuser') = 'on', to_regclass('_sqlx_migrations') IS NOT NULL")
            .fetch_one(&pool)
            .await?;
    pool.close().await;
    if superuser && !allow_superuser {
        missing.push(
            "the database's user is a superuser, which RepoMemo does not need; make a user for it, or set REPOMEMO_DATABASE_ALLOW_SUPERUSER=true"
                .to_owned(),
        );
    }
    if in_use && must_be_new {
        missing.push(
            "the database holds a RepoMemo already; name an empty one, or another schema with ?options=-c%20search_path%3D<schema>"
                .to_owned(),
        );
    }
    Ok(missing)
}

async fn missing_requirements(pool: &sqlx::postgres::PgPool) -> Result<Vec<String>, sqlx::Error> {
    let (version, encoding, can_create, can_extend): (i32, String, bool, bool) = sqlx::query_as(
        "SELECT current_setting('server_version_num')::int, current_setting('server_encoding'), \
                COALESCE(has_schema_privilege(current_schema(), 'CREATE'), has_database_privilege(current_database(), 'CREATE')), \
                has_database_privilege(current_database(), 'CREATE')",
    )
    .fetch_one(pool)
    .await?;
    let mut missing = Vec::new();
    if version / 10_000 < OLDEST_POSTGRES {
        missing.push(format!(
            "the database runs PostgreSQL {}; RepoMemo needs {OLDEST_POSTGRES} or later, so upgrade it",
            version / 10_000
        ));
    }
    if encoding != "UTF8" {
        missing.push(format!(
            "the database keeps its text as {encoding}; make one with CREATE DATABASE … ENCODING 'UTF8' TEMPLATE template0"
        ));
    }
    if !can_create {
        missing.push(
            "the database's user may not make tables; run GRANT USAGE, CREATE ON SCHEMA <schema> TO <user>, or make the user the owner of the database"
                .to_owned(),
        );
    }
    let extensions: Vec<(String, bool, bool)> = sqlx::query_as(
        "SELECT wanted.name, EXISTS (SELECT 1 FROM pg_extension WHERE extname = wanted.name), \
                EXISTS (SELECT 1 FROM pg_available_extensions AS known WHERE known.name = wanted.name) \
         FROM (VALUES ('unaccent'), ('pg_trgm')) AS wanted(name)",
    )
    .fetch_all(pool)
    .await?;
    for (extension, installed, available) in extensions {
        if installed {
            continue;
        }
        if !available {
            missing.push(format!(
                "the extension {extension} is not on the database server; install PostgreSQL's contrib package, or allow the extension at your provider"
            ));
        } else if !can_extend {
            missing.push(format!(
                "the extension {extension} is not installed and the database's user may not install it; as an administrator run CREATE EXTENSION {extension} SCHEMA public"
            ));
        }
    }
    Ok(missing)
}

/// A step of the schema and when this database took it (V0.12.202).
#[derive(Debug, Clone, serde::Serialize)]
pub struct MigrationState {
    pub version: i64,
    pub description: String,
    /// None when this program has the step and the database does not.
    pub applied_at: Option<String>,
}

impl StorageEngine {
    /// Every step of the schema this program has, newest first, with when the database took it.
    pub async fn migration_states(&self) -> Result<Vec<MigrationState>> {
        let applied: std::collections::HashMap<i64, String> = self
            .db
            .read("SELECT version, CAST(installed_on AS TEXT) FROM _sqlx_migrations WHERE success")
            .fetch_all_as::<(i64, String)>()
            .await?
            .into_iter()
            .collect();
        let migrator = if self.on_postgres() {
            &POSTGRES_MIGRATOR
        } else {
            &MIGRATOR
        };
        let mut states: Vec<_> = migrator
            .iter()
            .map(|migration| MigrationState {
                version: migration.version,
                description: migration.description.to_string(),
                applied_at: applied.get(&migration.version).cloned(),
            })
            .collect();
        states.reverse();
        Ok(states)
    }
}

/// The migration that runs now, in words; `None` when none does.
static MIGRATING: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);

/// What to tell people who wait while an existing database is brought up to date (V0.12.129).
pub fn migration_progress() -> Option<String> {
    MIGRATING.lock().ok().and_then(|now| now.clone())
}

fn say_migrating(now: Option<String>) {
    if let Ok(mut current) = MIGRATING.lock() {
        *current = now;
    }
}

/// Runs the migrations an existing database lacks one at a time, saying which; a new database gets them all at once.
async fn run_migrations<'a, D>(migrator: &sqlx::migrate::Migrator, applied: Option<i64>, database: D) -> Result<()>
where
    D: sqlx::Acquire<'a> + Copy,
    <D::Connection as std::ops::Deref>::Target: sqlx::migrate::Migrate,
{
    let pending: Vec<_> = migrator
        .iter()
        .filter(|migration| applied.is_some_and(|applied| migration.version > applied))
        .collect();
    for (index, migration) in pending.iter().enumerate() {
        let what = format!(
            "Updating the database: step {} of {}, {}",
            index + 1,
            pending.len(),
            migration.description
        );
        tracing::info!(migration = migration.version, "{what}");
        say_migrating(Some(what));
        let started = std::time::Instant::now();
        let result = migrator.run_to(migration.version, database).await;
        say_migrating(None);
        result.with_context(|| format!("The database could not be updated (migration {})", migration.version))?;
        tracing::info!(
            migration = migration.version,
            elapsed_ms = started.elapsed().as_millis() as u64,
            "Database step done"
        );
    }
    // Also compares every applied migration with this program's.
    migrator.run(database).await?;
    Ok(())
}

/// Checks the database and brings its schema up to date, as the role that owns the tables.
pub(crate) async fn migrate_postgres(pool: &sqlx::postgres::PgPool, name: &str) -> Result<()> {
    let missing = missing_requirements(pool).await?;
    if !missing.is_empty() {
        bail!("The database {name} cannot be used: {}", missing.join("; "));
    }
    make_schema(pool).await?;
    run_migrations(&POSTGRES_MIGRATOR, newer::applied_on_postgres(pool).await?, pool).await
}

/// Makes the schema the address names (`options=-c search_path=…`) the first time.
pub(crate) async fn make_schema(pool: &sqlx::postgres::PgPool) -> Result<(), sqlx::Error> {
    let schema = sqlx::query_scalar::<_, Option<String>>(
        "SELECT CASE WHEN current_schema() IS NULL THEN quote_ident(split_part(current_setting('search_path'), ',', 1)) END",
    )
    .fetch_one(pool)
    .await?;
    if let Some(schema) = schema {
        sqlx::query(sqlx::AssertSqlSafe(format!("CREATE SCHEMA IF NOT EXISTS {schema}")))
            .execute(pool)
            .await?;
    }
    Ok(())
}

/// Opens PostgreSQL and brings its schema up to date.
async fn open_postgres(url: &str, limits: &PostgresPool, update: bool) -> Result<db::Db> {
    let name = database_name(url)?;
    let options: sqlx::postgres::PgConnectOptions = url
        .parse()
        .context("The database address is not a PostgreSQL address")?;
    // Compiling a search (`jit`) takes longer than running it.
    let pool = |connections, statement_timeout: &'static str| {
        sqlx::postgres::PgPoolOptions::new()
            .max_connections(connections)
            .acquire_timeout(limits.acquire_timeout)
            .idle_timeout((!limits.idle_timeout.is_zero()).then_some(limits.idle_timeout))
            .connect_with(
                options
                    .clone()
                    .options([("statement_timeout", statement_timeout), ("jit", "off")]),
            )
    };
    let work = pool((limits.connections / 3).max(2), BACKGROUND_STATEMENT_TIMEOUT)
        .await
        .with_context(|| format!("The database {name} could not be opened"))?;
    tracing::info!(database = %name, "Using PostgreSQL");
    if let Some(weak) = database_tls_warning(url) {
        tracing::warn!("{weak}");
    }
    let (user, superuser): (String, bool) =
        sqlx::query_as("SELECT rolname::text, rolsuper FROM pg_roles WHERE rolname = current_user")
            .fetch_one(&work)
            .await?;
    if superuser && !limits.allow_superuser {
        bail!("The database user {user} is a superuser, which RepoMemo does not need: a flaw in the server would reach the whole database server. Make a user for RepoMemo, or set REPOMEMO_DATABASE_ALLOW_SUPERUSER=true");
    }
    // A database from a newer release is refused before anything is changed (V0.12.132).
    newer::refuse_newer_postgres(&work).await?;
    match &limits.owner_url {
        _ if !update => {}
        None => migrate_postgres(&work, &name).await?,
        Some(owner_url) => {
            let owner = database_name(owner_url)?;
            let pool = sqlx::postgres::PgPoolOptions::new()
                .max_connections(2)
                .connect(owner_url)
                .await
                .with_context(|| format!("The database {owner} could not be opened"))?;
            migrate_postgres(&pool, &owner).await?;
            // New tables are the owner's, so the server's role is given what it works with, and nothing more.
            let (schema, role): (String, String) =
                sqlx::query_as("SELECT quote_ident(current_schema()), quote_ident($1)")
                    .bind(&user)
                    .fetch_one(&pool)
                    .await?;
            for grant in [
                format!("GRANT USAGE ON SCHEMA {schema} TO {role}"),
                format!("GRANT SELECT, INSERT, UPDATE, DELETE ON ALL TABLES IN SCHEMA {schema} TO {role}"),
                format!("GRANT USAGE, SELECT ON ALL SEQUENCES IN SCHEMA {schema} TO {role}"),
            ] {
                sqlx::query(sqlx::AssertSqlSafe(grant)).execute(&pool).await?;
            }
            pool.close().await;
        }
    }
    Ok(db::Db::postgres(
        pool(limits.connections, REQUEST_STATEMENT_TIMEOUT).await?,
        work,
    ))
}

/// Opens the SQLite database in `db_dir`: one connection that writes, and read-only ones.
async fn open_sqlite(config: &StorageConfig, db_dir: &Path, update: bool) -> Result<db::Db> {
    let db_path = db_dir.join(DATABASE_FILE);
    // WAL with `synchronous = NORMAL` never corrupts the database; at worst
    // the last transactions before a power loss are rolled back.
    let options = SqliteConnectOptions::new()
        .filename(&db_path)
        .create_if_missing(true)
        .foreign_keys(true)
        .journal_mode(SqliteJournalMode::Wal)
        .synchronous(SqliteSynchronous::Normal)
        .busy_timeout(BUSY_TIMEOUT);

    // SQLite lets one writer in at a time anyway: a single connection
    // makes writers wait in line here instead of failing with "database
    // is locked", and the readers below never wait for it (WAL).
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect_with(options.clone())
        .await?;

    // A database from a newer release is refused before anything is changed (V0.4.36).
    let applied = newer::refuse_newer_database(&pool, db_dir).await?;
    if update {
        run_migrations(&MIGRATOR, applied, &pool).await?;
    }

    // The readers do the searching, so they get a larger page cache, memory-mapped reads and
    // temporary tables in memory; the connection that writes keeps SQLite's defaults.
    let mut read_options = options
        .read_only(true)
        .create_if_missing(false)
        .pragma("temp_store", "MEMORY");
    if config.read_cache_mb > 0 {
        // A negative `cache_size` is a size in KiB.
        read_options = read_options.pragma("cache_size", format!("-{}", u64::from(config.read_cache_mb) * 1024));
    }
    if config.read_mmap_mb > 0 {
        read_options = read_options.pragma("mmap_size", (u64::from(config.read_mmap_mb) * 1024 * 1024).to_string());
    }
    let read_pool = SqlitePoolOptions::new()
        .max_connections(config.read_connections.clamp(1, 64))
        .connect_with(read_options)
        .await?;
    Ok(db::Db::sqlite(pool, read_pool))
}

#[cfg(test)]
mod tests {
    use super::{database_name, database_tls_warning};

    #[test]
    fn a_connection_over_a_network_should_check_its_certificate() {
        let warning = |tail: &str| database_tls_warning(&format!("postgres://repomemo:s3cret@{tail}"));
        assert!(warning("db.example.com/team").unwrap().contains("may be unencrypted"));
        assert!(warning("db.example.com/team?sslmode=require")
            .unwrap()
            .contains("not checked"));
        assert!(warning("db.example.com/team?sslmode=disable").is_some());
        for fine in [
            "db.example.com/team?sslmode=verify-full",
            "postgres/team?sslmode=disable",
            "127.0.0.1/team",
            "localhost/team",
        ] {
            assert_eq!(warning(fine), None, "{fine}");
        }
    }

    #[test]
    fn a_database_is_named_without_its_password() {
        assert_eq!(
            database_name("postgres://repomemo:s3cret@db.example.com:6432/team?sslmode=require").unwrap(),
            "postgres://repomemo@db.example.com:6432/team"
        );
        for wrong in [
            "mysql://repomemo:s3cret@db/team",
            "postgres://repomemo:s3cret@db:port/team",
            "s3cret",
        ] {
            let error = format!("{:#}", database_name(wrong).unwrap_err());
            assert!(!error.contains("s3cret"), "{error}");
        }
    }
}
