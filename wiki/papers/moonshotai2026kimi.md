---
type: paper
title: "Kimi K2.6 model card"
authors: ["Moonshot AI"]
year: 2026
venue: "Hugging Face"
url: https://huggingface.co/moonshotai/Kimi-K2.6
summary: "Moonshot AI's model card for Kimi K2.6: its architecture summary, evaluation results and licence."
review: draft
---

## What it shows

- Describes Kimi K2.6 as an open-source, native multimodal agentic model for long-horizon coding, coding-driven design, proactive autonomous execution and swarm-based task orchestration (Section 1).
- Gives the architecture summary: a mixture-of-experts model with 1T total and 32B activated parameters, 61 layers of which 1 is dense, a hidden dimension of 7168, an expert hidden dimension of 2048, 64 attention heads, 384 experts with 8 selected per token and 1 shared expert, a vocabulary of 160K, a context of 256K, multi-head latent attention, the SwiGLU activation and a 400M-parameter MoonViT vision encoder (Section 2).
- States that the model has the same architecture as Kimi K2.5 and that it supports image and video input, with Thinking and Instant modes (Sections 5 and 6).
- Reports benchmark results and releases the weights under the Modified MIT License (Sections 3 and 7).
- Links the release announcement of the model, [[moonshotai2026advancing]].

## Limits

The card is a release document, not a technical report: it states no pretraining-token count, data composition, optimizer, schedule, batch size or number format, and describes no post-training method. Its parameter counts are rounded to 1T and 32B, and it gives no head dimension or normalization placement. The benchmark table is the authors' own evaluation under the settings of its footnotes.
