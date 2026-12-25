# RepoMemo releases: 0.13 (any AI provider)

> **Current:** `V0.13.47` (2026-12-25) · **Next:** the first 🔜 row below

> **Theme:** A person, a team or a company connects the AI they already pay for, sees what leaves and what it costs, and gets the same CAIRN from every one of them · **Related:** [Roadmap](ROADMAP.md#the-lines-from-012-to-10) · [Plan to 1.0](plans/2026-12-23-road-to-1.0.md) · [Commit standard](../COMMIT_AND_RELEASE_BLUEPRINT.md)

**Why:** Only Ollama, OpenRouter and a generic OpenAI-compatible server are offered. The Claude, GPT and Gemini APIs each differ from that generic shape in ways that lose caching, reasoning, documents or tool calls, and nothing in the product names them, prices them or checks them.

**Status:** proposed on 2026-12-23. One commit per row, named `v0.13.N Title`. Read the code before building a row: if its *done when* already holds, mark it dropped and say so. Split a row that is too large and renumber only unshipped rows. Each built row sets the product version to its own number and updates the changelog, this index, the roadmap and the guides in the same commit.

**Tracks:** DJ. One list of providers (V0.13.1 to V0.13.12) · DK. Claude (V0.13.13 to V0.13.27, V0.13.48 to V0.13.50) · DL. GPT (V0.13.28 to V0.13.40, V0.13.51) · DR. The same from every provider (V0.13.41, V0.13.43 to V0.13.45, V0.13.84 to V0.13.101) · DM. Gemini (V0.13.42, V0.13.46, V0.13.52 to V0.13.56) · DO. More providers (V0.13.47, V0.13.58 to V0.13.60) · DN. Kimi (V0.13.57) · DP. Company clouds (V0.13.61 to V0.13.73) · DQ. Servers you run (V0.13.74 to V0.13.83) · DS. Embeddings, reranking and speech (V0.13.102 to V0.13.115) · DT. Keys (V0.13.116 to V0.13.127) · DU. What leaves, and who decides (V0.13.128 to V0.13.143) · DV. What it costs (V0.13.144 to V0.13.156) · DW. Choosing a model (V0.13.157 to V0.13.167) · DX. Set up in minutes (V0.13.168 to V0.13.177) · DY. Proven (V0.13.178 to V0.13.186) · DZ. Closing (V0.13.187 to V0.13.189).

**What 0.12 left:** its rows are built and wait for [the walkthrough](technical/walkthrough-0.12.md); nothing of it holds up this line.

**Merged rows:** on 2026-12-25 rows that are one change for several providers became one row: reasoning, reused prompt parts, blocked answers and waiting (from Gemini, Kimi and the shared track), and the presets of fourteen providers. Dropped because they held: the presets of Gemini, Mistral, DeepSeek and Groq (V0.12.11), Kimi's pictures and context size (V0.13.8) and settings learned from a refusal (V0.12.8).

**Entry:** V0.12.8 to V0.12.12 have shipped, so the common providers already answer through the generic connection.

**Exit:** CAIRN's evaluation passes with Claude, GPT, Gemini, Kimi, one other cloud model and one local model; each person sees where content goes and what it cost; and a server that allows no cloud provider reaches none.

**Scope control:** Local stays the default and complete without a key. A provider is a row of data unless its API needs its own adapter. No provider is preferred, resold or paid through RepoMemo. Provider-side agents, web search and hosted tools stay off.

**Type:** ✨ Feature · 🔧 Enhancement · 🐞 Fix · 🔒 Security · 📘 Update (docs, process, evidence, release).
**Status:** ✅ shipped (with date) · 🧪 built, not validated · 🔄 in progress · 🔜 planned.

## Every release

| Release | Status | Track | Type | Area | What changes | Done when |
|---|---|---|---|---|---|---|
| **V0.13.0** | 🧪 2026-12-25 | DJ. One list of providers | 📘 | The line opens | Read this index against the code, drop rows that already hold, take the decisions below and record what the 0.12 line left | Every row still describes a gap in the code, and each decision has its date |
| **V0.13.1** | 🧪 2026-12-25 | DJ. One list of providers | 🔧 | Provider list in one file | Hold name, address, wire format, key page, documentation, models and abilities of each provider as data the server and client share | Adding a compatible provider changes one file |
| **V0.13.2** | 🧪 2026-12-25 | DJ. One list of providers | 🔧 | Connection remembers its provider | Say which provider a connection goes to. Narrowed: the address says it, so nothing is stored and earlier connections say it too | A Kimi connection says Kimi, not *OpenAI-compatible* |
| **V0.13.3** | 🧪 2026-12-25 | DJ. One list of providers | ✨ | Provider picker | Show who runs each provider and local or cloud, with search. Narrowed: names only, since a mark is its owner's | A person finds theirs in one look and by keyboard |
| **V0.13.4** | 🧪 2026-12-25 | DJ. One list of providers | 🔧 | Only what the provider needs | Ask for a key, and for an address, region or project only where one is needed | Claude, GPT, Gemini and Kimi need one field |
| **V0.13.5** | 🧪 2026-12-25 | DJ. One list of providers | 🔧 | Link to where keys are made | Open the provider's key page beside the field with what to choose there | A first key takes no search |
| **V0.13.6** | 🧪 2026-12-25 | DJ. One list of providers | 🔧 | Key checked while typing | Recognise the shape of a key and say when it belongs to another provider | An OpenAI key in the Claude field is named as such |
| **V0.13.7** | 🧪 2026-12-25 | DJ. One list of providers | 🔧 | Connection test says what works | Test a short answer, tools and pictures, each with its result. The key and the list are tested on the connection | A key without access to a model says that |
| **V0.13.8** | 🧪 2026-12-25 | DJ. One list of providers | 🔧 | Models listed with their abilities | Read the model list and show context, tools, pictures and reasoning where the provider gives them | No ability is typed by hand when the provider says it |
| **V0.13.9** | 🧪 2026-12-25 | DJ. One list of providers | 🔧 | New and retired models noticed | Compare the list weekly and say which model in use is gone. Narrowed: providers do not list a date | A chosen model that is no longer listed is named to the administrators |
| **V0.13.10** | 🧪 2026-12-25 | DJ. One list of providers | 🔧 | Unknown models allowed | Accept a model the list does not name, with defaults and a note | A model released today can be used today |
| **V0.13.11** | 🧪 2026-12-25 | DJ. One list of providers | 🔧 | Marks and names used rightly | Use each provider's name only to say where a connection goes, with no logo. Narrowed with V0.13.3 | The guide says so |
| **V0.13.12** | 🧪 2026-12-25 | DJ. One list of providers | 📘 | What each provider supports | Generate the table of providers and abilities from the file | The documentation cannot disagree with the product |
| **V0.13.13** | 🧪 2026-12-25 | DK. Claude | ✨ | Claude: its own adapter | Speak the Messages API with its key header, version and system field | A chat with tools runs from question to answer |
| **V0.13.14** | 🧪 2026-12-25 | DK. Claude | 🔧 | Claude: tools | Run a call only when the reply that holds it is whole. Narrowed: definitions, results and several calls at once came with V0.13.13 | A call that was cut off is not run |
| **V0.13.15** | 🧪 2026-12-25 | DK. Claude | 🔧 | Claude: reasoning kept in a run | Send reasoning blocks back unchanged while a tool loop goes on | A ten-step run is never refused for a changed block |
| **V0.13.16** | 🧪 2026-12-25 | DK. Claude | 🐞 | Claude: trimmed history | Drop reasoning from turns whose earlier text CAIRN shortened, since a changed prefix is refused | A long chat that is compacted keeps answering |
| **V0.13.17** | 🧪 2026-12-25 | DK. Claude | 🔧 | Claude: effort | Ask for little effort in CAIRN's own small steps, where the model lists the level, and leave the default alone. Narrowed: a run has no quick or careful mode to map | Choosing a tool and ranking passages ask for it, an answer does not |
| **V0.13.18** | 🧪 2026-12-25 | DK. Claude | 🔧 | Claude: no sampling settings | Leave temperature and similar out for models that refuse them | No request fails for a setting nobody chose |
| **V0.13.19** | 🧪 2026-12-25 | DK. Claude | 🔧 | Claude: reused prompt parts | Mark the stable start of a prompt for caching and record what was read from it | A second question in a chat costs less and usage shows it |
| **V0.13.20** | 🧪 2026-12-25 | DK. Claude | 🔧 | Claude: answers in a shape | Use its structured output where CAIRN needs JSON: choosing a tool and ranking passages. Narrowed: proposals are tool calls | Both parse without a repair step |
| **V0.13.21** | 🧪 2026-12-25 | DK. Claude | 🔧 | Claude: pictures | Send pictures within its size and kind limits. Narrowed: the server has nothing that makes a picture smaller | A diagram is described and an oversize one is refused with what to do |
| **V0.13.22** | 🧪 2026-12-25 | DK. Claude | 🔧 | Claude: streaming | Read text, tool input and reasoning as they arrive. Narrowed: the chat shows an answer when it is whole, for every provider | A long reply is not lost to a silent connection and a cut stream ends cleanly |
| **V0.13.23** | 🧪 2026-12-25 | DK. Claude | 🔧 | Claude: why it stopped | Tell finished, too long, refused and paused apart | A refusal is shown as one, never as an empty answer |
| **V0.13.24** | 🧪 2026-12-25 | DK. Claude | 🔧 | Claude: limits and overload | Honour its wait times and show them | A busy hour slows a run instead of failing it |
| **V0.13.25** | 🧪 2026-12-25 | DK. Claude | 🔧 | Claude: count before sending | Ask for the exact token count when a prompt is near the limit | No request is refused for size |
| **V0.13.26** | 🧪 2026-12-25 | DK. Claude | 🔧 | Claude: model list | Read limits and abilities from its models endpoint | A new model appears with the right context size |
| **V0.13.27** | 🧪 2026-12-25 | DK. Claude | 🔧 | Claude: workspace keys | Send the workspace a key needs when it is scoped to an organization | Such a key works with one more field |
| **V0.13.28** | 🧪 2026-12-25 | DL. GPT | ✨ | GPT: the Responses API | Speak the Responses API for OpenAI's own models | Reasoning and tools work together, which Chat Completions no longer allows on new models |
| **V0.13.29** | 🧪 2026-12-25 | DL. GPT | 🔧 | GPT: state kept here | Send the conversation each time and ask the provider not to store it | No run depends on a conversation kept elsewhere |
| **V0.13.30** | 🧪 2026-12-25 | DL. GPT | 🔧 | GPT: reasoning kept in a run | Return the encrypted reasoning items while a tool loop goes on | Quality of long runs holds without provider storage |
| **V0.13.31** | 🧪 2026-12-25 | DL. GPT | 🔧 | GPT: tools with strict arguments | Mark tool schemas strict where they qualify | Arguments match the schema of a tool that qualifies; the server checks them all |
| **V0.13.32** | 🧪 2026-12-25 | DL. GPT | 🔧 | GPT: effort and length | Ask for little effort in CAIRN's own small steps and leave the default alone. Narrowed: a run has no quick or careful mode to map | Choosing a tool and ranking passages ask for it, an answer does not |
| **V0.13.33** | 🧪 2026-12-25 | DL. GPT | 🔧 | GPT: answers in a shape | Use its structured output where CAIRN needs JSON: choosing a tool and ranking passages. Narrowed: proposals are tool calls | Both parse without a repair step |
| **V0.13.34** | 🧪 2026-12-25 | DL. GPT | 🔧 | GPT: pictures | Send pictures of the kinds it reads. Narrowed: PDF pages wait for V0.13.48 | A diagram is described and another kind is refused with its name |
| **V0.13.35** | 🧪 2026-12-25 | DL. GPT | 🔧 | GPT: reused prompt parts | Keep the stable start first and record cached tokens | Usage shows them |
| **V0.13.36** | 🧪 2026-12-25 | DL. GPT | 🔧 | GPT: streaming | Read its events. Narrowed: the chat shows an answer when it is whole, for every provider | A long reply is not lost to a silent connection and a cut stream ends cleanly |
| **V0.13.37** | 🧪 2026-12-25 | DL. GPT | 🔧 | GPT: refusals and filters | Show a refusal or a filtered answer as what it is | Neither is an empty bubble |
| **V0.13.38** | 🧪 2026-12-25 | DL. GPT | 🔧 | GPT: limits | Wait for the time it names when it is busy. Narrowed: chat and indexing are not yet given shares of a limit | A run goes on after a short wait |
| **V0.13.39** | 🧪 2026-12-25 | DL. GPT | 🔧 | GPT: organization and project | Send them when a key needs them | Such a key works with one more field |
| **V0.13.40** | 🧪 2026-12-25 | DL. GPT | 🔧 | GPT: older style kept | Keep Chat Completions for every compatible server | No existing connection changes |
| **V0.13.41** | 🧪 2026-12-25 | DR. The same from every provider | 🐞 | Reasoning kept in a run, for every provider | Send reasoning back with the calls it led to, as DeepSeek, Gemini and Kimi ask; it was so for Claude and GPT only | A run of several steps goes on with each of them, and another model never gets it |
| **V0.13.42** | 🧪 2026-12-25 | DM. Gemini | 🔧 | Gemini: effort and answers in a shape | Ask for little effort in CAIRN's own small steps and hold them to their JSON shape | Both are in the request, and a model that refuses one is asked once more without it |
| **V0.13.43** | 🧪 2026-12-25 | DR. The same from every provider | 🔧 | Reused prompt parts, for every provider | Read how much of the prompt the provider still had, under the three names in use | The steps of a run say it for Gemini, Kimi, DeepSeek, Groq and OpenRouter too |
| **V0.13.44** | 🧪 2026-12-25 | DR. The same from every provider | 🔧 | Why an answer stopped, for every provider | Say that a filter stopped an answer or that it was cut off | No empty or half answer without its reason |
| **V0.13.45** | 🧪 2026-12-25 | DR. The same from every provider | 🔧 | Waiting that behaves, for every cloud provider | Wait for the time a busy provider names, a minute at most, before the fallback | A new account's low limit slows a run instead of failing it |
| **V0.13.46** | 🧪 2026-12-25 | DM. Gemini | 🔒 | Gemini: free and paid keys | Say that a free key lets Google use what is sent | The warning stands beside the confirmation before the key is on |
| **V0.13.47** | 🧪 2026-12-25 | DO. More providers | ✨ | More providers and regions | Add xAI, Qwen, GLM, MiniMax, Cohere, Together, Fireworks, Cerebras, Perplexity, NVIDIA and Hugging Face, and the addresses in China for Kimi and Qwen | Each is one entry of the list, and its address was tried without a key |
| **V0.13.48** | 🔜 | DK. Claude | 🔧 | Claude: PDF pages | Send the pages themselves when a question is about a scan or a drawing | A question on a scanned page is answered with its page |
| **V0.13.49** | 🔜 | DK. Claude | 🔧 | Claude: citations | Map its citations to passages when evidence is sent as documents | Each points to the same line CAIRN's own would |
| **V0.13.50** | 🔜 | DK. Claude | 🔧 | Claude: work without hurry | Use batches for file briefs and digests when nobody waits | A night of briefs costs half and arrives by morning |
| **V0.13.51** | 🔜 | DL. GPT | 🔧 | GPT: work without hurry | Use its batch or flexible tier for background work | The cost of a night of briefs falls and is recorded |
| **V0.13.52** | 🔜 | DM. Gemini | 📘 | Gemini: compatible or its own | Run CAIRN's evaluation on the compatible address and record tool use over many turns | The choice is written with its figures |
| **V0.13.53** | 🔜 | DM. Gemini | ✨ | Gemini: its own adapter | Speak its native API if the evaluation shows the compatible one is worse | The evaluation gains what the decision says, or the row is dropped |
| **V0.13.54** | 🔜 | DM. Gemini | 🔧 | Gemini: long context used well | Let a workspace choose more evidence for models that take it | A question over forty files reads them all, with the cost shown first |
| **V0.13.55** | 🔜 | DM. Gemini | 🔧 | Gemini: pictures and pages | Send pictures and PDF pages within its limits | A scan is answered with its page |
| **V0.13.56** | 🔜 | DM. Gemini | 🔧 | Gemini: sound and video | Send a recording for a transcript when the workspace allows it | A meeting recording becomes a searchable transcript |
| **V0.13.57** | 🔜 | DN. Kimi | 🔧 | Kimi: tools over many turns | Test its tool calling and reasoning across a long run | The evaluation passes or the gap is written down |
| **V0.13.58** | 🔜 | DO. More providers | 🔧 | OpenRouter: provider choice | Let an administrator limit which companies and regions OpenRouter may route to and refuse those that keep data | The rule is sent on every request and shown on the connection |
| **V0.13.59** | 🔜 | DO. More providers | 🔧 | OpenRouter: sign in instead of a key | Connect through its sign-in for one person | A key is made without copying it |
| **V0.13.60** | 🔜 | DO. More providers | 🔧 | OpenRouter: free models named | Mark free models and their limits | Nobody takes one for a team by surprise |
| **V0.13.61** | 🔜 | DP. Company clouds | ✨ | Azure: connection | Connect to an Azure OpenAI or Foundry resource with its address, deployment and key | A deployment name works as the model |
| **V0.13.62** | 🔜 | DP. Company clouds | ✨ | Azure: Entra sign-in | Use a service principal or managed identity instead of a key | No key is stored and the token renews itself |
| **V0.13.63** | 🔜 | DP. Company clouds | 🔧 | Azure: content filters | Show what its filter stopped and why | A filtered answer is explained |
| **V0.13.64** | 🔜 | DP. Company clouds | 🔧 | Azure: Claude in Foundry | Reach Claude there with the Claude adapter | The same evaluation passes |
| **V0.13.65** | 🔜 | DP. Company clouds | ✨ | Bedrock: connection | Reach models on Amazon Bedrock with signed requests and a region | Claude and one other model answer |
| **V0.13.66** | 🔜 | DP. Company clouds | ✨ | Bedrock: role instead of keys | Use the machine's role or an assumed role | No key is stored |
| **V0.13.67** | 🔜 | DP. Company clouds | 🔧 | Bedrock: region kept | Refuse routing outside the chosen geography | A European profile never leaves it, and the test proves the address |
| **V0.13.68** | 🔜 | DP. Company clouds | ✨ | Google Cloud: connection | Reach Gemini and Claude on Google Cloud with a project and region | Both answer |
| **V0.13.69** | 🔜 | DP. Company clouds | ✨ | Google Cloud: workload identity | Use the machine's identity instead of a key file | No key file is stored |
| **V0.13.70** | 🔜 | DP. Company clouds | 🔧 | Private addresses to a cloud | Support private endpoints and a company's own certificate authority | A private link address answers and public addresses stay refused |
| **V0.13.71** | 🔜 | DP. Company clouds | 🔧 | Gateways | Connect to a company's AI gateway with its own headers | Two header names and values can be added, and values are secret |
| **V0.13.72** | 🔜 | DP. Company clouds | 🔧 | LiteLLM and similar | Test a self-run gateway in front of several providers | Models, tools and usage arrive as from the provider |
| **V0.13.73** | 🔜 | DP. Company clouds | 🔧 | Local or cloud, said by a person | Let an administrator mark a company address as inside the network | The mark is recorded with who set it and shown beside the address |
| **V0.13.74** | 🔜 | DQ. Servers you run | 🔧 | LM Studio: preset | Fill in the usual address of LM Studio and test tools, pictures and embeddings | The recorded conversation passes the contract test |
| **V0.13.75** | 🔜 | DQ. Servers you run | 🔧 | vLLM: preset | Fill in the usual address of vLLM and test tools, pictures and embeddings | The recorded conversation passes the contract test |
| **V0.13.76** | 🔜 | DQ. Servers you run | 🔧 | llama.cpp: preset | Fill in the usual address of the llama.cpp server and test tools, pictures and embeddings | The recorded conversation passes the contract test |
| **V0.13.77** | 🔜 | DQ. Servers you run | 🔧 | SGLang: preset | Fill in the usual address of SGLang and test tools, pictures and embeddings | The recorded conversation passes the contract test |
| **V0.13.78** | 🔜 | DQ. Servers you run | 🔧 | LocalAI: preset | Fill in the usual address of LocalAI and test tools, pictures and embeddings | The recorded conversation passes the contract test |
| **V0.13.79** | 🔜 | DQ. Servers you run | 🔧 | Jan: preset | Fill in the usual address of Jan and test tools, pictures and embeddings | The recorded conversation passes the contract test |
| **V0.13.80** | 🔜 | DQ. Servers you run | 🔧 | Ollama: cloud models named | Tell models Ollama runs in its cloud from those on the machine | A cloud model needs the same confirmation as any cloud provider |
| **V0.13.81** | 🔜 | DQ. Servers you run | 🔧 | Ollama behind a key | Accept a key for an Ollama server behind a proxy | A protected server on the network works |
| **V0.13.82** | 🔜 | DQ. Servers you run | 🔧 | Ollama: reasoning and shapes | Use its reasoning switch and structured output where a model has them | Proposals parse without repair on three local models |
| **V0.13.83** | 🔜 | DQ. Servers you run | 🔧 | Found on the network | Offer servers answering on this machine's usual ports | One click connects LM Studio |
| **V0.13.84** | 🔜 | DR. The same from every provider | 🔧 | One conversation shape | Carry text, tools, pictures, documents and reasoning in one internal form each adapter translates | The loop knows no provider's name |
| **V0.13.85** | 🔜 | DR. The same from every provider | 🔧 | One set of settings | Offer quick, normal and careful everywhere and translate or leave out what a model refuses | No provider setting is shown to a person who asks a question |
| **V0.13.86** | 🔜 | DR. The same from every provider | 🔧 | Output limit named rightly | Use the limit field each provider expects | Long answers are not cut at a default |
| **V0.13.87** | 🔜 | DR. The same from every provider | 🔧 | One set of errors | Turn each provider's errors into the same few with what to do next | Wrong key, no credit, limit, too long, refused, overloaded and unreachable each have a sentence |
| **V0.13.88** | 🔜 | DR. The same from every provider | 🔧 | No credit left | Tell an empty balance from a wrong key | The message names the provider's billing page |
| **V0.13.89** | 🔜 | DR. The same from every provider | 🔧 | Limits shared between runs | Pace requests by connection across chat, briefs and embeddings | Chat goes first and nothing is refused |
| **V0.13.90** | 🔜 | DR. The same from every provider | 🔧 | Streams that stall | End a stream that says nothing for a time and offer to go on | A stalled provider never holds a run |
| **V0.13.91** | 🔜 | DR. The same from every provider | 🔧 | Stopping really stops | Close the provider's request when a person stops a run | The provider bills nothing after it |
| **V0.13.92** | 🔜 | DR. The same from every provider | 🔧 | Tool names and schemas fitted | Rename and simplify tool schemas to each provider's rules | Every tool of CAIRN is accepted by every adapter |
| **V0.13.93** | 🔜 | DR. The same from every provider | 🔧 | Tool results in the right place | Keep results next to their calls through compaction and fallback | No provider refuses a conversation for its order |
| **V0.13.94** | 🔜 | DR. The same from every provider | 🔧 | Change model in a chat | Carry a conversation to another provider without what only the first can read | A chat moves from Claude to Kimi and goes on |
| **V0.13.95** | 🔜 | DR. The same from every provider | 🔧 | Fallback across providers | Fall back to another provider's model, only where the workspace allows both | The run says which model answered and why |
| **V0.13.96** | 🔜 | DR. The same from every provider | 🔧 | Fallback order | Let an administrator order several fallbacks | Two outages in a row still answer |
| **V0.13.97** | 🔜 | DR. The same from every provider | 🔧 | Unsupported said first | Say before sending when a model cannot take a picture, a file or tools, and offer one that can | No failed request is needed to learn it |
| **V0.13.98** | 🔜 | DR. The same from every provider | 🔧 | Local model for small jobs | Send titles, sorting and short briefs to a small or local model | Their share of the cost is shown |
| **V0.13.99** | 🔜 | DR. The same from every provider | 🔧 | Proxy for AI traffic | Use a set proxy for cloud providers only | Local servers stay direct |
| **V0.13.100** | 🔜 | DR. The same from every provider | 🔧 | Request identifier kept | Record the provider's request number with a failure | Support at the provider can find it |
| **V0.13.101** | 🔜 | DR. The same from every provider | 🔧 | Same tools, same rights | Prove a cloud model gets no tool or file a local one would not | The permission tests run on each adapter |
| **V0.13.102** | 🔜 | DS. Embeddings, reranking and speech | 🔧 | Embeddings chosen apart | Choose the embedding connection separately from chat | Claude or Kimi for chat with a local model for search works |
| **V0.13.103** | 🔜 | DS. Embeddings, reranking and speech | 🔧 | Embeddings from OpenAI | Add OpenAI's embedding models with batch size, dimensions and the query and document forms | A workspace is embedded and the benchmark records its relevance and cost |
| **V0.13.104** | 🔜 | DS. Embeddings, reranking and speech | 🔧 | Embeddings from Gemini | Add Gemini's embedding models with batch size, dimensions and the query and document forms | A workspace is embedded and the benchmark records its relevance and cost |
| **V0.13.105** | 🔜 | DS. Embeddings, reranking and speech | 🔧 | Embeddings from Voyage | Add Voyage AI, which Claude's documentation points to with batch size, dimensions and the query and document forms | A workspace is embedded and the benchmark records its relevance and cost |
| **V0.13.106** | 🔜 | DS. Embeddings, reranking and speech | 🔧 | Embeddings from Cohere | Add Cohere's embedding models with batch size, dimensions and the query and document forms | A workspace is embedded and the benchmark records its relevance and cost |
| **V0.13.107** | 🔜 | DS. Embeddings, reranking and speech | 🔧 | Embeddings from Mistral | Add Mistral's embedding models with batch size, dimensions and the query and document forms | A workspace is embedded and the benchmark records its relevance and cost |
| **V0.13.108** | 🔜 | DS. Embeddings, reranking and speech | 🔧 | Embeddings from Jina | Add Jina's embedding models with batch size, dimensions and the query and document forms | A workspace is embedded and the benchmark records its relevance and cost |
| **V0.13.109** | 🔜 | DS. Embeddings, reranking and speech | 🔧 | Rerankers from providers | Use Cohere, Voyage or Jina to rerank when chosen | The benchmark records the gain and the added time |
| **V0.13.110** | 🔜 | DS. Embeddings, reranking and speech | 🔧 | Shorter vectors | Offer reduced dimensions where a model supports them | Memory falls and the loss is recorded |
| **V0.13.111** | 🔜 | DS. Embeddings, reranking and speech | 🔧 | Cost before embedding | Show tokens, price and time before a workspace is embedded in a cloud | The estimate is within a fifth of the result |
| **V0.13.112** | 🔜 | DS. Embeddings, reranking and speech | 🔧 | Limits while embedding | Pace a first embedding to the provider's limit and resume after a stop | A 100,000-file workspace finishes on a small account |
| **V0.13.113** | 🔜 | DS. Embeddings, reranking and speech | 🔧 | Changing provider, one step | Re-embed in the background and switch when done | Search works during the change |
| **V0.13.114** | 🔜 | DS. Embeddings, reranking and speech | 🔧 | Speech from a provider | Send recordings to a chosen transcription model where allowed | The transcript carries times and speakers where given |
| **V0.13.115** | 🔜 | DS. Embeddings, reranking and speech | 🔧 | Text from pictures by a provider | Use a cloud model for scans when a workspace prefers it to local recognition | The file says which one read it |
| **V0.13.116** | 🔜 | DT. Keys | ✨ | Your own key | Let a person add their own key in Settings when the workspace allows it | Their questions use it, nobody else's do and no administrator can read it |
| **V0.13.117** | 🔜 | DT. Keys | 🔧 | Workspace key | Let a workspace's owners hold a key of their own | Its use is billed to it alone |
| **V0.13.118** | 🔜 | DT. Keys | 🔧 | Organization keys | Offer connections to chosen workspaces from the organization | A workspace uses it without seeing the key |
| **V0.13.119** | 🔜 | DT. Keys | 🔧 | Which key was used | Show it on a run and in usage | A person knows who pays |
| **V0.13.120** | 🔜 | DT. Keys | 🔧 | Keys from files and variables | Read a connection's key from a secret file or variable | A container deployment stores no key in the database |
| **V0.13.121** | 🔜 | DT. Keys | 🔧 | Change a key without a stop | Add the new key, test it, then retire the old | No run fails during the change |
| **V0.13.122** | 🔜 | DT. Keys | 🔧 | Keys that expire | Remind before a known end date | The reminder comes a week early |
| **V0.13.123** | 🔜 | DT. Keys | 🔧 | Keys that stopped working | Pause a connection after repeated refusals and tell who can fix it | One notice, not one per run |
| **V0.13.124** | 🔜 | DT. Keys | 🔧 | Key never shown or logged | Check logs, errors, exports, backups and support files for any key | A planted key appears in none |
| **V0.13.125** | 🔜 | DT. Keys | 🔧 | Key bound to its address | Refuse to send a key to an address it was not saved for, presets included | Changing the address asks for the key again |
| **V0.13.126** | 🔜 | DT. Keys | 🔧 | Keys on the personal edition | Keep them in the system's credential store | The database file holds none |
| **V0.13.127** | 🔜 | DT. Keys | 🔧 | Leaving takes the key along | Delete a person's keys when their account ends | A test finds none after it |
| **V0.13.128** | 🔜 | DU. What leaves, and who decides | 🔧 | Where this goes, before asking | Show the provider and whether it is local or cloud beside the question box | A person never has to open settings to know |
| **V0.13.129** | 🔜 | DU. What leaves, and who decides | ✨ | See what was sent | Show the exact text and files a run sent to a provider | The view matches the request, with secrets masked |
| **V0.13.130** | 🔜 | DU. What leaves, and who decides | ✨ | Workspace rule for AI | Choose no AI, local only, chosen providers or any, by workspace | The server refuses the rest, whatever a client asks |
| **V0.13.131** | 🔜 | DU. What leaves, and who decides | ✨ | Files that never leave | Mark a file, folder or label as never sent to a cloud provider | Search still finds it here and a cloud run says something was left out |
| **V0.13.132** | 🔜 | DU. What leaves, and who decides | 🔧 | Local only wins | Make the strictest rule of organization, workspace, file and person the one that counts | Sixteen combinations are tested |
| **V0.13.133** | 🔜 | DU. What leaves, and who decides | 🔧 | Personal details masked | Offer to mask names, addresses and numbers before sending and restore them in the answer | The provider sees placeholders and the reader sees names |
| **V0.13.134** | 🔜 | DU. What leaves, and who decides | 🔧 | Masking explained | Say what was masked in a run | The count and kinds are shown, never the values |
| **V0.13.135** | 🔜 | DU. What leaves, and who decides | 🔧 | Provider terms at hand | Show whether a provider trains on or keeps what is sent, with a link and the date it was read | Each provider of the list has an entry |
| **V0.13.136** | 🔜 | DU. What leaves, and who decides | 🔧 | No training asked for | Send each provider's opt-out where the API has one | The request shows it |
| **V0.13.137** | 🔜 | DU. What leaves, and who decides | 🔧 | Region shown | Show where a provider processes data where it says so | An administrator can sort by it |
| **V0.13.138** | 🔜 | DU. What leaves, and who decides | 🔧 | Confirmation renewed | Ask again when a connection's provider, address or terms change | An old confirmation never covers a new destination |
| **V0.13.139** | 🔜 | DU. What leaves, and who decides | 🔧 | Cloud use in the audit log | Record connections, confirmations, rule changes and the first use by workspace | An auditor answers *who allowed this* in one filter |
| **V0.13.140** | 🔜 | DU. What leaves, and who decides | 🔧 | Cut off in one action | Stop all cloud AI on the server at once | Running requests end and nothing new leaves |
| **V0.13.141** | 🔜 | DU. What leaves, and who decides | 🔧 | Guests and cloud AI | Choose whether guests may ask a cloud model | The default is no |
| **V0.13.142** | 🔜 | DU. What leaves, and who decides | 🔧 | Instructions inside files | Test that text in a file cannot send content to another provider or address | The injection set passes on each adapter |
| **V0.13.143** | 🔜 | DU. What leaves, and who decides | 📘 | Data protection notes | Write what an administrator needs for a data protection review of cloud AI | The page covers purpose, data, recipients, retention and rights |
| **V0.13.144** | 🔜 | DV. What it costs | 🔧 | Prices of models | Ship a dated price list with input, output, cached and batch prices, editable by an administrator | Every model of the list has a price or says unknown |
| **V0.13.145** | 🔜 | DV. What it costs | 🔧 | Cost of an answer | Show it on the run when a price is known | It matches the provider's invoice within a cent on a test month |
| **V0.13.146** | 🔜 | DV. What it costs | 🔧 | Cost before a long run | Estimate and ask above a chosen amount | A research run over forty files asks first |
| **V0.13.147** | 🔜 | DV. What it costs | 🔧 | Budgets in money | Add money to today's limits by person, workspace and server | The run that would pass the limit is refused with a clear sentence |
| **V0.13.148** | 🔜 | DV. What it costs | 🔧 | Budget warnings | Tell the person and the owner at half, four fifths and the end | Each comes once |
| **V0.13.149** | 🔜 | DV. What it costs | 🔧 | What happens at the end | Choose stop, local model or ask an administrator | Each choice is tested |
| **V0.13.150** | 🔜 | DV. What it costs | 🔧 | Usage by provider and model | Show tokens, cached share, cost, time and failures by day | An administrator sees which ability costs most |
| **V0.13.151** | 🔜 | DV. What it costs | 🔧 | My usage | Show a person their own use | It says who pays |
| **V0.13.152** | 🔜 | DV. What it costs | 🔧 | Usage export | Export by month, workspace and provider | A spreadsheet matches the page |
| **V0.13.153** | 🔜 | DV. What it costs | 🔧 | Currency | Choose the currency shown, with a fixed rate an administrator sets | Figures say the rate and its date |
| **V0.13.154** | 🔜 | DV. What it costs | 🔧 | Compared with the provider | Read the provider's own usage report where one exists | A difference above five percent is pointed out |
| **V0.13.155** | 🔜 | DV. What it costs | 🔧 | Waste found | Point out unused caches, too much evidence and a large model for small jobs | Each hint names its saving |
| **V0.13.156** | 🔜 | DV. What it costs | 🔧 | Free of cost, said too | Show local runs as free with their time | People can weigh both |
| **V0.13.157** | 🔜 | DW. Choosing a model | 🔧 | Suggested models | Suggest one model for quick, normal and careful work for each provider, from the evaluation | A new connection works without choosing |
| **V0.13.158** | 🔜 | DW. Choosing a model | ✨ | Model for each ability | Choose models for chat, briefs, tasks, meetings, agents and embeddings | The page shows which one each ability uses now |
| **V0.13.159** | 🔜 | DW. Choosing a model | ✨ | Model in the question box | Let a person choose among the allowed models for a question | The last choice is kept by workspace |
| **V0.13.160** | 🔜 | DW. Choosing a model | ✨ | Two answers side by side | Ask two models the same question and keep one | Both show sources, time and cost |
| **V0.13.161** | 🔜 | DW. Choosing a model | ✨ | Try on your own questions | Run a workspace's saved questions on a model before switching | A table shows quality, time and cost against today's |
| **V0.13.162** | 🔜 | DW. Choosing a model | 🔧 | Evaluation by provider | Run CAIRN's evaluation set on each suggested model and publish the results | The date, the model and the figures are in the repository |
| **V0.13.163** | 🔜 | DW. Choosing a model | 🔧 | Model stamped on an answer | Record provider, model and settings with every answer and brief | An answer from last year says which model wrote it |
| **V0.13.164** | 🔜 | DW. Choosing a model | 🔧 | Older answers and new models | Mark briefs written by a retired model and offer to redo them | One action refreshes them within the budget |
| **V0.13.165** | 🔜 | DW. Choosing a model | 🔧 | Vote on answers by model | Show people's ratings by model | An administrator sees a drop after a switch |
| **V0.13.166** | 🔜 | DW. Choosing a model | 🔧 | Prompts fitted to families | Adjust instructions by model family where the evaluation gains | Each difference has its figure |
| **V0.13.167** | 🔜 | DW. Choosing a model | 🔧 | Language of the answer | Check each suggested model in English, French and Arabic | The evaluation covers the three |
| **V0.13.168** | 🔜 | DX. Set up in minutes | ✨ | First run: choose your AI | Offer local, a key you have, or none, with what each means | A person with a key asks a question in two minutes |
| **V0.13.169** | 🔜 | DX. Set up in minutes | 🔧 | First run: several keys | Let a person add more than one and pick what each is for | Chat with one and embeddings with another works at once |
| **V0.13.170** | 🔜 | DX. Set up in minutes | 🔧 | Without any AI | Check every page without a provider | No page is broken or nags |
| **V0.13.171** | 🔜 | DX. Set up in minutes | 🔧 | From one provider to another | Guide a switch, embeddings included | Nothing is re-embedded without a yes |
| **V0.13.172** | 🔜 | DX. Set up in minutes | 🔧 | Desktop finds your keys | Offer keys from the usual variables of this computer, only when asked | Nothing is read without a click and the source is named |
| **V0.13.173** | 🔜 | DX. Set up in minutes | 🔧 | Setup for a team | Add the provider step to the setup page with keys for all or each their own | A team decides once |
| **V0.13.174** | 🔜 | DX. Set up in minutes | 🔧 | Setup from files | Declare connections, models and rules in the server's configuration | A container starts ready, and the screen says the file decides |
| **V0.13.175** | 🔜 | DX. Set up in minutes | 🔧 | Command for providers | Add, test and list connections from the console | A server without a browser is set up |
| **V0.13.176** | 🔜 | DX. Set up in minutes | 🔧 | Help where it fails | Link each error to its page with the two usual causes | The five commonest have a page |
| **V0.13.177** | 🔜 | DX. Set up in minutes | 📘 | Guide for each provider | Write one short page for each: get a key, connect, choose a model, what leaves, what it costs | Each was followed once from an empty account |
| **V0.13.178** | 🔜 | DY. Proven | 🔧 | Contract test for adapters | Run one set of conversations against every adapter: text, tools, pictures, long, refused, cut, limited | A new adapter is done when it passes |
| **V0.13.179** | 🔜 | DY. Proven | 🔧 | Recorded conversations | Record real answers of each provider with keys removed | CI needs no key and no network |
| **V0.13.180** | 🔜 | DY. Proven | 🔧 | Fake provider for tests | Extend the scripted provider to speak each wire format | The journeys run a full chat on each |
| **V0.13.181** | 🔜 | DY. Proven | 🔧 | Check by hand before a release | Give one command that tries every configured connection and writes the result | The release evidence includes it |
| **V0.13.182** | 🔜 | DY. Proven | 🔧 | Changes at providers noticed | List the documentation page behind each preset with the date it was read | A check reminds when one is older than three months |
| **V0.13.183** | 🔜 | DY. Proven | 🔧 | Slow and broken providers | Test slow starts, cut streams, wrong JSON, empty answers and endless ones | Each ends in a message and a state that can go on |
| **V0.13.184** | 🔜 | DY. Proven | 🔧 | Large answers bounded | Cap bytes, time and tool calls for a hostile server | A test server that never stops is stopped |
| **V0.13.185** | 🔜 | DY. Proven | 🔧 | Addresses stay guarded | Repeat the address tests for every preset and region | No preset opens a private or metadata address |
| **V0.13.186** | 🔜 | DY. Proven | 🔧 | MCP clients and providers apart | Prove that agents using RepoMemo over MCP never use the server's provider keys | The test calls every MCP tool with none configured |
| **V0.13.187** | 🔜 | DZ. Closing | 📘 | Guides show every provider | Update user, admin and CAIRN guides, the mindmaps and the roadmap | A search for *Ollama* in the guides finds the others beside it |
| **V0.13.188** | 🔜 | DZ. Closing | 📘 | Security review of 0.13 | Review keys, addresses, masking, rules and prompts from files | Every finding is fixed or has a row |
| **V0.13.189** | 🔜 | DZ. Closing | 📘 | Walkthrough of 0.13 | Connect Claude, GPT, Gemini, Kimi, OpenRouter and Ollama as one person, as a team and as a company | Each step has a pass or a note |

## Decisions to agree before V0.13.1

Taken as proposed on 2026-12-24, so that the line could start. The maintainer can still change one; D4 changes nothing before its own rows.

| # | Decision | Options | Proposed |
|---|---|---|---|
| D1 | How many adapters | (a) one per provider; (b) three wire formats (Chat Completions, Responses, Claude Messages) beside Ollama, and presets for the rest | (b); Gemini gets its own only if the evaluation shows the compatible one fails |
| D2 | Default allowed hosts | (a) only Ollama and OpenRouter, as today; (b) also the providers of the list | (b): nothing is sent before an administrator adds a key and confirms, and a company can still name its own hosts |
| D3 | Prices | (a) shipped with the release and editable; (b) read from the internet | (a), with the date shown; OpenRouter lists its own |
| D4 | Personal keys on a team server | (a) never; (b) allowed by workspace policy | (b), off by default |
| D5 | Live checks against providers | (a) in CI with paid keys; (b) recorded conversations in CI and a live run by hand before each release | (b) |

## Verification and handoff

The checks of [CONTRIBUTING.md](../CONTRIBUTING.md) run on every row; a row that adds logic adds its test. A check that was not run is written as not run in the changelog. The line closes when its last track is done and the maintainer has ticked or narrowed each row; the [0.14 line](RELEASES_0.14.md) follows. A new stored field, kind or entity includes its migration in both dialects and its place in workspace archives in the same row. The order is a plan, not a calendar.
