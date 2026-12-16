# ADR-0005: The MVP uses local models only

- **Status:** Accepted (OpenAI-compatible adapter proposed)
- **Date:** 2026-12-16

## Decision

1. The MVP talks only to **local models**. No cloud provider, no API key.
2. Proposed: one adapter for the **OpenAI-compatible Chat Completions API**. The first target is the llama.cpp router of the owner's `local-ai-infrastructure` repository (`http://127.0.0.1:18881/v1`), which serves several models behind one endpoint, selected by the `model` field.
3. **A Claude subscription is never used inside Balto's own loop.** Claude reaches Balto later in one of two ways only:
   - As an **external agent**: the unmodified Claude Code binary, signed in by the user through Anthropic's own flow ([ADR-0004](0004-layered-runtime-with-native-and-external-agents.md)).
   - As a **model** in the native loop, with an Anthropic API key and pay-per-use billing.
4. The Claude Agent SDK integration is out of the MVP.

## Context

The goal was to use the owner's Claude subscription inside the harness, the way third-party coding agents used to. Anthropic forbids it. The [Claude Code legal and compliance docs](https://code.claude.com/docs/en/legal-and-compliance) state:

> Anthropic does not permit third-party developers to offer Claude.ai login into their own applications, or to route requests through Free, Pro, Max, or Ultra plan credentials on behalf of their users. Moreover, developers may not collect, store, or intermediate Claude.ai credentials or session tokens.

Enforcement against third-party harnesses started on 2026-04-04, according to press reports.

Local models need no account, cost nothing per token, and are already served by the owner's llama.cpp router. llama.cpp, vLLM, and Ollama all expose an OpenAI-compatible API, so one adapter covers them.

## Consequences

- The MVP proves the loop, tools, and MCP without any spend or terms-of-service risk.
- Quality is bounded by the local models; tool calling on open-weight models is less reliable than on frontier models, so the loop must handle malformed tool calls from day one.
- Differences between OpenAI-compatible servers (tool call format, streaming, usage reporting) must be configurable per server.
- Using the Claude subscription waits for the external agent integration, after the MVP.

## Alternatives rejected

| Alternative | Why not |
|-------------|---------|
| Claude subscription OAuth in the native loop | Forbidden by Anthropic's terms; risks account restriction |
| Claude with an API key in the MVP | Pay-per-use; not needed to prove the core |
| Claude Agent SDK in the MVP | It is a whole harness; Balto would control none of its loop. Comes later as an external backend |
