# Browser journeys

Playwright journeys against the server image, with a scripted AI provider (V0.11.65). They run in the `docker` job
of `.github/workflows/ci.yml` and nowhere else: `playwright.config.mjs` refuses to run without `CI`. Traces and screenshots of a
failed run are kept as the job's artifact.

They block since V0.15.44, after passing in full in several runs. Only a pull request with the label `full-check`, a run by hand, the
night and a release tag walk them.

`first-day.spec.mjs` sets the server up and walks the first day; `two-zones.spec.mjs` (V0.11.448) follows it in `Europe/Paris`
and `America/Los_Angeles`: a due date picked in the form is the day shown in the list and on the task's page, and a priority
changed from the list after another tab renamed the task is refused, keeping the rename.
