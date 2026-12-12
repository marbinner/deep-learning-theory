---
type: paper
title: "Linformer: Self-Attention with Linear Complexity"
authors:
  - Sinong Wang
  - Belinda Z. Li
  - Madian Khabsa
  - Han Fang
  - Hao Ma
year: 2020
venue: arXiv preprint
arxiv: "2006.04768"
summary: "Shows that the self-attention matrix is well approximated by a low-rank matrix and projects its keys and values to a fixed length, reducing self-attention to O(n) time and space in the sequence length."
review: draft
---

The paper introduces Linformer attention. A head of the Linformer projects the keys and the values of a sequence to a fixed length with learned projection matrices, and computes scaled dot-product attention between the queries and the projected keys, whose context matrix is rectangular. For a projected length independent of the sequence length, the per-layer cost is therefore linear in the sequence length; the paper proves (Theorem 2) that for a projected length of order the dimension over the squared error, the output of the projected head approximates that of the standard head to that error with high probability. The projections can be shared across heads and layers, and a projection shared across every layer, head and key or value almost matches the non-shared model in validation perplexity.

## Limits

The approximation theorems hold for projections constructed by a Johnson–Lindenstrauss argument; the trained projections are learned. The experiments are pretraining perplexity, fine-tuning on SST-2, IMDB, QNLI and QQP — the paper calls the three GLUE tasks by that name in its introduction — and inference-time speed and memory up to sequence length 65536 (Table 3); the model it compares against RoBERTa is not sized in the paper, which states only that RoBERTa-base is a 12-layer transformer.
