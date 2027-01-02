# RepoMemo releases: 0.19 (for enterprises)

> **Current:** no 0.19 row is built yet · **Standing:** parked since 2027-01-02

> **Theme:** A large organization can sign its people in, decide what they may do, prove what happened, keep or destroy what the law asks, and run it on its own ground · **Related:** [Roadmap](ROADMAP.md#the-lines-from-012-to-10) · [Plan to 1.0](plans/2026-12-23-road-to-1.0.md) · [Commit standard](../COMMIT_AND_RELEASE_BLUEPRINT.md)

**Changed on 2027-01-02**, after the [needs report](analysis/2027-01-01-market-needs-and-product-fit.md): A company does not start with an unproven project of one person. One real sign-in provider is proven earlier, by V0.15.84; the rest waits for a company that asks.

**Why:** One OpenID Connect provider is supported; there is no SAML, SCIM, LDAP or passkey; roles are fixed; there is no legal hold, no log export to a security system, no key service, no organization-wide administration for thousands of people and no install files for large platforms.

**Status:** proposed on 2026-12-23. One commit per row, named `v0.19.N Title`. Read the code before building a row: if its *done when* already holds, mark it dropped and say so. Split a row that is too large and renumber only unshipped rows. Each built row sets the product version to its own number and updates the changelog, this index, the roadmap and the guides in the same commit.

**Tracks:** HB. Single sign-on (V0.19.1 to V0.19.12) · HC. Tried with each provider (V0.19.13 to V0.19.20) · HD. Accounts from the directory (V0.19.21 to V0.19.31) · HE. Passkeys and strong sign-in (V0.19.32 to V0.19.39) · HF. Who may do what (V0.19.40 to V0.19.50) · HG. One policy, many organizations (V0.19.51 to V0.19.66) · HH. Keep and destroy (V0.19.67 to V0.19.75) · HI. Proof of what happened (V0.19.76 to V0.19.85) · HJ. Encryption and keys (V0.19.86 to V0.19.96) · HK. Content that must not leak (V0.19.97 to V0.19.104) · HL. Where data lives (V0.19.105 to V0.19.109) · HM. Administration for thousands (V0.19.110 to V0.19.121) · HN. Several companies on one server (V0.19.122 to V0.19.128) · HO. At the size of a company (V0.19.129 to V0.19.138) · HP. AI under control (V0.19.139 to V0.19.148) · HQ. Moving in from large systems (V0.19.149 to V0.19.154) · HR. Years of running (V0.19.155 to V0.19.160) · HS. On your own ground (V0.19.161 to V0.19.169) · HT. For their own programs (V0.19.170 to V0.19.173) · HU. Answers for a security team (V0.19.174 to V0.19.188) · HV. Tables an auditor asks for (V0.19.189 to V0.19.195) · HW. Closing (V0.19.196 to V0.19.199).

**Entry:** PostgreSQL is proven (0.12) and several servers run together (0.16).

**Exit:** An administrator who has never seen RepoMemo connects a test identity provider, provisions 5,000 people, applies a policy, places a hold, exports the audit log and restores a backup from the guides alone.

**Scope control:** All of it is in the one open product: no paid edition and no licence key. RepoMemo states what it does and holds no certificate; a company's own audit decides.

**Type:** ✨ Feature · 🔧 Enhancement · 🐞 Fix · 🔒 Security · 📘 Update (docs, process, evidence, release).
**Status:** ✅ shipped (with date) · 🧪 built, not validated · 🔄 in progress · 🔜 planned.

## Every release

| Release | Status | Track | Type | Area | What changes | Done when |
|---|---|---|---|---|---|---|
| **V0.19.0** | 🔜 | HB. Single sign-on | 📘 | The line opens | Read this index against the code, drop rows that already hold, take the decisions below and record what the 0.18 line left | Every row still describes a gap in the code, and each decision has its date |
| **V0.19.1** | 🔜 | HB. Single sign-on | ✨ | SAML: sign in | Accept signed answers from an identity provider with its metadata | Okta, Entra ID and Keycloak sign a person in |
| **V0.19.2** | 🔜 | HB. Single sign-on | 🔒 | SAML: hostile answers | Refuse unsigned, wrapped, replayed, expired, misaddressed and altered answers | Each attack of the published lists has a test |
| **V0.19.3** | 🔜 | HB. Single sign-on | 🔧 | SAML: started there or here | Accept both, with the first kept to known addresses | A return address elsewhere is refused |
| **V0.19.4** | 🔜 | HB. Single sign-on | 🔧 | SAML: certificates change | Hold two certificates and read metadata again on a schedule | A change at the provider locks nobody out |
| **V0.19.5** | 🔜 | HB. Single sign-on | 🔧 | SAML: sign out | End the session when the provider says so, where it is set | Both directions are tested |
| **V0.19.6** | 🔜 | HB. Single sign-on | ✨ | Several identity providers | Allow more than one by organization and mail domain | Each person is sent to theirs from their address |
| **V0.19.7** | 🔜 | HB. Single sign-on | 🔧 | Proven mail domains | Prove a domain by a DNS record before it routes people | Two organizations cannot claim one |
| **V0.19.8** | 🔜 | HB. Single sign-on | 🔧 | Sign-on required | Require it by organization with a guarded way in for emergencies | A password stops working and the emergency use is recorded |
| **V0.19.9** | 🔜 | HB. Single sign-on | 🔧 | Groups to roles | Map groups or claims to organization and workspace roles | A change applies at the next sign-in or sync |
| **V0.19.10** | 🔜 | HB. Single sign-on | 🔧 | Account created at sign-in | Create, link or refuse unknown people by rule | An address never takes over an existing account |
| **V0.19.11** | 🔜 | HB. Single sign-on | 🔧 | Fresh sign-in for grave actions | Ask the provider again before owners, keys or deletion change | An old session cannot do them |
| **V0.19.12** | 🔜 | HB. Single sign-on | 🔧 | Test before enforcing | Try a configuration with one person and read what came back | A mistake never locks administrators out |
| **V0.19.13** | 🔜 | HC. Tried with each provider | 🔧 | Sign-on and directory: Entra ID | Set up sign-on, groups and, where offered, provisioning from an empty tenant, fix what differs and write the guide while doing it | A person joins, changes group and leaves, and each change arrives |
| **V0.19.14** | 🔜 | HC. Tried with each provider | 🔧 | Sign-on and directory: Okta | Set up sign-on, groups and, where offered, provisioning from an empty tenant, fix what differs and write the guide while doing it | A person joins, changes group and leaves, and each change arrives |
| **V0.19.15** | 🔜 | HC. Tried with each provider | 🔧 | Sign-on and directory: Google Workspace | Set up sign-on, groups and, where offered, provisioning from an empty tenant, fix what differs and write the guide while doing it | A person joins, changes group and leaves, and each change arrives |
| **V0.19.16** | 🔜 | HC. Tried with each provider | 🔧 | Sign-on and directory: Keycloak | Set up sign-on, groups and, where offered, provisioning from an empty tenant, fix what differs and write the guide while doing it | A person joins, changes group and leaves, and each change arrives |
| **V0.19.17** | 🔜 | HC. Tried with each provider | 🔧 | Sign-on and directory: Ping Identity | Set up sign-on, groups and, where offered, provisioning from an empty tenant, fix what differs and write the guide while doing it | A person joins, changes group and leaves, and each change arrives |
| **V0.19.18** | 🔜 | HC. Tried with each provider | 🔧 | Sign-on and directory: OneLogin | Set up sign-on, groups and, where offered, provisioning from an empty tenant, fix what differs and write the guide while doing it | A person joins, changes group and leaves, and each change arrives |
| **V0.19.19** | 🔜 | HC. Tried with each provider | 🔧 | Sign-on and directory: JumpCloud | Set up sign-on, groups and, where offered, provisioning from an empty tenant, fix what differs and write the guide while doing it | A person joins, changes group and leaves, and each change arrives |
| **V0.19.20** | 🔜 | HC. Tried with each provider | 🔧 | Sign-on and directory: AD FS | Set up sign-on, groups and, where offered, provisioning from an empty tenant, fix what differs and write the guide while doing it | A person joins, changes group and leaves, and each change arrives |
| **V0.19.21** | 🔜 | HD. Accounts from the directory | ✨ | SCIM: people | Create, change, disable and list people | The provider's own test suites pass |
| **V0.19.22** | 🔜 | HD. Accounts from the directory | ✨ | SCIM: groups | Create groups and change their members | Five thousand people in two hundred groups sync within the limit |
| **V0.19.23** | 🔜 | HD. Accounts from the directory | 🔧 | SCIM: leaving | End sessions, tokens, connectors and shares when a person is disabled | Nothing works a minute later |
| **V0.19.24** | 🔜 | HD. Accounts from the directory | 🔧 | SCIM: rename and return | Keep one account through a new name, address or return | History stays with the person |
| **V0.19.25** | 🔜 | HD. Accounts from the directory | 🔧 | SCIM: attributes | Read department, manager, title and language | They fill the profile and cannot be edited there |
| **V0.19.26** | 🔜 | HD. Accounts from the directory | 🔧 | SCIM: tokens and log | Give each directory its own token and log each change | A wrong sync can be read and undone |
| **V0.19.27** | 🔜 | HD. Accounts from the directory | 🔧 | SCIM: dry run | Show what a sync would do before it does | A surprise of a thousand removals is held |
| **V0.19.28** | 🔜 | HD. Accounts from the directory | ✨ | LDAP and Active Directory | Read people and groups and check passwords over TLS | A closed network needs no web identity provider |
| **V0.19.29** | 🔜 | HD. Accounts from the directory | 🔧 | LDAP: safe filters | Escape every value and bound results | The injection tests pass |
| **V0.19.30** | 🔜 | HD. Accounts from the directory | 🔧 | Directory outage | Keep working from the last sync and say its age | People already in stay in for the set time |
| **V0.19.31** | 🔜 | HD. Accounts from the directory | 🔧 | Work handed over | Move files, tasks and routines of a leaver to a named person | Nothing is left without an owner |
| **V0.19.32** | 🔜 | HE. Passkeys and strong sign-in | ✨ | Passkeys | Register and use passkeys for sign-in or as a second step | Windows, macOS, Android, iPhone and a security key work |
| **V0.19.33** | 🔜 | HE. Passkeys and strong sign-in | 🔧 | Passkeys named and removed | Show each with its device and last use | The last way in cannot be removed |
| **V0.19.34** | 🔜 | HE. Passkeys and strong sign-in | 🔧 | Passwords optional | Let a person or organization drop passwords | Recovery is still possible and tested |
| **V0.19.35** | 🔜 | HE. Passkeys and strong sign-in | 🔧 | Second step required | Require it by role, organization or place | A person is led through it once |
| **V0.19.36** | 🔜 | HE. Passkeys and strong sign-in | 🔧 | Security keys only | Accept only hardware keys for administrators, if set | Other methods are refused by the server |
| **V0.19.37** | 🔜 | HE. Passkeys and strong sign-in | 🔧 | Recovery with two people | Let two administrators restore a person's access | Neither can alone and both are recorded |
| **V0.19.38** | 🔜 | HE. Passkeys and strong sign-in | 🔧 | Risky sign-ins | Notice a new device, place or many failures and ask again | The person and the log are told |
| **V0.19.39** | 🔜 | HE. Passkeys and strong sign-in | 🔧 | Sessions by policy | Set length, idle time, number and networks | A change applies to open sessions |
| **V0.19.40** | 🔜 | HF. Who may do what | ✨ | Permissions listed | Name every permission the server checks in one list | A route without one fails the check |
| **V0.19.41** | 🔜 | HF. Who may do what | ✨ | Custom roles | Make a role from permissions, for a workspace or an organization | The matrix is tested by generated cases |
| **V0.19.42** | 🔜 | HF. Who may do what | 🔧 | Roles compared | Show what a role adds to another | A change shows who gains and who loses |
| **V0.19.43** | 🔜 | HF. Who may do what | 🔧 | System administrator split | Separate people, security, content, AI, backup and reading of logs | No single role is needed for daily work |
| **V0.19.44** | 🔜 | HF. Who may do what | 🔧 | Administrators do not read content | Keep content closed to system roles unless granted | A read by grant names its reason and tells the owner |
| **V0.19.45** | 🔜 | HF. Who may do what | 🔧 | Rights for a time | Give a role until a date or for an hour | It ends by itself and says so |
| **V0.19.46** | 🔜 | HF. Who may do what | 🔧 | Two people for grave actions | Ask a second yes for deletion, export, keys and owners | One person cannot approve their own |
| **V0.19.47** | 🔜 | HF. Who may do what | 🔧 | Rights explained | Answer why a person can or cannot do something | The answer names the rule and matches the server |
| **V0.19.48** | 🔜 | HF. Who may do what | 🔧 | Rights reviewed on a schedule | Send owners a list to confirm | The result exports as evidence |
| **V0.19.49** | 🔜 | HF. Who may do what | 🔧 | Denied by a label | Limit files with a label to a group whatever the folder says | Search, CAIRN, exports and API agree |
| **V0.19.50** | 🔜 | HF. Who may do what | 🔧 | Tokens by policy | Set longest life, allowed rights and networks | Old tokens are listed before they stop |
| **V0.19.51** | 🔜 | HG. One policy, many organizations | ✨ | Policies | Set rules for the server, an organization and a workspace, the stricter winning | One page shows the effective rule and who set it |
| **V0.19.52** | 🔜 | HG. One policy, many organizations | 🔧 | Policy: sharing and public pages | Control this by policy at each level | The server refuses what the rule forbids on every route, and the page says why |
| **V0.19.53** | 🔜 | HG. One policy, many organizations | 🔧 | Policy: guests and outside domains | Control this by policy at each level | The server refuses what the rule forbids on every route, and the page says why |
| **V0.19.54** | 🔜 | HG. One policy, many organizations | 🔧 | Policy: AI providers and local only | Control this by policy at each level | The server refuses what the rule forbids on every route, and the page says why |
| **V0.19.55** | 🔜 | HG. One policy, many organizations | 🔧 | Policy: connectors and their places | Control this by policy at each level | The server refuses what the rule forbids on every route, and the page says why |
| **V0.19.56** | 🔜 | HG. One policy, many organizations | 🔧 | Policy: downloads, copies and printing | Control this by policy at each level | The server refuses what the rule forbids on every route, and the page says why |
| **V0.19.57** | 🔜 | HG. One policy, many organizations | 🔧 | Policy: exports and archives | Control this by policy at each level | The server refuses what the rule forbids on every route, and the page says why |
| **V0.19.58** | 🔜 | HG. One policy, many organizations | 🔧 | Policy: file kinds and sizes | Control this by policy at each level | The server refuses what the rule forbids on every route, and the page says why |
| **V0.19.59** | 🔜 | HG. One policy, many organizations | 🔧 | Policy: tokens, MCP and outside agents | Control this by policy at each level | The server refuses what the rule forbids on every route, and the page says why |
| **V0.19.60** | 🔜 | HG. One policy, many organizations | 🔧 | Policy: desktop and phone use | Control this by policy at each level | The server refuses what the rule forbids on every route, and the page says why |
| **V0.19.61** | 🔜 | HG. One policy, many organizations | 🔧 | Policy: retention and trash | Control this by policy at each level | The server refuses what the rule forbids on every route, and the page says why |
| **V0.19.62** | 🔜 | HG. One policy, many organizations | 🔧 | Policy: who may create workspaces | Control this by policy at each level | The server refuses what the rule forbids on every route, and the page says why |
| **V0.19.63** | 🔜 | HG. One policy, many organizations | 🔧 | Policy: names and required fields of workspaces | Control this by policy at each level | The server refuses what the rule forbids on every route, and the page says why |
| **V0.19.64** | 🔜 | HG. One policy, many organizations | 🔧 | Policy tried first | Report what a rule would have stopped last month | An administrator sees the effect before turning it on |
| **V0.19.65** | 🔜 | HG. One policy, many organizations | 🔧 | Exceptions | Allow a named exception with an owner and an end | It shows in the review and ends by itself |
| **V0.19.66** | 🔜 | HG. One policy, many organizations | 🔧 | Policies as files | Keep policies in a file under version control | The server shows a difference and applies it with a yes |
| **V0.19.67** | 🔜 | HH. Keep and destroy | ✨ | Retention rules | Keep or delete by kind, label and age | What a rule will remove next month is listed |
| **V0.19.68** | 🔜 | HH. Keep and destroy | ✨ | Legal hold | Freeze chosen content, people or searches against change and deletion | Nothing under hold can be removed by any route, job or rule |
| **V0.19.69** | 🔜 | HH. Keep and destroy | 🔧 | Hold with versions and logs | Include versions, comments, chats and audit entries | The export of a hold is complete |
| **V0.19.70** | 🔜 | HH. Keep and destroy | ✨ | Search for a case | Search across workspaces for a case with a granted role | Every search and view is recorded |
| **V0.19.71** | 🔜 | HH. Keep and destroy | 🔧 | Export for a case | Export with dates, people, hashes and a list | An outside tool opens it and the hashes match |
| **V0.19.72** | 🔜 | HH. Keep and destroy | 🔧 | A person's data on request | Gather or erase a person's data by the rules of retention and hold | The report says what was kept and why |
| **V0.19.73** | 🔜 | HH. Keep and destroy | 🔧 | Destruction proven | Record what was destroyed, when and under which rule | The record holds no content |
| **V0.19.74** | 🔜 | HH. Keep and destroy | 🔧 | Backups and destruction | Say when destroyed content leaves the backups | The date is shown and tested with a short cycle |
| **V0.19.75** | 🔜 | HH. Keep and destroy | 🔧 | Records that cannot change | Mark a file as a record | No route changes it and its review date stands |
| **V0.19.76** | 🔜 | HI. Proof of what happened | 🔧 | Every event listed | Document each audit event with its fields | A new event without an entry fails the check |
| **V0.19.77** | 🔜 | HI. Proof of what happened | ✨ | Log to a security system | Send audit events by syslog, HTTPS and file in common formats | Splunk, Elastic and Sentinel examples parse |
| **V0.19.78** | 🔜 | HI. Proof of what happened | 🔧 | Delivery that does not lose | Queue, retry and mark gaps | A day without the receiver ends complete |
| **V0.19.79** | 🔜 | HI. Proof of what happened | 🔧 | Chain checked elsewhere | Export the audit chain's marks to another place | A change by a database administrator is found |
| **V0.19.80** | 🔜 | HI. Proof of what happened | 🔧 | Reading recorded | Record opening and downloading of chosen labels | It is off by default and people are told |
| **V0.19.81** | 🔜 | HI. Proof of what happened | 🔧 | Audit search | Filter by person, thing, action, address and time over years | A year of a large company answers within the target |
| **V0.19.82** | 🔜 | HI. Proof of what happened | 🔧 | Alerts | Tell security of chosen events | Ten ready rules cover the usual cases |
| **V0.19.83** | 🔜 | HI. Proof of what happened | 🔧 | Reports | Give access, sharing, sign-in and policy reports on a schedule | They export and match the log |
| **V0.19.84** | 🔜 | HI. Proof of what happened | 🔧 | Audit kept apart | Give the log its own retention and reading role | A system administrator cannot shorten it alone |
| **V0.19.85** | 🔜 | HI. Proof of what happened | 🔧 | Support access | Let support in for a time with consent and a record | It ends by itself |
| **V0.19.86** | 🔜 | HJ. Encryption and keys | ✨ | Files encrypted by the server | Encrypt stored files and search text with data keys under one main key | A copied disk shows nothing and speed stays within the budget |
| **V0.19.87** | 🔜 | HJ. Encryption and keys | ✨ | Keys from a service: Vault | Wrap data keys with HashiCorp Vault | The server starts, turns keys and stops when access is withdrawn |
| **V0.19.88** | 🔜 | HJ. Encryption and keys | 🔧 | Keys from a service: AWS KMS | Add it behind the same interface | The same contract test passes |
| **V0.19.89** | 🔜 | HJ. Encryption and keys | 🔧 | Keys from a service: Azure Key Vault | Add it behind the same interface | The same contract test passes |
| **V0.19.90** | 🔜 | HJ. Encryption and keys | 🔧 | Keys from a service: Google Cloud KMS | Add it behind the same interface | The same contract test passes |
| **V0.19.91** | 🔜 | HJ. Encryption and keys | 🔧 | Main key turned | Change the main key without a stop | Old data opens and nothing uses the old key at the end |
| **V0.19.92** | 🔜 | HJ. Encryption and keys | 🔧 | Key by organization | Give an organization its own key | Withdrawing it closes only that organization |
| **V0.19.93** | 🔜 | HJ. Encryption and keys | 🔧 | Encrypted by default for teams | Turn it on for new team servers and offer the change for others | A half-finished change goes on after a stop |
| **V0.19.94** | 🔜 | HJ. Encryption and keys | 🔧 | Certificates watched | Warn before any certificate of the server, database or provider ends | Thirty, seven and one day before |
| **V0.19.95** | 🔜 | HJ. Encryption and keys | 🔧 | Approved algorithms | List every algorithm in use and allow a stricter set | A server set to it refuses the rest |
| **V0.19.96** | 🔜 | HJ. Encryption and keys | 🔧 | Secrets found in files | Point out keys and passwords inside files, to their owner only | The value is never copied into the notice |
| **V0.19.97** | 🔜 | HK. Content that must not leak | ✨ | Classification | Give labels a level with colours, marks and rules | The level shows on pages, exports and previews |
| **V0.19.98** | 🔜 | HK. Content that must not leak | 🔧 | Levels suggested | Suggest a level from patterns and the folder, locally | A person confirms and the reason is shown |
| **V0.19.99** | 🔜 | HK. Content that must not leak | 🔧 | Sensitive content found | Find card, identity and health numbers with checks | The test set has few false alarms and says how many |
| **V0.19.100** | 🔜 | HK. Content that must not leak | 🔧 | Stopped at the door | Block or ask when classified content is shared, exported, published or sent to AI | Each door has a test |
| **V0.19.101** | 🔜 | HK. Content that must not leak | 🔧 | Marks on documents | Print level, person and time on exports and previews | They survive a print to PDF |
| **V0.19.102** | 🔜 | HK. Content that must not leak | 🔧 | Virus scan | Send uploads to a ClamAV or ICAP scanner | A test file is held and nobody can open it |
| **V0.19.103** | 🔜 | HK. Content that must not leak | 🔧 | Unsafe files held | Keep held files for an administrator to release | The person who uploaded is told |
| **V0.19.104** | 🔜 | HK. Content that must not leak | 🔧 | Labels from Microsoft | Read sensitivity labels already on Office and PDF files | A label maps to a level here |
| **V0.19.105** | 🔜 | HL. Where data lives | 🔧 | Region of an organization | Keep an organization's files in a named place | A test proves that no copy is elsewhere |
| **V0.19.106** | 🔜 | HL. Where data lives | 🔧 | Files in Azure and Google storage | Add both behind the file store of 0.12 | The same tests pass |
| **V0.19.107** | 🔜 | HL. Where data lives | 🔧 | Everything that leaves, listed | Show each outside connection with purpose, place and switch | The list is made from the code and cannot be forgotten |
| **V0.19.108** | 🔜 | HL. Where data lives | 🔧 | Move an organization | Move one organization to another server | Counts and hashes match and old links lead there |
| **V0.19.109** | 🔜 | HL. Where data lives | 🔧 | Processing record | Generate the record a data protection officer needs from the settings | It matches what is really on |
| **V0.19.110** | 🔜 | HM. Administration for thousands | ✨ | Organization console | Give organization administrators people, groups, policies, workspaces, usage and log in one place | It never needs a system administrator |
| **V0.19.111** | 🔜 | HM. Administration for thousands | 🔧 | Groups | Use groups for rights everywhere people are used | A group's change reaches every place at once |
| **V0.19.112** | 🔜 | HM. Administration for thousands | 🔧 | Groups inside groups | Allow nesting to a limit | A loop is refused and rights are right |
| **V0.19.113** | 🔜 | HM. Administration for thousands | 🔧 | Many people at once | Change, move and export thousands with a preview | It runs in the background with a report |
| **V0.19.114** | 🔜 | HM. Administration for thousands | 🔧 | Workspaces without an owner | Find them and assign one | None stays without an owner after a week |
| **V0.19.115** | 🔜 | HM. Administration for thousands | 🔧 | Unused workspaces | Ask owners whether to keep, archive or delete | Nothing goes without a yes or the rule's date |
| **V0.19.116** | 🔜 | HM. Administration for thousands | 🔧 | Quotas by organization | Limit storage, workspaces, people and AI cost | Reaching one says who can raise it |
| **V0.19.117** | 🔜 | HM. Administration for thousands | 🔧 | Usage by department | Show storage, people and AI cost by department | It exports for a finance team |
| **V0.19.118** | 🔜 | HM. Administration for thousands | 🔧 | Company look | Set name, logo and links within the neutral design | Sign-in, mail and exports show them and contrast holds |
| **V0.19.119** | 🔜 | HM. Administration for thousands | 🔧 | Notices to everyone | Publish a notice with a time and a place | A person sees it once |
| **V0.19.120** | 🔜 | HM. Administration for thousands | 🔧 | Terms at sign-in | Ask for acceptance of a text by version | The list of who accepted exports |
| **V0.19.121** | 🔜 | HM. Administration for thousands | 🔧 | Maintenance announced | Set a time, warn people and close politely | Work in progress is saved |
| **V0.19.122** | 🔜 | HN. Several companies on one server | 🔧 | Organizations closed to each other | Test every route, search, event and picker with two organizations | Neither learns that the other exists |
| **V0.19.123** | 🔜 | HN. Several companies on one server | 🔧 | Address of its own | Serve an organization at its own host name with its sign-in | Cookies and links stay on that name |
| **V0.19.124** | 🔜 | HN. Several companies on one server | 🔧 | Mail of its own | Let an organization use its own mail server and sender | A failure there delays nobody else |
| **V0.19.125** | 🔜 | HN. Several companies on one server | 🔧 | Backup of one organization | Back up and restore one organization alone | The others go on working and nothing of theirs is in it |
| **V0.19.126** | 🔜 | HN. Several companies on one server | 🔧 | End of an organization | Export, hold, wait and destroy an organization with two confirmations | Nothing is left and the record says when |
| **V0.19.127** | 🔜 | HN. Several companies on one server | 🔧 | Fair share between organizations | Bound the work, storage and AI of one so the rest stay quick | A load test on one leaves the others within budget |
| **V0.19.128** | 🔜 | HN. Several companies on one server | 🔧 | Who runs the server | Show organizations who operates it and what the operator can reach | The page matches the real roles |
| **V0.19.129** | 🔜 | HO. At the size of a company | 🔧 | At size: ten thousand people in pickers and lists | Create it, find what is slow or unreadable and fix it | The page or job meets the budget of 0.16 and stays usable |
| **V0.19.130** | 🔜 | HO. At the size of a company | 🔧 | At size: a thousand workspaces in lists and search | Create it, find what is slow or unreadable and fix it | The page or job meets the budget of 0.16 and stays usable |
| **V0.19.131** | 🔜 | HO. At the size of a company | 🔧 | At size: five hundred groups across folders | Create it, find what is slow or unreadable and fix it | The page or job meets the budget of 0.16 and stays usable |
| **V0.19.132** | 🔜 | HO. At the size of a company | 🔧 | At size: a hundred million audit entries | Create it, find what is slow or unreadable and fix it | The page or job meets the budget of 0.16 and stays usable |
| **V0.19.133** | 🔜 | HO. At the size of a company | 🔧 | At size: ten thousand folder rules in one workspace | Create it, find what is slow or unreadable and fix it | The page or job meets the budget of 0.16 and stays usable |
| **V0.19.134** | 🔜 | HO. At the size of a company | 🔧 | At size: five years of versions | Create it, find what is slow or unreadable and fix it | The page or job meets the budget of 0.16 and stays usable |
| **V0.19.135** | 🔜 | HO. At the size of a company | 🔧 | At size: two thousand people signing in at nine | Create it, find what is slow or unreadable and fix it | The page or job meets the budget of 0.16 and stays usable |
| **V0.19.136** | 🔜 | HO. At the size of a company | 🔧 | At size: a full directory sync at night | Create it, find what is slow or unreadable and fix it | The page or job meets the budget of 0.16 and stays usable |
| **V0.19.137** | 🔜 | HO. At the size of a company | 🔧 | At size: fifty connectors of one organization | Create it, find what is slow or unreadable and fix it | The page or job meets the budget of 0.16 and stays usable |
| **V0.19.138** | 🔜 | HO. At the size of a company | 🔧 | At size: an export of one terabyte | Create it, find what is slow or unreadable and fix it | The page or job meets the budget of 0.16 and stays usable |
| **V0.19.139** | 🔜 | HP. AI under control | ✨ | Register of AI use | List every ability with its purpose, model, data and owner | It is made from the settings and exports for an audit |
| **V0.19.140** | 🔜 | HP. AI under control | ✨ | Models approved before use | Ask for a yes, with the evaluation shown, before a model can be chosen | An unapproved model cannot be used by any route |
| **V0.19.141** | 🔜 | HP. AI under control | 🔧 | Risk by ability | Give abilities a level that decides who may use them and what is asked first | The strictest level always asks a person |
| **V0.19.142** | 🔜 | HP. AI under control | 🔧 | Written by AI, always said | Mark text a model wrote through copies, exports and the API | A test finds the mark in each format |
| **V0.19.143** | 🔜 | HP. AI under control | 🔧 | A person answers for it | Name who accepted each AI text and change | The log answers for any sentence |
| **V0.19.144** | 🔜 | HP. AI under control | 🔧 | AI records kept by rule | Give prompts, evidence and answers their own retention and hold | A hold covers them and a rule removes them |
| **V0.19.145** | 🔜 | HP. AI under control | 🔧 | Hostile content set | Test each ability against instructions hidden in files, pages, mail and pictures | No action, address or secret gets out in the set |
| **V0.19.146** | 🔜 | HP. AI under control | 🔧 | AI incidents | Report a harmful answer with its whole run | An administrator can stop the ability from the report |
| **V0.19.147** | 🔜 | HP. AI under control | 🔧 | Rules people see | Show the organization's own rules for AI where questions are asked | A new version asks for a yes |
| **V0.19.148** | 🔜 | HP. AI under control | 🔧 | Fairness of suggestions | Check that suggestions of owners and experts do not favour the loudest | The rule is written and tested on made-up teams |
| **V0.19.149** | 🔜 | HQ. Moving in from large systems | ✨ | Moving in: a file server with its rights | Bring content, dates, people and rights with a dry run and a report | Counts match, unknown people are listed and nobody gains access |
| **V0.19.150** | 🔜 | HQ. Moving in from large systems | ✨ | Moving in: a SharePoint site with its rights | Bring content, dates, people and rights with a dry run and a report | Counts match, unknown people are listed and nobody gains access |
| **V0.19.151** | 🔜 | HQ. Moving in from large systems | ✨ | Moving in: Confluence Data Center spaces | Bring content, dates, people and rights with a dry run and a report | Counts match, unknown people are listed and nobody gains access |
| **V0.19.152** | 🔜 | HQ. Moving in from large systems | ✨ | Moving in: Jira Data Center projects | Bring content, dates, people and rights with a dry run and a report | Counts match, unknown people are listed and nobody gains access |
| **V0.19.153** | 🔜 | HQ. Moving in from large systems | ✨ | Moving in: a wiki of thousands of pages | Bring content, dates, people and rights with a dry run and a report | Counts match, unknown people are listed and nobody gains access |
| **V0.19.154** | 🔜 | HQ. Moving in from large systems | ✨ | Moving in: an older document system by CSV and files | Bring content, dates, people and rights with a dry run and a report | Counts match, unknown people are listed and nobody gains access |
| **V0.19.155** | 🔜 | HR. Years of running | 🔧 | Long support line | Name one line that gets fixes for a set time and build it from its own branch | A fix is made for both and each is tested |
| **V0.19.156** | 🔜 | HR. Years of running | 🔧 | Security notices | Publish notices in a form that scanners read, with the affected versions | A test notice is read by two scanners |
| **V0.19.157** | 🔜 | HR. Years of running | 🔧 | Update report | Say what an update changes for this server before it is installed | It names settings, policies and removed features in use |
| **V0.19.158** | 🔜 | HR. Years of running | 🔧 | Drift found | Compare a server with its declared settings | Each difference shows who changed it |
| **V0.19.159** | 🔜 | HR. Years of running | 🔧 | Two servers compared | Compare settings of a test and a real server | Secrets show as equal or different only |
| **V0.19.160** | 🔜 | HR. Years of running | 🔧 | Test copy without people | Make a test server from a backup with names and content replaced | No real name or text is found in it |
| **V0.19.161** | 🔜 | HS. On your own ground | ✨ | Terraform examples | Give working examples for AWS, Azure and Google Cloud | Each starts, passes a health check and is removed |
| **V0.19.162** | 🔜 | HS. On your own ground | ✨ | Ansible role | Install and update on Linux servers | Running it twice changes nothing |
| **V0.19.163** | 🔜 | HS. On your own ground | ✨ | Closed networks | Bundle images, models, documentation and updates for transfer | A machine without a network installs and updates |
| **V0.19.164** | 🔜 | HS. On your own ground | 🔧 | Company certificates everywhere | Use a company's authority for every outgoing connection | Identity, mail, AI, storage and database accept it |
| **V0.19.165** | 🔜 | HS. On your own ground | 🔧 | Client certificates at the server | Accept them at the server or from a proxy | A missing one is refused before sign-in |
| **V0.19.166** | 🔜 | HS. On your own ground | 🔧 | Networks allowed | Limit sign-in and administration to networks | IPv6 and proxies are tested |
| **V0.19.167** | 🔜 | HS. On your own ground | 🔧 | Headers from a proxy, safely | Trust only named proxies | A forged header changes nothing |
| **V0.19.168** | 🔜 | HS. On your own ground | 🔧 | Hardened profile | Offer one setting that turns on the strict choice of each option | The page lists every difference |
| **V0.19.169** | 🔜 | HS. On your own ground | 🔧 | Second site | Keep a standby server and move to it | The drill records time and loss |
| **V0.19.170** | 🔜 | HT. For their own programs | 🔧 | Webhooks complete | Offer every event with signatures, retries and a replay | A receiver that was down catches up |
| **V0.19.171** | 🔜 | HT. For their own programs | 🔧 | Bulk API | Read and write thousands with one job | It respects limits and reports each failure |
| **V0.19.172** | 🔜 | HT. For their own programs | 🔧 | Administration by API | Offer every setting and policy through the API | The pages use nothing private |
| **V0.19.173** | 🔜 | HT. For their own programs | 🔧 | Sandbox organization | Copy structure without content for tests | It cannot send mail, webhooks or AI requests |
| **V0.19.174** | 🔜 | HU. Answers for a security team | 📘 | Control map: SOC 2 | Map what RepoMemo does, what the company must do and what is missing | Each line points to a setting, a page or a test, and says it is no certificate |
| **V0.19.175** | 🔜 | HU. Answers for a security team | 📘 | Control map: ISO 27001 | Map what RepoMemo does, what the company must do and what is missing | Each line points to a setting, a page or a test, and says it is no certificate |
| **V0.19.176** | 🔜 | HU. Answers for a security team | 📘 | Control map: GDPR | Map what RepoMemo does, what the company must do and what is missing | Each line points to a setting, a page or a test, and says it is no certificate |
| **V0.19.177** | 🔜 | HU. Answers for a security team | 📘 | Control map: HIPAA | Map what RepoMemo does, what the company must do and what is missing | Each line points to a setting, a page or a test, and says it is no certificate |
| **V0.19.178** | 🔜 | HU. Answers for a security team | 📘 | Control map: NIS2 | Map what RepoMemo does, what the company must do and what is missing | Each line points to a setting, a page or a test, and says it is no certificate |
| **V0.19.179** | 🔜 | HU. Answers for a security team | 📘 | Control map: DORA | Map what RepoMemo does, what the company must do and what is missing | Each line points to a setting, a page or a test, and says it is no certificate |
| **V0.19.180** | 🔜 | HU. Answers for a security team | 📘 | Control map: the EU AI Act | Map what RepoMemo does, what the company must do and what is missing | Each line points to a setting, a page or a test, and says it is no certificate |
| **V0.19.181** | 🔜 | HU. Answers for a security team | 📘 | Control map: NIST 800-53 | Map what RepoMemo does, what the company must do and what is missing | Each line points to a setting, a page or a test, and says it is no certificate |
| **V0.19.182** | 🔜 | HU. Answers for a security team | 📘 | Control map: CIS Controls | Map what RepoMemo does, what the company must do and what is missing | Each line points to a setting, a page or a test, and says it is no certificate |
| **V0.19.183** | 🔜 | HU. Answers for a security team | 📘 | Control map: FedRAMP | Map what RepoMemo does, what the company must do and what is missing | Each line points to a setting, a page or a test, and says it is no certificate |
| **V0.19.184** | 🔜 | HU. Answers for a security team | 📘 | Security questionnaire answered | Fill the common questionnaires from the code and documentation | Each answer has a source and a date |
| **V0.19.185** | 🔜 | HU. Answers for a security team | 📘 | Accessibility statement | Write a conformance report for WCAG 2.2 AA with known gaps | It rests on recorded tests |
| **V0.19.186** | 🔜 | HU. Answers for a security team | 📘 | Data flows drawn | Draw where data goes for each kind of installation | It matches the list of outside connections |
| **V0.19.187** | 🔜 | HU. Answers for a security team | 📘 | Threats and answers | Publish a readable threat model | Each threat has its control and its test |
| **V0.19.188** | 🔜 | HU. Answers for a security team | 📘 | Outside test prepared | Write scope, rules and a test server for a penetration test | A tester can start in an hour |
| **V0.19.189** | 🔜 | HV. Tables an auditor asks for | 🔧 | Who had access on a day | Answer who could open a file or workspace on a past date | It matches a backup of that day |
| **V0.19.190** | 🔜 | HV. Tables an auditor asks for | 🔧 | Joiners, movers, leavers | List them with what each gained and lost | The directory's own list agrees |
| **V0.19.191** | 🔜 | HV. Tables an auditor asks for | 🔧 | Dormant accounts | List people and programs not seen for a time and act by rule | The rule warns first and is recorded |
| **V0.19.192** | 🔜 | HV. Tables an auditor asks for | 🔧 | Conflicting duties | Name pairs of roles one person must not hold | A grant that breaks a pair is refused or excepted |
| **V0.19.193** | 🔜 | HV. Tables an auditor asks for | 🔧 | Shares outside the company | List every guest, link and public page with its end | One action closes a chosen set |
| **V0.19.194** | 🔜 | HV. Tables an auditor asks for | 🔧 | Settings history | Show each setting's past values and who changed them | Secrets show only that they changed |
| **V0.19.195** | 🔜 | HV. Tables an auditor asks for | 🔧 | Evidence folder | Collect the chosen reports each quarter into a workspace | The set is complete, dated and hashed |
| **V0.19.196** | 🔜 | HW. Closing | 🔧 | A company's trial | Have an administrator outside the project follow the guides on a fresh server | Each stop is fixed or written down |
| **V0.19.197** | 🔜 | HW. Closing | 📘 | Guide for enterprises | Write one path from evaluation to daily running | Each part links to its detail |
| **V0.19.198** | 🔜 | HW. Closing | 📘 | Security review of 0.19 | Review sign-on, provisioning, roles, policies, holds, keys and exports | Every finding is fixed or has a row |
| **V0.19.199** | 🔜 | HW. Closing | 📘 | Walkthrough of 0.19 | Connect a directory, set policies, place a hold, export, turn a key and restore | Each step has a pass or a note |

## Decisions to agree before V0.19.1

| # | Decision | Options | Proposed |
|---|---|---|---|
| D1 | SAML library | (a) a maintained crate behind our own checks; (b) our own reader | (a), with the signature tests of this line |
| D2 | Roles | (a) sets of permissions made by an administrator; (b) rules per object | (a); folder rights already cover the common object cases |
| D3 | Key service | (a) one interface with file, HashiCorp Vault, AWS, Azure and Google; (b) one vendor | (a), file and Vault first |
| D4 | Compliance wording | (a) a page per framework that maps features to controls; (b) none | (a), saying plainly that it is not a certificate |

## Verification and handoff

The checks of [CONTRIBUTING.md](../CONTRIBUTING.md) run on every row; a row that adds logic adds its test. A check that was not run is written as not run in the changelog. The line closes when its last track is done and the maintainer has ticked or narrowed each row; the [0.20 line](RELEASES_0.20.md) follows. A new stored field, kind or entity includes its migration in both dialects and its place in workspace archives in the same row. The order is a plan, not a calendar.
