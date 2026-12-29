# vercode

a coding agent for the console, written in Rust, like Claude Code, OpenAI Codex or OpenCode.

fully developed by **Plesca Gheorghe**.

the project is just starting: for now it loads a config file and prints the user and the model.

## install and run

you need [Rust](https://www.rust-lang.org/tools/install) and [Git](https://git-scm.com/).

```bash
git clone https://github.com/plescagheorghe07/vercode.git
cd vercode
cargo build
```

run it:

```bash
cargo run
```

## current features

- shows the name of the user who runs it
- reads and creates `config.json` in `~/.vercode`

## to be implemented

- [ ] interactive chat in the console
- [ ] connect to an ai model
- [ ] read and edit files
- [ ] run commands, after the user confirms
- [x] load and update config file
- [ ] chat history

## contributing

report bugs or share ideas in [issues](https://github.com/plescagheorghe07/vercode/issues). talk to the author before changing code.

## copyright

© 2026 Plesca Gheorghe. all rights reserved.

without written permission from the author, you may not:

- sell the project or parts of it;
- include it in a paid product or service, as a subproduct or component;
- share, change or publish it under another name;
- remove the author's name.

for permissions or collaboration, contact the author on [GitHub](https://github.com/plescagheorghe07).
