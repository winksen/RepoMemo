# RepoMemo releases: 0.13 (any AI provider)

> **Current:** `V0.13.61` (2026-12-25) · **Next:** the first 🔜 row below

> **Theme:** A person, a team or a company connects the AI they already pay for, sees what leaves and what it costs, and gets the same CAIRN from every one of them · **Related:** [Roadmap](ROADMAP.md#the-lines-from-012-to-10) · [Plan to 1.0](plans/2026-12-23-road-to-1.0.md) · [Commit standard](../COMMIT_AND_RELEASE_BLUEPRINT.md)

**Why:** Only Ollama, OpenRouter and a generic OpenAI-compatible server are offered. The Claude, GPT and Gemini APIs each differ from that generic shape in ways that lose caching, reasoning, documents or tool calls, and nothing in the product names them, prices them or checks them.

**Status:** proposed on 2026-12-23. One commit per row, named `v0.13.N Title`. Read the code before building a row: if its *done when* already holds, mark it dropped and say so. Split a row that is too large and renumber only unshipped rows. Each built row sets the product version to its own number and updates the changelog, this index, the roadmap and the guides in the same commit.

**Tracks:** DJ. One list of providers (V0.13.1 to V0.13.12) · DK. Claude (V0.13.13 to V0.13.27) · DL. GPT (V0.13.28 to V0.13.40) · DR. The same from every provider (V0.13.41, V0.13.43 to V0.13.45, V0.13.56 to V0.13.61) · DM. Gemini (V0.13.42, V0.13.46) · DO. More providers (V0.13.47) · DS. Embeddings, reranking and speech (V0.13.48, V0.13.62 to V0.13.65) · DP. Company clouds (V0.13.49 to V0.13.52) · DQ. Servers you run (V0.13.53 to V0.13.55) · DT. Keys (V0.13.66 to V0.13.67) · DU. What leaves, and who decides (V0.13.68 to V0.13.76) · DV. What it costs (V0.13.77 to V0.13.80) · DW. Choosing a model (V0.13.81 to V0.13.82) · DX. Set up in minutes (V0.13.83 to V0.13.85) · DY. Proven (V0.13.86 to V0.13.87) · DZ. Closing (V0.13.88 to V0.13.90).

**What 0.12 left:** its rows are built and wait for [the walkthrough](technical/walkthrough-0.12.md); nothing of it holds up this line.

**Merged rows:** on 2026-12-24 rows that are one change for several providers became one row: reasoning, reused prompt parts, blocked answers and waiting (from Gemini, Kimi and the shared track), and the presets of fourteen providers. Dropped because they held: the presets of Gemini, Mistral, DeepSeek and Groq (V0.12.11), Kimi's pictures and context size (V0.13.8) and settings learned from a refusal (V0.12.8). Later that day the rest was read against the code. **Needs a provider's account, so it is part of the walkthrough:** the evaluations of Gemini, Kimi and suggested models, in three languages, and prompts by model family. **Dropped because it holds:** one conversation shape, the output limit, a chat that changes model, tool results in their place, fallback to another provider, embeddings chosen apart, what happens at the end of a budget and its warnings, a key bound to its address, changes and confirmations in the audit log, a person's own use, the model in the question box, pages without any AI and Azure's filter (V0.13.44). **Dropped as not worth its weight:** Claude's own citations, since RepoMemo checks each against the file itself; batches and flexible tiers, since nothing here waits a night; a native Gemini adapter; OpenRouter's sign-in and its choice of companies, which its account page sets for a key; servers found on the network, since asking ports is what the address rules prevent; keys read from this computer's variables; a currency other than the provider's; comparing with invoices; hints about waste; and a model for each ability.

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
| **V0.13.48** | 🧪 2026-12-25 | DS. Embeddings, reranking and speech | ✨ | Scans read by the vision model | Send a PDF that has no text to a vision model of Claude or GPT and index what it reads, under the limits pictures have | A scanned contract is found by its words, page by page |
| **V0.13.49** | 🧪 2026-12-25 | DP. Company clouds | ✨ | Azure and gateways | Send a key in the header Azure wants, and let a key carry the headers a company gateway wants. Claude in Foundry and on Bedrock is reached with the Claude adapter | A deployment name works as the model, and header values are kept as secret as a key |
| **V0.13.50** | 🧪 2026-12-25 | DP. Company clouds | 🔒 | Keys kept in files | Read the key of a connection from a file of a folder the operator names, at each request | No key is in the database, and a token that is renewed in the file is used at once |
| **V0.13.51** | 🧪 2026-12-25 | DP. Company clouds | 🔧 | Company networks | Settings for a certificate authority of one's own, for hosts that are inside the network and for a proxy that cloud providers are reached through | A private address answers, an inside host needs no confirmation, and local servers stay direct |
| **V0.13.52** | 🧪 2026-12-25 | DP. Company clouds | 📘 | Company clouds, step by step | Write how Azure, Bedrock and Google Cloud are connected, with their address, their key or token and how the region is kept | Each has its address, its key and its limits on one page |
| **V0.13.53** | 🧪 2026-12-25 | DQ. Servers you run | 🔧 | Servers you run, by name | Offer LM Studio, vLLM, llama.cpp, LocalAI, SGLang and Jan with their usual address | Choosing one fills in its address, and the message says which host to allow |
| **V0.13.54** | 🧪 2026-12-25 | DQ. Servers you run | 🔒 | Ollama: cloud models named | Treat a model Ollama runs in its cloud as any cloud model | It is refused until the confirmation is given, and secrets are masked |
| **V0.13.55** | 🧪 2026-12-25 | DQ. Servers you run | 🔧 | Ollama: keys and shapes | Send a key to an Ollama behind a proxy, hold small steps to their JSON shape and leave out their reasoning | A protected server works, and a small step needs no repair |
| **V0.13.56** | 🧪 2026-12-25 | DR. The same from every provider | 🔧 | One set of errors | Say what to do for a wrong key, no credit, a limit, a request that is too long and an overloaded or unreachable provider, and log the provider's request number | Each has one sentence whatever the provider, and support there can find the request |
| **V0.13.57** | 🧪 2026-12-25 | DR. The same from every provider | 🔧 | Stopping really stops | Close the provider's request when a person stops a run or its time is over | Nothing is asked or billed after it |
| **V0.13.58** | 🧪 2026-12-25 | DR. The same from every provider | ✨ | Quick, normal or careful | Let a person choose how much a model thinks about a question | Each choice reaches the providers that take it, and the others answer as before |
| **V0.13.59** | 🧪 2026-12-25 | DR. The same from every provider | 🔧 | Accepted by every provider | Test the names and schemas of CAIRN's tools, the order of results and that a cloud model gets no tool a local one would not | Every tool fits the strictest rules, and no history starts with a result |
| **V0.13.60** | 🧪 2026-12-25 | DR. The same from every provider | 🔧 | Fallback order | Follow a fallback to its own fallback, three at most | Two outages in a row still answer, and the run says who did |
| **V0.13.61** | 🧪 2026-12-25 | DR. The same from every provider | 🔧 | Model for small jobs | Let a server choose one model for the short summaries of chats | A summary goes to it, and the answer still comes from the model of the chat |
| **V0.13.62** | 🔜 | DS. Embeddings, reranking and speech | 🔧 | Vectors made for searching | Ask for the query and the document form where a provider has them, add Voyage and Jina, and wait when a provider is busy | A question and a passage are embedded each in its form, and a first embedding outlasts a low limit |
| **V0.13.63** | 🔜 | DS. Embeddings, reranking and speech | 🔧 | Shorter vectors | Offer fewer dimensions where a model supports them | Memory falls, and changing it makes the vectors again |
| **V0.13.64** | 🔜 | DS. Embeddings, reranking and speech | ✨ | Rerankers from providers | Use the reranking endpoint of Cohere, Voyage or Jina when a workspace chose such a model | The order comes from it, and the text model is asked when it fails |
| **V0.13.65** | 🔜 | DS. Embeddings, reranking and speech | ✨ | Speech from a provider | Send a recording to a transcription model where a workspace chose one | A meeting recording is found by what was said |
| **V0.13.66** | 🔜 | DT. Keys | ✨ | Your own key | Let a person add their own key when the server allows it | Their questions use it, nobody else's do, no administrator can read it, and it goes with the account |
| **V0.13.67** | 🔜 | DT. Keys | 🔧 | Keys that end | Remind before the end date of a key, and tell an administrator once when a provider refuses one | The reminder comes a week early, and a refused key is one notice and not one per run |
| **V0.13.68** | 🔜 | DU. What leaves, and who decides | 🔧 | Where this goes, before asking | Show the provider and whether it is local or cloud beside the question box | A person never has to open settings to know |
| **V0.13.69** | 🔜 | DU. What leaves, and who decides | ✨ | See what was sent | Show what a run sent to the model, step by step, to the person who asked | The view is the text after masking |
| **V0.13.70** | 🔜 | DU. What leaves, and who decides | ✨ | Where a workspace may send | Choose any provider, local only or none for a workspace, and whether guests may use a cloud model | The server refuses the rest, whatever a client asks, and the strictest rule counts |
| **V0.13.71** | 🔜 | DU. What leaves, and who decides | ✨ | Files that never leave | Close a folder to cloud models only | A local model reads it, a cloud run does not and says something was left out |
| **V0.13.72** | 🔜 | DU. What leaves, and who decides | 🔧 | Personal details put back | Restore the addresses and numbers that were masked when the answer comes back, and say how many of each kind | The provider sees placeholders and the reader sees the details |
| **V0.13.73** | 🔜 | DU. What leaves, and who decides | 🔧 | Provider terms at hand | Show whether a provider trains on or keeps what is sent and where it works, with the date it was read | Each cloud provider has an entry with its link |
| **V0.13.74** | 🔜 | DU. What leaves, and who decides | 🔒 | Confirmation renewed | Drop the confirmation when a connection moves to another address | An old confirmation never covers a new destination |
| **V0.13.75** | 🔜 | DU. What leaves, and who decides | 🔒 | Cut off in one action | Stop all cloud AI on the server at once | Nothing new leaves, and what is local goes on |
| **V0.13.76** | 🔜 | DU. What leaves, and who decides | 📘 | Data protection notes | Write what an administrator needs for a data protection review of cloud AI | The page covers purpose, data, recipients, retention and rights |
| **V0.13.77** | 🔜 | DV. What it costs | 🔧 | Prices of models | Keep a price for input, output and reused tokens on a model, read from the provider where it gives one | Every model has a price or says unknown |
| **V0.13.78** | 🔜 | DV. What it costs | 🔧 | Cost of an answer | Show it on the run and in the usage page by provider and model, with a month to export | The figures are the tokens times the price, and a local run says free |
| **V0.13.79** | 🔜 | DV. What it costs | 🔧 | Budgets in money | Add a monthly amount to the organization's budget of tokens | The run that would pass it is refused or kept local, as the organization chose |
| **V0.13.80** | 🔜 | DV. What it costs | 🔧 | Cost before embedding | Say the passages, the tokens and the price before a workspace is embedded in a cloud | The figure is shown before the yes |
| **V0.13.81** | 🔜 | DW. Choosing a model | 🔧 | Model stamped on an answer | Show the model that wrote an answer and count bad votes by model | An answer from last year says its model, and an administrator sees a drop after a switch |
| **V0.13.82** | 🔜 | DW. Choosing a model | ✨ | Ask another model | Ask the same question again of another model offered here | Both answers stand in the chat with their model, time and cost |
| **V0.13.83** | 🔜 | DX. Set up in minutes | ✨ | First run: choose your AI | Offer local, a key you have, or none in the setup, with what each means | A person with a key asks a question in two minutes |
| **V0.13.84** | 🔜 | DX. Set up in minutes | 🔧 | Setup from files and the console | Declare connections and models in a file, and list and test them from the console | A container starts ready, and a server without a browser is set up |
| **V0.13.85** | 🔜 | DX. Set up in minutes | 📘 | A page for each provider | Write how to get a key, connect, choose a model, what leaves and the two usual causes of each error | Each provider of the list has its part, and an error says where to read |
| **V0.13.86** | 🔜 | DY. Proven | 🔧 | Contract test for adapters | Run one set of conversations against every adapter: text, tools, refused, cut, limited, slow, broken and endless | A new adapter is done when it passes, with no key and no network |
| **V0.13.87** | 🔜 | DY. Proven | 🔧 | Check by hand before a release | Give one command that tries every configured connection and writes the result, and a check for documentation pages read more than three months ago | The release evidence includes it |
| **V0.13.88** | 🔜 | DZ. Closing | 📘 | Guides show every provider | Update the user, admin and CAIRN guides, the mindmaps and the roadmap | A search for *Ollama* in the guides finds the others beside it |
| **V0.13.89** | 🔜 | DZ. Closing | 📘 | Security review of 0.13 | Review keys, addresses, masking, rules and prompts from files | Every finding is fixed or has a row |
| **V0.13.90** | 🔜 | DZ. Closing | 📘 | Walkthrough of 0.13 | With real keys: connect Claude, GPT, Gemini, Kimi, OpenRouter and Ollama as one person, as a team and as a company, and run CAIRN's evaluation on each | Each step has a pass or a note |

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
