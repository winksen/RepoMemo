# Cloud AI and data protection

What an administrator needs to describe RepoMemo's use of a cloud model in a record of processing or an impact assessment. It says what the
software does; it is not legal advice, and what a provider does is in that provider's contract. With models on your own network only, nothing
on this page applies: no text leaves.

## Purpose

People ask questions about the files of their workspaces and get answers with their sources. A model writes the answers, orders search
results, describes pictures, reads scans and writes summaries. It decides nothing about a person, and a change it proposes is made only when
somebody confirms it.

## What is sent, and when

| What starts it | What goes to the model |
|---|---|
| A question to CAIRN or Ask | The question, the passages read to answer it, the chat so far, and what the person asked CAIRN to remember about them |
| A summary or a workspace brief | Passages of the files it is about |
| A cloud embedding model is chosen | The text of every indexed file once, then of each file that changes, and each search |
| A cloud vision model is chosen | Each picture and each scanned PDF, as it is |

RepoMemo adds no account name or email address to a request. Files, questions and names in them can hold personal data, and pictures are
not masked.

## What keeps it down

| Measure | Where |
|---|---|
| Nothing goes to a cloud until an administrator confirms that connection, and again after its address changes | CAIRN administration › Connections |
| Secrets are replaced by a marker, or the request is refused | Organization or workspace › Safety |
| Email addresses and phone numbers are replaced by placeholders and put back in the answer. Names and addresses are not found | The same place |
| A workspace or an organization uses only models on its network | The same place |
| The text of closed folders goes to no cloud model | Workspace › Folders closed to CAIRN |
| Who may use AI, and which roles may use which model | Workspace › AI, organization › Models |
| Each person sees what was sent for their answer | *What CAIRN did*, under the answer |
| All cloud AI is cut off at once | System › Settings › AI |

## Recipients

The provider of each connection that is on, at the address the connection shows. [The provider list](ADMIN_GUIDE.md) links the terms of those
that were read, with the day. Check in the contract: the company and the country, whether it trains on what it gets, how long it keeps it,
its sub-processors, and the basis of a transfer to another country. A gateway such as OpenRouter passes text on to others.

## How long it is kept here

| What | How long |
|---|---|
| Chats | Until the person deletes them, or the days the organization sets |
| The steps of a run, and what was sent for it | *CAIRN run history* in System › Settings (90 days unless changed), or fewer days if the organization says so. They go with the chat |
| What CAIRN remembers about a person | Until they delete it, or the days the organization sets |
| Search vectors and descriptions of pictures | As long as the file |

Backups hold what was there when they were made.

## The rights of people

- **To see and take it.** A person sees their own chats, the steps and what was sent, and exports their memory in *Profile › CAIRN memory*.
- **To erase it.** Deleting a chat deletes its runs and what they sent. Anonymizing an account removes its chats, runs, memory and keys. What a
  provider still holds is asked for there.
- **To object.** An administrator can take AI from a role, or leave a workspace without a model. Search and files go on.

## Questions for a review

1. Which providers are on, and who confirmed each? *CAIRN administration › Connections* and *History* say.
2. Is there a contract with each, and does it cover the kinds of data in the workspaces that may use it?
3. Which folders should be closed, and which workspaces should stay on the network?
4. How many days are runs and chats kept, and does that match your policy?
5. Who cuts off cloud AI in an incident, and do they know where? See the [runbook](RUNBOOK.md).
