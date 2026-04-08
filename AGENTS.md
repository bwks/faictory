# Faictory

AI agent orchestrator that spins up VMs via sherpa, dispatches tasks over NATS, and collects results into git repos.

## Architecture

Single Rust binary with two modes:
- `faictory run` — orchestrator: loads config, generates sherpa manifest, spins up VMs, dispatches tasks via NATS, collects results
- `faictory agent` — runs inside VM: subscribes to NATS, invokes LLM backend, reports results

## Workspace

```
crates/
  faictory/   — binary crate (CLI entry point, clap subcommands)
  shared/     — library (config types, NATS protocol, AgentBackend trait, sherpa wrapper, git ops)
  agent/      — library (task runner, backend implementations)
```

## Build / Run / Test

```bash
cargo build                     # build all crates
cargo run -- --help             # show CLI help
cargo run -- run --task "..."   # run a factory (orchestrator mode)
cargo test                      # run all tests
cargo clippy                    # lint
```

## Key Conventions

- **Config format**: TOML (`factory.toml`) — consistent with sherpa manifests
- **Sherpa integration**: shell out to `sherpa` CLI (`up`, `destroy`, `inspect`)
- **VM image**: `devbox_linux` (ubuntu-24.04.02) with Claude Code pre-installed
- **Message bus**: NATS, deployed as a sherpa node alongside agent VMs
- **Agent binary delivery**: via sherpa `startup_scripts` (downloaded on boot)
- **Output**: git repo per factory, results committed after task completion
- **Pluggable backends**: `AgentBackend` trait — Claude Code for now, designed for future backends (Codex, local models)
- **Error handling**: `anyhow` in binary crate, `thiserror` in libraries
- **Async runtime**: tokio
- **Timestamps**: jiff (not chrono)

## NATS Subjects

```
faictory.{factory_id}.agent.ready
faictory.{factory_id}.agent.heartbeat
faictory.{factory_id}.task.dispatch
faictory.{factory_id}.task.accepted
faictory.{factory_id}.task.progress
faictory.{factory_id}.task.completed
faictory.{factory_id}.task.failed
```
