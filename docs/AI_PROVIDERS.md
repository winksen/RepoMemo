# Connecting AI providers

> Added in V0.13.52. The list of providers, their keys and their abilities is in the [admin guide](ADMIN_GUIDE.md). This page has a part for each, then the ones that take more than a key.

## Each provider of the list

Choose it under **CAIRN administration › Models › Add connection**, paste the key, and use **Find models…** to add a model. For answers
take one that uses tools; test it, and turn it on for an organization.

<!-- providers: written by scripts/build-provider-table.mjs from crates/ai/providers.json -->
### Ollama

- **Key:** none, unless you put one in front of it. Its operator adds `127.0.0.1:11434`, or the host it really runs on, to `REPOMEMO_AI_ALLOWED_HOSTS`.
- **Connect:** choose **Ollama**. Address: `http://127.0.0.1:11434`.
- **Models for:** answers, tools, pictures, search vectors. Its [documentation](https://docs.ollama.com) names the current ones.
- **What leaves:** nothing, while it runs on your network.

### LM Studio

- **Key:** none, unless you put one in front of it. Its operator adds `127.0.0.1:1234`, or the host it really runs on, to `REPOMEMO_AI_ALLOWED_HOSTS`.
- **Connect:** choose **LM Studio**. Address: `http://127.0.0.1:1234/v1`.
- **Models for:** answers, tools, pictures, search vectors. Its [documentation](https://lmstudio.ai/docs) names the current ones.
- **What leaves:** nothing, while it runs on your network.

### vLLM

- **Key:** none, unless you put one in front of it. Its operator adds `127.0.0.1:8000`, or the host it really runs on, to `REPOMEMO_AI_ALLOWED_HOSTS`.
- **Connect:** choose **vLLM**. Address: `http://127.0.0.1:8000/v1`.
- **Models for:** answers, tools, pictures, search vectors. Its [documentation](https://docs.vllm.ai) names the current ones.
- **What leaves:** nothing, while it runs on your network.

### llama.cpp or LocalAI

- **Key:** none, unless you put one in front of it. Its operator adds `127.0.0.1:8080`, or the host it really runs on, to `REPOMEMO_AI_ALLOWED_HOSTS`.
- **Connect:** choose **llama.cpp or LocalAI**. Address: `http://127.0.0.1:8080/v1`.
- **Models for:** answers, tools, pictures, search vectors. Its [documentation](https://github.com/ggml-org/llama.cpp/tree/master/tools/server) names the current ones.
- **What leaves:** nothing, while it runs on your network.

### SGLang

- **Key:** none, unless you put one in front of it. Its operator adds `127.0.0.1:30000`, or the host it really runs on, to `REPOMEMO_AI_ALLOWED_HOSTS`.
- **Connect:** choose **SGLang**. Address: `http://127.0.0.1:30000/v1`.
- **Models for:** answers, tools, pictures, search vectors. Its [documentation](https://docs.sglang.ai) names the current ones.
- **What leaves:** nothing, while it runs on your network.

### Jan

- **Key:** none, unless you put one in front of it. Its operator adds `127.0.0.1:1337`, or the host it really runs on, to `REPOMEMO_AI_ALLOWED_HOSTS`.
- **Connect:** choose **Jan**. Address: `http://127.0.0.1:1337/v1`.
- **Models for:** answers, tools, pictures, search vectors. Its [documentation](https://jan.ai/docs) names the current ones.
- **What leaves:** nothing, while it runs on your network.

### Claude (Anthropic)

- **Key:** [make one here](https://platform.claude.com/settings/keys). Choose Create key, and give it to one workspace. It starts with `sk-ant-`.
- **Connect:** choose **Claude (Anthropic)**. Address: `https://api.anthropic.com/v1`.
- **Models for:** answers, tools, pictures. Its [documentation](https://platform.claude.com/docs) names the current ones.
- **What leaves:** Not used for training without your permission. Some models keep what is sent for 30 days. [Its terms](https://platform.claude.com/docs/en/manage-claude/api-and-data-retention), read on 2026-12-24.

### GPT (OpenAI)

- **Key:** [make one here](https://platform.openai.com/api-keys). Choose Create new secret key, in the project that pays for it. It starts with `sk-proj-` or `sk-svcacct-`.
- **Connect:** choose **GPT (OpenAI)**. Address: `https://api.openai.com/v1`.
- **Models for:** answers, tools, pictures, search vectors. Its [documentation](https://platform.openai.com/docs) names the current ones.
- **What leaves:** Not used for training unless you opt in. Kept for up to 30 days against abuse. [Its terms](https://developers.openai.com/api/docs/guides/your-data), read on 2026-12-24.

### Gemini (Google)

- **Key:** [make one here](https://aistudio.google.com/apikey). Choose Create API key, in a project with billing for private content. It starts with `AIza`.
- **Connect:** choose **Gemini (Google)**. Address: `https://generativelanguage.googleapis.com/v1beta/openai`.
- **Models for:** answers, tools, pictures, search vectors. Its [documentation](https://ai.google.dev/gemini-api/docs) names the current ones.
- **What leaves:** With billing: not used for training, kept for a limited time, in any country where Google works. [Its terms](https://aistudio.google.com/docs/terms), read on 2026-12-24. With a free key Google may use and read what is sent. Take a project with billing for anything private.

### Kimi (Moonshot AI)

- **Key:** [make one here](https://platform.kimi.ai/console/api-keys). Choose Create API key.
- **Connect:** choose **Kimi (Moonshot AI)**. Address: `https://api.moonshot.ai/v1`.
- **Models for:** answers, tools, pictures. Its [documentation](https://platform.kimi.ai/docs) names the current ones.
- **What leaves:** RepoMemo has not read its terms; read them before you confirm.

### Ollama Cloud

- **Key:** [make one here](https://ollama.com/settings/keys). Choose Add API key.
- **Connect:** choose **Ollama Cloud**. Address: `https://ollama.com/v1`.
- **Models for:** answers, tools, pictures. Its [documentation](https://docs.ollama.com/cloud) names the current ones.
- **What leaves:** RepoMemo has not read its terms; read them before you confirm.

### Mistral

- **Key:** [make one here](https://console.mistral.ai/api-keys). Choose Create new key.
- **Connect:** choose **Mistral**. Address: `https://api.mistral.ai/v1`.
- **Models for:** answers, tools, pictures, search vectors. Its [documentation](https://docs.mistral.ai) names the current ones.
- **What leaves:** RepoMemo has not read its terms; read them before you confirm.

### DeepSeek

- **Key:** [make one here](https://platform.deepseek.com/api_keys). Choose Create new API key.
- **Connect:** choose **DeepSeek**. Address: `https://api.deepseek.com`.
- **Models for:** answers, tools. Its [documentation](https://api-docs.deepseek.com) names the current ones.
- **What leaves:** Stored in China. Its policy, written for its apps, names training as a purpose, with a way to opt out. [Its terms](https://cdn.deepseek.com/policies/en-US/deepseek-privacy-policy.html), read on 2026-12-24.

### Groq

- **Key:** [make one here](https://console.groq.com/keys). Choose Create API Key. It starts with `gsk_`.
- **Connect:** choose **Groq**. Address: `https://api.groq.com/openai/v1`.
- **Models for:** answers, tools, pictures. Its [documentation](https://console.groq.com/docs) names the current ones.
- **What leaves:** Not kept, except up to 30 days in the United States to look into errors or abuse. [Its terms](https://console.groq.com/docs/your-data), read on 2026-12-24.

### Kimi, China (Moonshot AI)

- **Key:** [make one here](https://platform.moonshot.cn/console/api-keys). A key of the international platform does not work here.
- **Connect:** choose **Kimi, China (Moonshot AI)**. Address: `https://api.moonshot.cn/v1`.
- **Models for:** answers, tools, pictures. Its [documentation](https://platform.moonshot.cn/docs) names the current ones.
- **What leaves:** RepoMemo has not read its terms; read them before you confirm. What is sent goes to servers in China. Needed before a connection at this address can be on.

### Grok (xAI)

- **Key:** [make one here](https://console.x.ai). Choose API Keys, then Create API key. It starts with `xai-`.
- **Connect:** choose **Grok (xAI)**. Address: `https://api.x.ai/v1`.
- **Models for:** answers, tools, pictures. Its [documentation](https://docs.x.ai) names the current ones.
- **What leaves:** RepoMemo has not read its terms; read them before you confirm.

### Qwen (Alibaba Cloud)

- **Key:** [make one here](https://modelstudio.console.alibabacloud.com/ap-southeast-1/settings/api-key). A key works in its own region only: take one of Singapore.
- **Connect:** choose **Qwen (Alibaba Cloud)**. Address: `https://dashscope-intl.aliyuncs.com/compatible-mode/v1`.
- **Models for:** answers, tools, pictures, search vectors. Its [documentation](https://www.alibabacloud.com/help/en/model-studio) names the current ones.
- **What leaves:** RepoMemo has not read its terms; read them before you confirm.

### Qwen, United States (Alibaba Cloud)

- **Key:** [make one here](https://modelstudio.console.alibabacloud.com). A key works in its own region only: take one of Virginia.
- **Connect:** choose **Qwen, United States (Alibaba Cloud)**. Address: `https://dashscope-us.aliyuncs.com/compatible-mode/v1`.
- **Models for:** answers, tools, pictures. Its [documentation](https://www.alibabacloud.com/help/en/model-studio) names the current ones.
- **What leaves:** RepoMemo has not read its terms; read them before you confirm.

### Qwen, China (Alibaba Cloud)

- **Key:** [make one here](https://bailian.console.aliyun.com). A key works in its own region only: take one of Beijing.
- **Connect:** choose **Qwen, China (Alibaba Cloud)**. Address: `https://dashscope.aliyuncs.com/compatible-mode/v1`.
- **Models for:** answers, tools, pictures, search vectors. Its [documentation](https://help.aliyun.com/zh/model-studio) names the current ones.
- **What leaves:** RepoMemo has not read its terms; read them before you confirm. What is sent goes to servers in China. Needed before a connection at this address can be on.

### GLM (Z.ai)

- **Key:** [make one here](https://z.ai/manage-apikey/apikey-list). Choose Create a new API key.
- **Connect:** choose **GLM (Z.ai)**. Address: `https://api.z.ai/api/paas/v4`.
- **Models for:** answers, tools, pictures. Its [documentation](https://docs.z.ai) names the current ones.
- **What leaves:** RepoMemo has not read its terms; read them before you confirm.

### MiniMax

- **Key:** [make one here](https://platform.minimax.io/user-center/basic-information/interface-key). Choose Create new secret key.
- **Connect:** choose **MiniMax**. Address: `https://api.minimax.io/v1`.
- **Models for:** answers, tools, pictures. Its [documentation](https://platform.minimax.io/docs) names the current ones.
- **What leaves:** RepoMemo has not read its terms; read them before you confirm.

### Cohere

- **Key:** [make one here](https://dashboard.cohere.com/api-keys). A trial key is limited; take a production key for a team.
- **Connect:** choose **Cohere**. Address: `https://api.cohere.ai/compatibility/v1`.
- **Models for:** answers, tools, search vectors. Its [documentation](https://docs.cohere.com) names the current ones.
- **What leaves:** May be used for training unless you opt out. Deleted after 30 days. [Its terms](https://cohere.com/enterprise-data-commitments), read on 2026-12-24.

### Together AI

- **Key:** [make one here](https://api.together.ai/settings/api-keys). Choose Create key.
- **Connect:** choose **Together AI**. Address: `https://api.together.xyz/v1`.
- **Models for:** answers, tools, pictures, search vectors. Its [documentation](https://docs.together.ai) names the current ones.
- **What leaves:** Not used for training without your consent. What is kept depends on the account's settings. [Its terms](https://together.ai/privacy), read on 2026-12-24.

### Fireworks AI

- **Key:** [make one here](https://fireworks.ai/account/api-keys). Choose Create API key. It starts with `fw_`.
- **Connect:** choose **Fireworks AI**. Address: `https://api.fireworks.ai/inference/v1`.
- **Models for:** answers, tools, pictures, search vectors. Its [documentation](https://docs.fireworks.ai) names the current ones.
- **What leaves:** Open models: nothing is kept without your consent. [Its terms](https://docs.fireworks.ai/guides/security_compliance/data_handling), read on 2026-12-24.

### Cerebras

- **Key:** [make one here](https://cloud.cerebras.ai). Choose API Keys in the menu. It starts with `csk-`.
- **Connect:** choose **Cerebras**. Address: `https://api.cerebras.ai/v1`.
- **Models for:** answers, tools, pictures. Its [documentation](https://inference-docs.cerebras.ai) names the current ones.
- **What leaves:** Says that it keeps neither questions nor answers. Works in the United States and other countries. [Its terms](https://www.cerebras.ai/privacy-policy), read on 2026-12-24.

### Perplexity

- **Key:** [make one here](https://console.perplexity.ai/project/keys). Choose Create key. It starts with `pplx-`.
- **Connect:** choose **Perplexity**. Address: `https://api.perplexity.ai/orchestrator/v1`.
- **Models for:** answers, tools. Its [documentation](https://docs.perplexity.ai) names the current ones.
- **What leaves:** RepoMemo has not read its terms; read them before you confirm.

### Voyage AI

- **Key:** [make one here](https://dashboard.voyageai.com). Choose API keys. It has models for search only: type the name of one, such as voyage-4. It starts with `pa-`.
- **Connect:** choose **Voyage AI**. Address: `https://api.voyageai.com/v1`.
- **Models for:** search vectors. Its [documentation](https://docs.voyageai.com) names the current ones.
- **What leaves:** May be used for training unless you opt out. After that nothing is kept. [Its terms](https://docs.voyageai.com/docs/faq), read on 2026-12-24.

### Jina AI

- **Key:** [make one here](https://jina.ai/api-dashboard). Choose API key. It has models for search only: type the name of one, such as jina-embeddings-v5-text-small. It starts with `jina_`.
- **Connect:** choose **Jina AI**. Address: `https://api.jina.ai/v1`.
- **Models for:** search vectors. Its [documentation](https://docs.jina.ai) names the current ones.
- **What leaves:** Not used for training. Its terms say that they may be out of date since Elastic bought it. [Its terms](https://jina.ai/legal/), read on 2026-12-24.

### NVIDIA

- **Key:** [make one here](https://build.nvidia.com/settings/api-keys). Choose Generate API Key. It starts with `nvapi-`.
- **Connect:** choose **NVIDIA**. Address: `https://integrate.api.nvidia.com/v1`.
- **Models for:** answers, tools, pictures. Its [documentation](https://docs.api.nvidia.com) names the current ones.
- **What leaves:** RepoMemo has not read its terms; read them before you confirm.

### Hugging Face

- **Key:** [make one here](https://huggingface.co/settings/tokens). Allow the token to make calls to Inference Providers. It starts with `hf_`.
- **Connect:** choose **Hugging Face**. Address: `https://router.huggingface.co/v1`.
- **Models for:** answers, tools, pictures, search vectors. Its [documentation](https://huggingface.co/docs/inference-providers) names the current ones.
- **What leaves:** Keeps nothing of what it passes on. The company behind the model has terms of its own. [Its terms](https://huggingface.co/docs/inference-providers/security), read on 2026-12-24.

### OpenRouter

- **Key:** [make one here](https://openrouter.ai/settings/keys). Choose Create key. It starts with `sk-or-`.
- **Connect:** choose **OpenRouter**. Address: `https://openrouter.ai/api/v1`.
- **Models for:** answers, tools, pictures, search vectors. Its [documentation](https://openrouter.ai/docs) names the current ones.
- **What leaves:** Depends on the company behind the model. A setting of the account leaves out those that train. [Its terms](https://openrouter.ai/docs/features/privacy-and-logging), read on 2026-12-24.
<!-- /providers -->

## Company clouds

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

## Checking all of them before a release

`npm run console -- ai check --yes --json > ai-check.json` tries every connection and model that is on, with short questions of its own,
and keeps the answer. No text of a workspace is sent, and a cloud bills a few hundred tokens for each model. `npm run providers:reads`
lists the providers whose terms were read more than three months ago: read them again and change `crates/ai/providers.json`.

## When it does not work

| What you see | What to look at |
|---|---|
| The key is refused | It was copied in part or removed at the provider; or it belongs to another company, project or region |
| There is no credit left | Billing is not set up, or a limit of the account is reached. A subscription to a chat app is not credit for the API |
| Too many requests | The account is new and has low limits, or many files are embedded at once. RepoMemo waits and goes on by itself |
| The question is too long | The model reads less than the chat holds: start a new chat, or take a model that reads more |
| The provider is overloaded or cannot be reached | Its status page says so, or a firewall is in between. A fallback model answers meanwhile |
| The model does not use tools | It is not made for them, or its test was never run: run **Test** on the model |
| *The server only allows AI providers at …* | The host is not in `REPOMEMO_AI_ALLOWED_HOSTS`, or the server was not restarted |
| *The server rejected the key* | A token ran out, or the key belongs to another resource, project or region |
| The model is not found | Azure wants the deployment's name; Bedrock and Vertex AI want the maker in front |
| *The key file … could not be read* | The file's name, and whether the server's own user may read it |
| *The provider could not be reached* | The name does not resolve from the server, or a firewall or a proxy is in between |
