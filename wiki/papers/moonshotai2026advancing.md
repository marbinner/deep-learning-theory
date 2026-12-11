---
type: paper
title: "Kimi K2.6: Advancing Open-Source Coding"
authors: ["Moonshot AI"]
year: 2026
venue: "Moonshot AI"
url: https://www.kimi.com/blog/kimi-k2-6.html
summary: "Moonshot AI's release announcement for Kimi K2.6, describing its long-horizon coding, design and agent-swarm capabilities and reporting its benchmark results."
review: draft
---

## What it shows

- Announces the release of Kimi K2.6 as an open-source model with state-of-the-art coding, long-horizon execution and agent-swarm capabilities, available through Kimi, the Kimi App, the API and Kimi Code.
- Reports long-horizon coding cases: improving the throughput of a local Qwen3.5-0.8B deployment written in Zig over 4,000 tool calls and 12 hours, and rewriting an eight-year-old matching engine over 13 hours, with the measured throughput gains.
- Reports the internal Kimi Code Bench, Kimi Design Bench and Claw Bench evaluations, and the benchmark table against GPT-5.4, Claude Opus 4.6, Gemini 3.1 Pro and Kimi K2.5, with its evaluation settings in the footnotes.
- Describes Agent Swarm scaling to 300 sub-agents and 4,000 coordinated steps, and Claw Groups, in which a K2.6 coordinator matches tasks to heterogeneous agents and their tools.

## Limits

The post is a release announcement, not a technical report: it states no parameter count, architecture, training data, token count, optimizer or post-training method, and refers to the Kimi K2.5 technical report for the evaluation prompts. Its benchmark table is the authors' own evaluation, several of its benchmarks are internal and not public, some compared scores are re-evaluated by the authors and marked with an asterisk, and much of the quantitative material is shown only in figures. The customer quotations in it are statements by the quoted companies about their own evaluations.