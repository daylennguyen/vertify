# Security Policy

## Supported versions

The latest released version of vertify is the only version that receives security fixes.

## Reporting a vulnerability

> [!WARNING]
> Please do not open a public issue for security problems.

Report privately in either of these ways:

- [GitHub private vulnerability reporting](https://github.com/daylennguyen/vertify/security/advisories/new) on this repository
- Email the maintainer through the contact details on [the GitHub profile](https://github.com/daylennguyen)

### What to include

- A description of the issue and its impact
- Steps to reproduce, or a proof of concept
- The affected version or commit, if you know it

### What to expect

You should hear back within 7 days. If the report is confirmed, a fix will be released as soon as possible and credit will be given unless you ask otherwise.

## Scope

vertify shells out to `ffmpeg` and `ffprobe` with paths and filter graphs derived from CLI flags.

| In scope | Out of scope |
|---|---|
| Command injection, path traversal, or unexpected file overwrite | Issues in ffmpeg itself, which should be reported upstream |
