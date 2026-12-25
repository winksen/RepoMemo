# Connecting AI providers

> Added in V0.13.52. The list of providers, their keys and their abilities is in the [admin guide](ADMIN_GUIDE.md). This page is for the ones that take more than a key.

The steps below follow each company's documentation. None has been tried with an account by the maintainers yet; tell us what differs.

For each of them:

1. The server's operator adds the host to [`REPOMEMO_AI_ALLOWED_HOSTS`](DEVELOPMENT_COMMANDS.md), beside the ones in use, and restarts the server.
2. A CAIRN administrator adds a connection under **CAIRN administration › Models**, chooses **Other (OpenAI-compatible)**, and enters the address and the key.
3. They confirm that content leaves the network, add a model by its name, and test it. **A test of the connection may say that the server has no list of models.** That is normal here; the test of the model decides.

## Microsoft Azure

| | GPT and other models | Claude |
|---|---|---|
| Address | `https://<resource>.openai.azure.com/openai/v1` | `https://<resource>.services.ai.azure.com/anthropic/v1` |
| Host to allow | `<resource>.openai.azure.com:443` | `<resource>.services.ai.azure.com:443` |
| Model | The name of the deployment, not of the model | The same |
| Key | A key of the resource, from its page in the Foundry portal | The same |

- **Without a key:** an Entra ID token also works. It lasts about an hour, so have your own job write a fresh one into a file of [`REPOMEMO_AI_KEY_DIR`](DEVELOPMENT_COMMANDS.md) and enter `file:<name>` as the key.
- **Region:** the kind of deployment decides where a request is processed. A *Global* one may use any region; a *Data Zone* or regional one stays where its name says.
- **Filter:** Azure can refuse a question or an answer by its own content filter. CAIRN then says that the provider blocked it.

## Amazon Bedrock

| | Claude | Other models |
|---|---|---|
| Address | `https://bedrock-mantle.<region>.api.aws/anthropic/v1` | `https://bedrock-mantle.<region>.api.aws/v1` |
| Host to allow | `bedrock-mantle.<region>.api.aws:443` | The same |
| Model | With its maker in front, for example `anthropic.claude-sonnet-5-5` | As the Bedrock console names it |
| Key | An Amazon Bedrock API key | The same |

- **Which key:** AWS advises short-term keys, which last up to 12 hours, and long-term ones only to try it. Renew a short-term key into a file, as above. RepoMemo does not sign requests with AWS credentials.
- **Access:** the account needs access to the model, and the key's identity needs `bedrock-mantle:CallWithBearerToken` and `bedrock-mantle:CreateInference`.
- **Region:** it is in the address. A key works only in the region it was made in.

## Google Cloud

| | Gemini and other models of Vertex AI | Claude, managed by Anthropic |
|---|---|---|
| Address | `https://aiplatform.googleapis.com/v1/projects/<project>/locations/global/endpoints/openapi` | `https://claude.googleapis.com/v1/projects/<project>/locations/global/workspaces/<workspace>/invoke/v1` |
| Host to allow | `aiplatform.googleapis.com:443` | `claude.googleapis.com:443` |
| Model | With its maker in front, for example `google/gemini-3-flash` | The name Claude's own API uses |
| Key | An access token | The same |

- **Tokens only:** neither takes an API key, and a token lasts about an hour. Have a job write `gcloud auth print-access-token` into a file of the key folder, and enter `file:<name>`.
- **Region:** put a region in place of `global`, in the path and in front of the host, to keep Vertex AI there.
- **Not covered:** Claude as a partner model of Vertex AI, which has a different API.
- The Gemini API of Google AI Studio is another service, with a key: choose **Gemini** in the list.

## A gateway of your company

Enter its address, which ends in `/v1` for most. If it wants headers of its own, enter them as the key: `X-Team: ops; Authorization: Bearer …`. If it uses a certificate authority of your company, sits inside your network, or if clouds are reached only through a proxy, see `REPOMEMO_AI_CA_FILE`, `REPOMEMO_AI_INSIDE_HOSTS` and `REPOMEMO_AI_PROXY` in the [settings](DEVELOPMENT_COMMANDS.md).

## Setting up from a file

For a container, or a server without a browser, name a JSON file with [`REPOMEMO_AI_SETUP_FILE`](DEVELOPMENT_COMMANDS.md):

```json
[
  {
    "name": "Claude",
    "base_url": "https://api.anthropic.com/v1",
    "api_key": "file:claude",
    "leaves_my_network": true,
    "models": [{ "model_id": "claude-opus-5-6" }]
  },
  {
    "name": "Our Ollama",
    "kind": "ollama",
    "base_url": "http://ollama:11434",
    "models": [{ "model_id": "qwen3" }, { "model_id": "nomic-embed-text", "purpose": "embedding" }]
  }
]
```

- `leaves_my_network` is the confirmation an administrator gives on the page. Without it a cloud connection is added, turned off.
- Keep the key out of the file: `file:claude` is the file `claude` of `REPOMEMO_AI_KEY_DIR`.
- A connection is known by its name. One that is there is never changed, so remove it on the page to have it made again. One you delete
  comes back at the next start while the file names it.
- An organization then turns the models on, under **CAIRN administration › Organizations**.
- In the console, `ai list` shows what there is and `ai test <connection>` tries one.

## When it does not work

| What you see | What to look at |
|---|---|
| *The server only allows AI providers at …* | The host is not in `REPOMEMO_AI_ALLOWED_HOSTS`, or the server was not restarted |
| *The server rejected the key* | A token ran out, or the key belongs to another resource, project or region |
| The model is not found | Azure wants the deployment's name; Bedrock and Vertex AI want the maker in front |
| *The key file … could not be read* | The file's name, and whether the server's own user may read it |
| *The provider could not be reached* | The name does not resolve from the server, or a firewall or a proxy is in between |
