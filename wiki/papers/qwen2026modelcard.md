---
type: paper
title: "Qwen3.6-35B-A3B model card"
authors: [Qwen Team]
year: 2026
venue: "Hugging Face model card"
url: https://huggingface.co/Qwen/Qwen3.6-35B-A3B
aliases: [qwenmodelcard]
summary: The model card of Qwen3.6-35B-A3B, with the released model's architecture, its context length, its licence and the citation of its blog post.
review: draft
---

The model card of Qwen3.6-35B-A3B, the first open-weight variant of Qwen3.6, released on Hugging Face with its weights and configuration. It gives the architecture of the language model, says that the model has a vision encoder, gives the licence of the weights and the citation of the blog post that describes the release, and reports the model's scores on language, vision-language and agentic benchmarks.

## What it shows

- The released model is a causal language model with a vision encoder, with 35 billion parameters in all and 3 billion activated, a hidden dimension of 2048, 40 layers, a token embedding of 248,320 entries and a native context of 262,144 tokens, extensible to 1,010,000 with YaRN scaling (Model Overview; Processing Ultra-Long Texts).
- The 40 layers are ten repetitions of three Gated DeltaNet layers followed by one Gated Attention layer, and every one of them is followed by a mixture of experts (Model Overview).
- The Gated DeltaNet layers have 32 linear attention heads for values and 16 for queries and keys, of dimension 128; the Gated Attention layers have 16 query heads and 2 key and value heads of dimension 256, with a rotary position embedding dimension of 64 (Model Overview).
- Each mixture of experts has 256 routed experts, of which 8 act on a token, and 1 shared expert, with an expert intermediate dimension of 512 (Model Overview).
- The model is trained with multi-token prediction (Model Overview), and it operates in thinking mode by default, with a direct answer available through the `enable_thinking` parameter and an option that keeps the reasoning traces of earlier messages (Best Practices; Instruct (or Non-Thinking) Mode; Preserve Thinking).
- The weights are released under the Apache 2.0 licence (repository header), and the citation block names the Qwen Team and gives April 2026 (Citation).
- The citation points to the blog post "Qwen3.6-35B-A3B: Agentic Coding Power, Now Open to All" at `https://qwen.ai/blog?id=qwen3.6-35b-a3b` for more details (Citation).

## Limits

- The card gives no number of training tokens, no optimizer, learning-rate schedule, batch size or training precision, and no training data; it says that training had a pre-training and a post-training stage, that the model was trained with multi-token prediction, and that it was additionally trained to preserve thinking traces.
- It gives no post-training recipe, and it does not describe the routing rule of the mixture of experts, the placement of the normalization, the residual connections or any normalization of queries and keys.
- The parameter counts are the card's own, 35 B in all and 3 B activated, for the language model; it gives no count for the vision encoder.
- It reports benchmark scores but no training compute; the footnotes of the language table, in the authors' first person, give the harness and settings of the agentic, coding and tool-use evaluations, including an internal agent scaffold for the SWE-bench series, OpenCode for SkillsBench, Claude Code for the other NL2Repo systems, Harbor/Terminus-2 for Terminal-Bench 2.0, and named judges for some benchmarks.
