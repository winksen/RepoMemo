# Walkthrough of the 0.12 line

What to try on a running server before the rows of [RELEASES_0.12](../RELEASES_0.12.md) go from 🧪 to ✅. The line was built with format,
lint and storage tests on SQLite; nothing here was seen running yet. Do parts 1 to 5 once on SQLite and once on PostgreSQL.

| # | Try | Expect | Rows |
|---|---|---|---|
| 1 | Set up a new server, make a workspace, upload a folder, search and ask | All of it works, and *System › Overview* names the database | V0.12.13 to V0.12.123 |
| 2 | Back up, restore into a new environment, open it | The same counts; on PostgreSQL into an empty database | V0.12.115 |
| 3 | Move a copy of a SQLite server to PostgreSQL ([guide](../../docs/POSTGRESQL.md)) | The counts match, and the old folder is unchanged | V0.12.105 to V0.12.123 |
| 4 | Break off a large upload and start it again; stop the server while it indexes | The upload goes on, and the file is indexed after the start | V0.12.139 to V0.12.155, V0.12.196 |
| 5 | `repomemo-console data check`, `data analyze`, `data migrations` | No problem found | V0.12.127, V0.12.128, V0.12.202 |
| 6 | Set a bucket, upload, read, then leave the bucket | Files come back to the disk, and none is left | V0.12.147 |
| 7 | Run the examples of both [clients](../../docs/API.md) with a token | They read and write; the same `Idempotency-Key` twice makes one thing | V0.12.156 to V0.12.184 |
| 8 | Make a program's account, add it to a workspace, call the change feed | It reads that workspace and no other | V0.12.177, V0.12.179 |
| 9 | Send a webhook to a receiver of yours and change a task, a file and a card | One event each, as the [catalogue](../../docs/WEBHOOK_EVENTS.md) says | V0.12.182, V0.12.183 |
| 10 | Look through *System*: overview, jobs, settings, settings file, support bundle | Needs attention is empty or right, and no secret is in the bundle | V0.12.185 to V0.12.205 |
| 11 | Start the [monitoring example](../../deploy/monitoring/README.md) | The dashboard shows figures, and stopping the server raises an alert | V0.12.190 to V0.12.192 |
| 12 | Start a second server on the same data folder | It refuses and says why | V0.12.187 |

A row that fails gets a 🐞 row in the open line. Give each row its ✅ and the day once its part has passed on both databases.
