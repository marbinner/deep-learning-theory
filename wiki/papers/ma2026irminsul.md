---
type: paper
title: "Irminsul: MLA-Native Position-Independent Caching for Agentic LLM Serving"
authors: [Bole Ma, Jan Eitzinger, Harald Köstler]
year: 2026
venue: "arXiv preprint"
arxiv: "2605.05696"
summary: A serving system that caches key-value states across positions for models with multi-head latent attention, and the paper that names Mistral Large 3 among the deployed models that use it.
review: draft
---

## What it shows

- Multi-head latent attention stores each token's keys and values as a 512-dimensional position-free latent and a 64-dimensional decoupled rotary key, and Mistral Large 3 is one of the deployed models that use it.
- Irminsul extends SGLang's radix cache with content-hash keying and a rotation rule for the rotary key, recovering up to about 83% of prompt tokens above exact-prefix on agentic traffic and delivering 63% prefill energy savings per cache hit.
- It evaluates three native multi-head-latent-attention mixture-of-experts deployments: DeepSeek-V2-Lite, Kimi Moonlight-16B-A3B and JoyAI-Flash.

## Limits

- The paper is about serving and caching, not about the architecture or training of Mistral Large 3: it gives only that the model uses multi-head latent attention, and cites [[mistral2025large|its model card]] for the model.
- It gives no depth, width, expert count, vocabulary or context length for Mistral Large 3, and no parameter count except the 675B in the title of its reference.
