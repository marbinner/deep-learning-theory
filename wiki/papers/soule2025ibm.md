---
type: paper
title: "IBM Granite 4.0: hyper-efficient, high performance hybrid models for enterprise"
authors: [Kate Soule, Dave Bergmann]
year: 2025
venue: "IBM"
url: https://www.ibm.com/new/announcements/ibm-granite-4-0-hyper-efficient-high-performance-hybrid-models
summary: IBM's announcement of the Granite 4.0 models, which describes the hybrid Mamba-2 and transformer architecture, its shared experts, the absence of positional encoding, the training corpus and the release.
aliases: ["IBM Granite 4.0 announcement"]
review: draft
---

## What it shows

- Granite-4.0-H-Small is a hybrid mixture-of-experts model with 32 billion parameters in all and 9 billion active.
- The hybrid architecture combines Mamba-2 layers and transformer blocks sequentially in a 9:1 ratio, and the output of each Mamba-2 and transformer block passes to a fine-grained mixture-of-experts block.
- The mixture of experts uses shared experts that are always activated.
- The architecture uses no positional encoding (NoPE), because Mamba preserves the order of tokens.
- The models are trained on samples drawn from a 22-trillion-token corpus curated from DataComp-LM, GneissWeb, TxT360 subsets, Wikipedia and other enterprise-relevant sources, on data samples of up to 512K tokens, with performance validated up to 128K tokens.
- The weights are released under the Apache 2.0 licence on October 2nd, 2025, with the instruction-tuned variant released today and a reasoning variant planned for release later in the fall.

## Limits

- The announcement is a product announcement, not a technical report: it gives no parameter counts beyond 32 billion total and 9 billion active, no optimizer, learning rate, batch size or precision, and no exact number of training tokens seen.
- It gives the ratio of Mamba-2 to transformer layers but not the depth, widths or the number of experts.
