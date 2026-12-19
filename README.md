# RustEnvDoctor

[![License: MIT](https://img.shields.io/badge/License-MIT-green.svg)](LICENSE)
![Rust](https://img.shields.io/badge/Rust-2021-orange?logo=rust)
![Platform](https://img.shields.io/badge/platform-macOS%20%7C%20Linux-lightgrey)

> Check that your dev toolchain is installed and report each version, with one small binary.

**RustEnvDoctor** is a Rust port of my Python tool [EnvDoctor](https://github.com/SUDARSHANCHAUDHARI/EnvDoctor). It runs the same checks and prints the same report, but ships as a single binary with no Python needed. Tool checks run in parallel.

## Overview

When a build fails on a fresh machine, the cause is often a missing or broken tool. RustEnvDoctor looks for each tool, runs its version command, and tells you what is fine, what is missing, and what is installed but not working (like the macOS `java` stub).

## Features

- Checks git, gh, Python 3, Node, npm, Ruby, Java, Swift, Xcode, CocoaPods, adb and Homebrew.
- Marks git, gh, Python 3, Node and npm as required. The rest are optional.
- Flags tools that are found but fail or print no version.
- Shows the `xcode-select` path.
- `--quiet` shows only missing tools and problems.
- Exits with code 1 when a required tool is missing, so it works in scripts.
- Strips control characters from tool output before printing.

## Usage

```bash
cargo build --release

./target/release/envdoctor            # full report
./target/release/envdoctor --quiet    # only missing tools and problems
./target/release/envdoctor --about
```

To install it on your PATH instead: `cargo install --path .`, then run `envdoctor --version`.

Exit codes: `0` when all required tools are present, `1` when a required tool is missing, `2` for a bad argument. Each tool check gets 20 seconds. A tool that hangs is killed and shown as "found but not working".

## Requirements

- Rust 1.75 or newer

## Tech Stack

- Rust 2021
- clap for the command line
- regex for version parsing

## License

MIT © 2026 Sudarshan Kishor Chaudhari (SudarshanTechLabs) — see [LICENSE](LICENSE).

---

## About

I'm Sudarshan Kishor Chaudhari, a Senior Quality Engineer, Test Automation specialist, and AI systems builder based in Bangkok, Thailand.

I have 13+ years of experience in software quality engineering, working across SaaS, fintech, gaming, web, mobile, cloud, and digital signage platforms. My background combines hands-on test automation with QA leadership, test strategy, CI/CD, release quality, production investigation, and cross-platform validation.

Alongside my professional QA career, I run [SudarshanTechLabs](https://sudarshantechlabs.com/), my independent engineering and product lab where I design, build, test, and ship software across Android, web, AI, cybersecurity, developer tooling, and cross-platform applications.

### What I work on

- ⚙️ **Quality Engineering & Test Automation** — Playwright, Selenium, Cypress, Appium, API testing, automation frameworks, end-to-end testing, CI/CD, release gates, GitHub Actions, risk-based testing, and production validation
- 🤖 **AI Systems & Automation** — AI agents, multi-agent orchestration, MCP servers, AI-assisted QA, prompt tooling, developer workflows, automation systems, and Claude Code plugins
- 📱 **Mobile & Cross-Platform Applications** — Android applications built with Kotlin and Jetpack Compose, Google Play releases, automated build and publishing pipelines, and cross-platform development spanning iOS, web, Windows, and macOS
- 🌐 **Web Applications & Platforms** — Full-stack applications using Next.js, TypeScript, Firebase, Cloudflare, REST APIs, and modern web infrastructure
- 🛠️ **Developer Tooling & CLI Engineering** — Rust, Python, TypeScript, CLI utilities, multi-repository tooling, build automation, release tooling, and engineering productivity systems
- 🛡️ **Cybersecurity & Observability** — Threat detection, log analysis, security auditing, vulnerability assessment, monitoring, and security-focused developer tools
- 📺 **Digital Signage & Device Platforms** — Content validation, playback testing, device compatibility, production investigation, monitoring, and QA across diverse hardware and operating-system environments

My work sits at the intersection of quality engineering, automation, AI, and software development. I approach products with a QA mindset from the beginning: understanding failure modes, designing for testability, automating repetitive work, and building release confidence into the engineering process.

Through SudarshanTechLabs, I also build products and tools from idea to production, covering architecture, development, testing, CI/CD, release automation, monitoring, and ongoing maintenance.

🌐 [sudarshantechlabs.com](https://sudarshantechlabs.com/) · 💼 [LinkedIn](https://linkedin.com/in/sudarshan-chaudhari) · 🐙 [GitHub](https://github.com/SUDARSHANCHAUDHARI) · ✉️ [sunny.sudarshan@gmail.com](mailto:sunny.sudarshan@gmail.com)
