# Metrics in containers

The server answers `/v1/system/metrics` in the OpenMetrics text format (uptime, requests, errors, users, sessions,
workspaces, artifacts, storage, jobs, backups, disk) to a caller with a `system`-scope token. This folder is a working
example of reading it with Prometheus. It is off unless you ask for it.

1. Make a personal access token of the **system** scope (Profile > API tokens, as a system administrator) and put it,
   alone on a line, in `deploy/monitoring/metrics-token`. The file is not committed and the token can be revoked from
   the same page.
2. Start Prometheus with the stack: `docker compose --profile monitoring up -d` (or add `monitoring` to
   `COMPOSE_PROFILES`).
3. Open <http://127.0.0.1:9090> and query, for example, `repomemo_users`, `repomemo_http_requests_total` or
   `repomemo_disk_free_bytes`. Prometheus listens on this machine's loopback only; put your own front door in front of it
   or point an existing Prometheus at `server:3020` (its address on the compose network) with the same scrape block.

## How long things take

Since V0.12.190 the server answers histograms, each since it started: `repomemo_http_request_seconds` by `route`, `repomemo_database_seconds`
by `kind` (read, write, transaction), `repomemo_queue_wait_seconds`, `repomemo_job_seconds` by `kind` and `repomemo_provider_seconds` by
`provider`. The time that 95 of 100 requests stay under, for each route:

```promql
histogram_quantile(0.95, sum by (route, le) (rate(repomemo_http_request_seconds_bucket[5m])))
```

## The dashboard and the alerts

Open <http://127.0.0.1:3000> for the dashboard (V0.12.191): the slowest routes, the database, the AI providers, background work and the
disk. It has no sign-in and nothing in it can be changed from there, so keep it on the loopback. For a Grafana of your own, import
`grafana/repomemo.json` and choose your Prometheus.

`alerts.yml` holds the alert rules: the server is down, fails, is slow, has little disk left or fills it within two weeks, or stopped
indexing. Prometheus lists them at <http://127.0.0.1:9090/alerts>. To be told, add an Alertmanager to `prometheus.yml`.

Prometheus keeps its data in the `prometheus-data` volume; Grafana keeps none. The server's metric names are in the operations guide
(section 7).

## Traces

To see what one slow request waited for, give the server the address of an OpenTelemetry collector (V0.12.192), for example
`REPOMEMO_TRACES_URL=http://collector:4318/v1/traces`. Every request becomes a trace named after its route, with its database statements
and AI provider calls as parts and its reference (`X-Request-Id`) as `request.id`. The collector is yours to run; none ships with the
stack.
