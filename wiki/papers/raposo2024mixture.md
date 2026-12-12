---
type: paper
title: "Mixture-of-Depths: Dynamically allocating compute in transformer-based language models"
authors: [David Raposo, Sam Ritter, Blake Richards, Timothy Lillicrap, Peter Conway Humphreys, Adam Santoro]
year: 2024
venue: arXiv preprint
arxiv: "2404.02258"
summary: Introduces Mixture-of-Depths, a router that sends a learned top-k subset of the tokens through each transformer block's self-attention and MLP and routes the rest around it by a residual connection, under a static per-block compute budget.
review: draft
---

## What it shows

- Introduces [[Mixture of depths]], in which a linear router scores every token of a sequence of length `S`, and the `C` tokens with the largest scores take the block's self-attention and MLP while the rest pass around it by a residual connection, under a static compute budget (Section 3.4, Equation (1)).
- Reports that expert-choice routing is used because it needs no auxiliary balancing loss, lets relative router weights rank which tokens most need the block, and one top-$k$ operation splits the tokens into two mutually exclusive sets (Section 3.3); stochastic routing performs drastically worse than the baseline (Section 4.1, Figure 3).
- Reports that routing every other block is crucial for strong performance and that a capacity of 12.5% of the sequence, 87.5% of tokens routing around, is best, with performance degrading below it (Section 4.1, Figure 3).
- Reports that MoD matches the isoFLOP-optimal baseline while using a fraction of the FLOPs per forward pass: a 220M-parameter variant slightly outperforms the isoFLOP-optimal 220M baseline and steps upwards of 60% faster (Section 4.1, Figure 3).
- Reports that the top-$k$ operation is non-causal, and that either a binary-cross-entropy auxiliary loss on the router outputs (about 0.2-0.3% effect on the language modelling objective) or a small auxiliary MLP predictor lets the model sample autoregressively with little degradation, the predictor being upwards of 97% accurate (Sections 3.5 and 4.2).
- Reports that MoD integrates with mixture-of-experts models (MoDE), staged before self-attention or integrated as "no-op" experts among the MLP experts, with the integrated variant distinctly better (Section 4.3).

## Limits

- The results are empirical, on decoder-only transformers trained on the language modelling objective at FLOP budgets up to 1e20, with models from 60M to 3B parameters (Section 3.6, Section 4.1); no theorem is stated.
- The capacity `C` is fixed by hand and the number of tokens per block is not adaptive to the input at test time; the compute saved is predictable in total (Abstract).
- The router weight is multiplied by the block output only for routed tokens; the paper notes versions that also scale bypassed tokens were tried, and that scaling only the routed tokens "seem[ed] to be sufficient—and implementationally simpler" (Section 3.4).
