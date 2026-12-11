---
type: paper
title: "Retentive Network: A Successor to Transformer for Large Language Models"
authors: [Yutao Sun, Li Dong, Shaohan Huang, Shuming Ma, Yuqing Xia, Jilong Xue, Jianyong Wang, Furu Wei]
year: 2023
venue: arXiv preprint
arxiv: "2307.08621"
summary: The Retentive Network (RetNet), a sequence model whose retention mechanism replaces softmax attention and has parallel, recurrent and chunkwise recurrent forms, giving training parallelism and O(1) inference.
review: draft
---

## What it shows

- The retention mechanism, a linear recurrence with a fixed-size state that has a parallel form with a causal exponential-decay mask, so the same mechanism trains in parallel and infers recurrently (Section 2.1, Eqs. (1)–(7)).
- Multi-scale retention: each head has its own fixed decay, and the heads are gated with a swish gate and normalized per head with GroupNorm (Section 2.2, Eq. (8)).
- Language-modeling results at 1.3B, 2.7B and 6.7B parameters showing competitive scaling and in-context learning against Transformers, with 25–50% training memory saving and 7$\times$ training speed-up, and length-invariant inference: for a 7B model at 8k length, 8.4$\times$ faster decoding and 70% memory saving versus a Transformer with key-value caches (Sections 1, 3).

## Limits

The paper is empirical: it reports language-modeling results and task evaluations for the sizes it trains (1.3B, 2.7B, 6.7B and 13B), and its efficiency claims are measurements on its own vanilla-PyTorch implementation (Section 3.3). It states no generalization bound or expressivity result for retention, and its relation to xPos and RoPE is a similarity of formulation stated in Section 2.4 (Eq. (3)), not an empirical comparison.