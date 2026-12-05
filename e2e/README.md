# Browser journeys

Playwright journeys against the server image, with a scripted AI provider (V0.11.65). They run in the `browser-journeys` job
of `.github/workflows/ci.yml` and nowhere else: `playwright.config.mjs` refuses to run without `CI`. Traces and screenshots of a
failed run are kept as the job's artifact.

The job is advisory until it has been seen to pass: the journeys were written without being run, so their first runs are
expected to need corrections.
