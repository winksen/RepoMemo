# Privacy

**RepoMemo sends no telemetry.** No usage figures, crash reports or analytics go to the people who make it, from the server or from the
apps. There is no account with the project to sign in to.

Your work is kept on the server you or your administrator run (or, with the personal edition, on your computer): the files, the
database, the logs and the backups.

## What leaves that machine

Only what someone has set up, and only to where they pointed it.

| What | When | What is sent | To |
|---|---|---|---|
| AI models | An administrator adds a provider, and someone uses a feature that needs it | The question, the passages of your files used to answer it, and file text when search by meaning is built. Requests carry the product's name | That provider. A model on your own machine (Ollama, LM Studio, llama.cpp) keeps it there |
| Update checks | In the desktop app, when you turn on *Check for updates*, or your administrator sets an update feed | A request for the newest version; the host sees your network address, as for any download | GitHub, or your administrator's feed |
| Mail | An administrator sets up a mail server | Invitations, password resets and the notifications people ask for | That mail server |
| Webhooks and chat messages | An owner or administrator adds one | The event, or a short digest with a link back | The address they gave, such as a Slack webhook |
| Trackers and repositories | Someone connects GitHub, GitLab, Jira or a Git repository | What is needed to read it (and to publish to it, when someone does that on purpose), with the token they gave | That service |
| Sign-in with your organization | An administrator sets up an identity provider | The sign-in exchange | That provider |

The web pages load nothing from other sites: the fonts and scripts come from your server. Links such as *Learn more* open a page on
GitHub only when you choose them. The Windows installer fetches Microsoft's WebView2 component if the computer does not have it, and the
container images are downloaded from GitHub's registry.

## Who can see what

Inside a server, people see the workspaces they are members of. Whoever runs the server can reach everything stored on it, as with any
server. What is kept about people, and how to remove it, is in the [administrator guide](docs/ADMIN_GUIDE.md).
