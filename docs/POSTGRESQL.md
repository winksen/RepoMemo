# RepoMemo on PostgreSQL

For the person who runs a team server on PostgreSQL. Every setting is in
[Development commands](DEVELOPMENT_COMMANDS.md#optional-server-settings); this page says what to do with them.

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
