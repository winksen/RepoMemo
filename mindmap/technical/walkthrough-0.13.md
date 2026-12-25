# Walkthrough of the 0.13 line

What to try with real keys before the rows of [RELEASES_0.13](../RELEASES_0.13.md) go from 🧪 to ✅. The line was built from the providers'
documentation: **no provider has been called yet**, and the tests of the AI, server and web parts have not been run on it. Start with parts
1 to 4; one key of Claude or GPT is enough for most of the rest.

| # | Try | Expect | Rows |
|---|---|---|---|
| 1 | Back up, start the server on your data, and open *CAIRN administration › Models* | It starts, and migrations 0134 to 0143 are taken; the connections you had are there and work | V0.13.1 to V0.13.12 |
| 2 | Run the tests that were not run: `cargo test -p repomemo-ai -p repomemo-api -p repomemo-server` and `npm run test:web` | They pass, `contract.rs` among them | V0.13.86, all |
| 3 | Add Claude, GPT, Gemini and Kimi with a key each; test each connection and one model of each; `ai check --yes` in the console | Each answers, and a wrong key is said to be one | V0.13.13 to V0.13.47, V0.13.87 |
| 4 | In a chat, ask a question that needs three tools, with each of the four. Ask again in the same chat | Sources are named, no run ends in an error, and the second question is cheaper with Claude | V0.13.13 to V0.13.46 |
| 5 | Press *Stop* during a long answer, and look at the provider's own usage page | The request ended there | V0.13.57 |
| 6 | Choose *Careful*, then *Quick*, in your preferences | The first takes longer and thinks more | V0.13.58 |
| 7 | Give a model two fallbacks, and turn its key into a wrong one | The next one answers, and the answer says so | V0.13.56, V0.13.60 |
| 8 | Upload a scanned PDF with a Claude or GPT vision model chosen | It is found by its words | V0.13.48 |
| 9 | Choose a cloud embedding model for a small workspace | The passages, tokens and price are said first; search by meaning then works. Rebuild a workspace that used Cohere or Gemini | V0.13.63 to V0.13.65, V0.13.80 |
| 10 | Under *Safety*, choose to mask personal details. Ask about a file with an email address, then open *See what was sent* | The model got `[email 1]`; the answer has the address | V0.13.62, V0.13.69, V0.13.72 |
| 11 | Close a folder, then ask about a file in it with a cloud model and with a local one | The cloud answer says something was left out | V0.13.71 |
| 12 | Choose *Use only models on your network* for a workspace; then turn on `cloud_ai_off` for the server | No cloud model is offered or asked | V0.13.70, V0.13.75 |
| 13 | Allow people's own keys, add yours in your profile, ask, and look at the provider's usage page | Your key paid, and no administrator's page shows it | V0.13.66 |
| 14 | Enter prices for a model, ask, and open *What CAIRN did* and *Usage*. Set a budget of one dollar | The cost is near the provider's own figure | V0.13.77 to V0.13.79 |
| 15 | *Ask another model* under an answer | Both answers stand, each with its model | V0.13.81, V0.13.82 |
| 16 | Start a server with a new data folder, and open *CAIRN administration › Setup* | *Choose your AI* connects a key in two minutes | V0.13.83 |
| 17 | Start one with `REPOMEMO_AI_SETUP_FILE` | The connections are there, and nothing is added twice | V0.13.84 |
| 18 | Your company's cloud, by [the steps](../../docs/AI_PROVIDERS.md) | It answers; tell what differs from the page | V0.13.49 to V0.13.52 |
| 19 | LM Studio or vLLM, and an Ollama behind a key | They answer | V0.13.53 to V0.13.55 |
| 20 | `npm run cairn:eval` for each model you will use | A score for each; keep the ones that pass | All |

Give each row its ✅ and the day once its part has passed. One that fails gets a 🐞 row in the open line.
