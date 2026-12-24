# RepoMemo on PostgreSQL

For the person who runs a team server on PostgreSQL. PostgreSQL is an option; without it a server keeps everything in one SQLite file. Every setting is in
[Development commands](DEVELOPMENT_COMMANDS.md#optional-server-settings); this page says what to do with them.

## Is it for you?

SQLite needs nothing to install and serves a team well from one machine. Choose PostgreSQL when many people write at once, when your
organization already runs and backs up PostgreSQL, or when you must be able to recover to a chosen minute. Support for it is **new in
V0.12 and in preview**. One RepoMemo server uses one database: two servers must not share it.

## What it needs

- **PostgreSQL 15 or later**, with the encoding UTF-8.
- The extensions **`unaccent`** and **`pg_trgm`**. Both come with PostgreSQL (the `postgresql-contrib` package on some systems) and are
  offered by the usual managed services. The first start adds them if the role may; otherwise an administrator of the database runs
  `CREATE EXTENSION unaccent; CREATE EXTENSION pg_trgm;` in it once.
- A role that is **not** a superuser.
- `pg_dump` and `pg_restore` beside the server, of the major version of the database or later, for backups. The container image has those
  of version 17.
- Little distance: a page asks the database several questions in turn, so keep both in the same region.

`repomemo-server --check-config` connects, changes nothing and names whatever is missing with its fix.

## Setting up

### In the container stack

`deploy/init.sh` (or `init.ps1`) sets up a PostgreSQL in the stack: see the [quick start](QUICK_START.md). Nothing below is needed.

### On a managed service or a server of your own

1. Create the database server: version 17, two processors, 4 GB of memory and 20 GB of disk that can grow are enough to start. Let only
   the RepoMemo server reach it, and turn on the service's own backups.
2. As its administrator, make a role and a database. Use a long random password made of letters and digits, which an address can hold as
   it is (`openssl rand -hex 24`):

   ```sql
   CREATE ROLE repomemo LOGIN PASSWORD '…';
   CREATE DATABASE repomemo OWNER repomemo ENCODING 'UTF8' TEMPLATE template0;
   ```

   On a managed service, if the second line is refused with *must be able to SET ROLE*, run `GRANT repomemo TO CURRENT_USER;` first.
3. In the new database, still as administrator: `CREATE EXTENSION unaccent; CREATE EXTENSION pg_trgm;`
4. Put the address in a file that only the account of the server can read:

   ```text
   postgres://repomemo:PASSWORD@db.example.com:5432/repomemo?sslmode=verify-full
   ```

5. Set `REPOMEMO_DATABASE_URL_FILE` to that file, keep `REPOMEMO_SERVER_DATA_DIR` (the stored files and the key stay in its folder) and
   check:

   ```bash
   repomemo-server --check-config
   ```

6. Start the server. The first start makes the tables. *System › Overview* names the database it runs on.

The installers take the same file: [Deploying RepoMemo](DEPLOYMENT.md). An existing server is [moved](#moving-a-server-from-sqlite).

## TLS

Add `sslmode=verify-full` for any database on another machine: the connection is encrypted and the certificate must be the right one.
Certificates of public authorities are known. For a private one, or a managed service that signs its own, download its certificate and add
`sslrootcert=/etc/repomemo/database-ca.pem`. Without `sslmode` the start and `--check-config` warn.

## Two roles

By default one role owns the tables and runs the server. To let the running server change data but not the schema, make a second role and
give the owner's address in `REPOMEMO_DATABASE_OWNER_URL_FILE`: it is used at start only, for the migrations and to give the other role
its rights. `REPOMEMO_DATABASE_URL_FILE` then names the second role.

## Sizing

| Setting | Start with | Look at it when |
|---|---|---|
| Disk | three times the SQLite file you move, or 20 GB | *System › Overview* shows the size of the database |
| `REPOMEMO_DATABASE_CONNECTIONS` | the default: twice the processors, 8 to 32 | requests are refused with `503` while the database is idle |
| `max_connections` of the database | the above and a third more, plus a few for you | the server cannot connect |
| `shared_buffers` | a quarter of the memory of the database's machine | searches read from disk |

Do not put a pooler in transaction mode (PgBouncer, or the "pooled" address of a service) between them: use the direct address.

## Backups

*System › Backups* works as on SQLite, stored files and key included, and restores into an empty database whose address you give. The
backups of a managed service hold the database only: copy the stored files and `secret.key` as well. For less than a day's loss, see
below.

## Moving a server from SQLite

`migrate-db` copies the database of an environment into an empty PostgreSQL database. Files, key and logs stay where they are, and the
SQLite file is only read.

1. Look first. This changes nothing, and can be done while the server runs. It lists every table with its rows and what stands in the
   way. Put the address in a file, so that its password is not kept in a shell's history:

   ```bash
   export REPOMEMO_SERVER_DATA_DIR=main
   repomemo-server migrate-db --to-file /etc/repomemo/database-url
   ```

2. Make a backup (*System › Backups*), then stop the server. A copy is refused while it runs.
3. Copy. Every table is read back from PostgreSQL and compared with what was sent:

   ```bash
   repomemo-server migrate-db --to-file /etc/repomemo/database-url --copy
   ```

   The copy is one transaction: if it is cut off, nothing is in the new database and the same command starts again.
4. Set `REPOMEMO_DATABASE_URL_FILE` to that file, remove `REPOMEMO_DB_DIR` if it is set, and start the server.
5. Compare *System › Overview* with what it showed before, open a file and run a search.

To go back before anybody has worked on the new database, take the setting away and start: `repomemo.sqlite` is as it was. Work done on
PostgreSQL is not copied back; a [workspace archive](USER_GUIDE.md) carries a workspace either way.

## Recovering to a chosen minute

RepoMemo's own backups (System › Backups) are made once a day by default, so a lost disk can cost a day of work. A team that cannot
accept that also lets PostgreSQL archive every change as it happens (*continuous archiving*). A managed database usually offers this as
"point-in-time recovery": turn it on there, set how many days it keeps, and go to [the files](#2-copy-the-files-too).

### 1. Archive the changes

On the database server, in `postgresql.conf`, then restart PostgreSQL:

```ini
wal_level = replica
archive_mode = on
archive_command = 'test ! -f /archive/wal/%f && cp %p /archive/wal/%f'
archive_timeout = 300
```

`/archive` is on another disk or machine and belongs to the user PostgreSQL runs as. `archive_timeout` is the most you can lose, in
seconds. Check that files arrive, and that none fails:

```sql
SELECT pg_switch_wal();
SELECT archived_count, last_archived_time, failed_count, last_failed_wal FROM pg_stat_archiver;
```

The archived changes go on top of a full copy of the database. Make one each week, with a role that has `REPLICATION`, and keep the
changes made since the oldest copy you keep:

```bash
pg_basebackup --host db.example.com --username replicator --pgdata "/archive/base/$(date +%Y-%m-%d)" --format=tar --gzip --checkpoint=fast
```

### 2. Copy the files too

The database names the stored files but does not hold them. They never change once written, so copy them often and delete nothing:

```bash
rsync --archive /var/lib/repomemo/workspace-data/main/blobs/ backup-host:/archive/blobs/
```

Run it at least as often as `archive_timeout`. Copy `secret.key` once, from the same folder, and keep `REPOMEMO_SECRET_KEY` if you set
it: the AI keys and repository tokens in the database are sealed with it.

### 3. Restore to a minute

Practise this on a spare machine before you need it. The example goes back to 14:32 on 24 December, before a mistake at 14:33.

1. Stop RepoMemo, or leave it running on the old database if you only want to look.
2. On a machine with the **same major version** of PostgreSQL, unpack the newest full copy made *before* that minute into an empty folder:

   ```bash
   mkdir -m 700 /var/lib/postgresql/restored
   tar -xzf /archive/base/2026-12-20/base.tar.gz -C /var/lib/postgresql/restored
   tar -xzf /archive/base/2026-12-20/pg_wal.tar.gz -C /var/lib/postgresql/restored/pg_wal
   ```

3. Say where the changes are and when to stop, in `postgresql.auto.conf` of that folder. Give the time zone:

   ```ini
   restore_command = 'cp /archive/wal/%f %p'
   recovery_target_time = '2026-12-24 14:32:00+01'
   recovery_target_action = 'promote'
   archive_mode = off
   ```

4. Ask for the recovery and start PostgreSQL on another port:

   ```bash
   touch /var/lib/postgresql/restored/recovery.signal
   pg_ctl --pgdata /var/lib/postgresql/restored --options "-p 5433" --log /tmp/recovery.log start
   ```

   The log ends with `recovery stopping before commit of transaction …` and the time, then `database system is ready to accept
   connections`. If it says `recovery ended before configured recovery target was reached`, a change is missing from the archive: choose
   an earlier minute.
5. Check that it is a database of its own again, and what the last change in it is:

   ```sql
   SELECT pg_is_in_recovery();              -- f
   SELECT MAX(created_at) FROM system_audit_events;
   ```

6. Make a new environment folder with the files and the key, and start a server on both:

   ```bash
   mkdir -p workspace-data/restored
   cp -a /archive/blobs workspace-data/restored/blobs
   cp /archive/secret.key workspace-data/restored/
   export REPOMEMO_SERVER_DATA_DIR=restored
   export REPOMEMO_DATABASE_URL=postgres://repomemo:password@127.0.0.1:5433/repomemo
   repomemo-server --check-config && repomemo-server
   ```

7. Sign in, compare *System › Overview* with what you expect and open a file added shortly before the chosen minute. Then point people
   at it, and set up the archiving again: a recovered database starts a new line of changes, so make a new full copy at once.

**Not run by us yet:** these steps follow PostgreSQL's documentation and have not been rehearsed on a RepoMemo server.
