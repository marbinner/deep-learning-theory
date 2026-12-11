---
type: paper
title: "Introducing Gemma 3n: The developer guide"
authors: [Omar Sanseviero, Ian Ballantyne]
year: 2025
aliases: [gemma3ndeveloper, Introducing Gemma 3n]
venue: "Google for Developers blog"
url: "https://developers.googleblog.com/en/introducing-gemma-3n-developer-guide/"
summary: Google's developer guide to Gemma 3n, describing the MatFormer and per-layer-embedding design, the audio and vision encoders, and the effective parameter counts of E2B and E4B.
review: draft
---

## What it shows

- Gemma 3n is natively multimodal, taking image, audio, video and text and generating text, and is built for on-device use (What's new in Gemma 3n).
- The raw parameter counts are 5B for E2B and 8B for E4B, while architectural innovations let them run with the memory footprint of 2B and 4B models, about 2GB and 3GB of memory respectively (What's new in Gemma 3n).
- The E4B model is trained as a MatFormer that contains an E2B sub-model, and Mix-and-Match can slice the E4B model between the two sizes, chiefly by adjusting the feed-forward hidden dimension per layer from 8192 to 16384 and skipping some layers (MatFormer: One model, many sizes).
- Per-Layer Embedding (PLE) parameters can be cached outside accelerator memory, so that about 4B of the E4B model's parameters need to be in accelerator memory (Per-Layer Embeddings).
- KV cache sharing passes the keys and values of a middle layer to the top layers, which the guide reports as a 2x improvement in prefill performance over Gemma 3 4B (KV Cache Sharing).
- The audio encoder is based on the Universal Speech Model and emits a token every 160ms, about 6 tokens per second; the vision encoder is MobileNet-V5-300M (Audio understanding; MobileNet-V5).
- The E4B model reaches an LMArena score above 1300 (What's new in Gemma 3n).

## Limits

- The guide gives no layer count, width, number of attention heads, vocabulary, optimizer, schedule, batch size or training precision; those are read from the configuration file of the released weights.
- It describes the architecture in prose and does not give the full definition of the MatFormer or of the per-layer embeddings; the MatFormer paper it links to defines the general method, not this model.
- It reports benchmark scores for a selection of tasks and sizes, not a full evaluation of the released checkpoints.
