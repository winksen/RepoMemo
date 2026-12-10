# Security

## Report a problem privately

If you think you have found a security problem, do not open an issue or a pull request. In this repository, open the **Security** tab and
choose **Report a vulnerability**. Only the maintainers see it.

Say what an attacker could do, which version you tried, how it is installed, and the steps that show it. A small example is worth more
than a long description. Please give a fix time to be released before you write about the problem in public.

## Supported versions

The newest release gets security fixes. Upgrade to it before reporting, if you can.

## In scope

- the server and its API;
- the web client;
- the desktop app and the personal edition;
- CAIRN and the tools it can use, including what a file's content can make it do;
- the installers, the container images and the release files.

## Out of scope

- what an AI provider or another service does with what you chose to send it ([PRIVACY.md](PRIVACY.md));
- anything that needs administrator access to the machine RepoMemo runs on;
- overloading a server with traffic;
- findings from a scanner with no way shown to use them.

## How the project checks itself

Recurring security checks are described in [docs/SECURITY_SWEEPS.md](docs/SECURITY_SWEEPS.md). To check that a download is what the
project built, see [verify and run an unsigned download](docs/PERSONAL.md#verify-and-run-an-unsigned-download) and
[verifying the images](docs/VERIFYING_IMAGES.md).
