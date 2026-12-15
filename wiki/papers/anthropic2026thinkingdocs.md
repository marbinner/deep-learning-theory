---
type: paper
title: "Thinking - Claude Platform Docs"
authors: [Anthropic]
year: 2026
venue: "Anthropic documentation"
url: https://platform.claude.com/docs/en/build-with-claude/thinking
aliases: ["Claude thinking documentation"]
summary: "Anthropic's documentation of the thinking modes of the Claude models: adaptive thinking and the effort parameter, how each model configures and can disable thinking, and how thinking blocks are read, streamed and preserved."
review: draft
---

This is a documentation page of Anthropic's platform docs, not a paper. It is served from `platform.claude.com`.

## What it shows

- Describes adaptive thinking: when thinking is active the model works through the problem in its own words before answering, and whether it thinks on a given request, and how deeply, depends on the thinking configuration and the complexity of the request (opening and "How thinking works").
- Lists per model what each `thinking` value does: Claude Mythos Preview takes adaptive thinking with no field and with `"adaptive"`, accepts `"enabled"` with `budget_tokens` as extended thinking, and returns a 400 error for `"between_tools"` and for `"disabled"`; Claude Haiku 5.5 takes adaptive thinking with no field, rejects `budget_tokens` and `between_tools`, and accepts `thinking: {type: "disabled"}` at effort `high` or below, with a 400 error at `xhigh` or `max` ("Configuring thinking").
- Says that Claude Mythos Preview, with the Claude 5 and later models, rejects `thinking: {type: "disabled"}`: thinking can't be turned off on it ("Turning thinking off").
- Says that on Claude 5 and later models and Claude Mythos Preview ([[Claude Mythos Preview]]), thinking is already on and needs no configuration, and that `display` defaults to `"omitted"`, so the thinking text is hidden until one opts in ("Configuring thinking").
- Describes the `effort` parameter, which controls how much work the model puts into the whole response, which in adaptive mode includes how often and how deeply it thinks ("Thinking and effort").

## Limits

The page is documentation of the API's behaviour, not a technical report: it states nothing about any model's architecture, training data, number of parameters or training procedure. The per-model configuration table is what the page said when it was read; it changes as models are added.
