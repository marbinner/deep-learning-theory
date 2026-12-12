---
type: paper
title: "Ask, and it shall be given: On the Turing completeness of prompting"
authors: [Ruizhong Qiu, Zhe Xu, Wenxuan Bao, Hanghang Tong]
year: 2025
venue: "International Conference on Learning Representations (ICLR 2025)"
arxiv: "2411.01992"
summary: "One finite-size decoder-only transformer with hardmax attention computes every computable function: each function is encoded as a two-tape Post-Turing machine in a finite prompt."
review: draft
---

## What it shows

- Theorem 3.1 (Turing completeness of prompting): there exist a finite alphabet, a finite-size decoder-only transformer and coding schemes such that for every computable function there is a finite prompt, independent of the input, following which autoregressive generation computes the function and a readout map extracts the answer. The transformer, the alphabet and the two coding schemes are independent of the function.
- The prompt encodes the function as a two-tape Post-Turing machine (2-PTM) over a 23-token alphabet; the transformer executes the instruction sequence through its chain-of-thought steps, recording each execution step as tokens (Sections 3.1-3.4).
- Corollary 4.5: the construction computes any `TIME(t(n))` function within `O(t(n) log t(n))` CoT steps, and any two-tape `TIME(t(n))` function within `O(t(n))` steps.
- Corollary 4.7: the construction computes any `TIME(t(n))` function within `O(log(n + t(n)))` bits of precision, and decides any P language within log precision.

## Limits

- The construction uses hardmax attention as an abstraction of softmax; the concluding remarks say real-world transformers use softmax and that using hardmax instead is a limitation of the area (Appendix D).
- The transformer is a construction, not a trained model: the paper proves expressiveness of a built architecture and says nothing about whether training finds such behavior.
- Every arithmetic computation is assumed exact (footnote of Theorem 3.1).
- The complexity bounds are for the paper's own construction; the lower side (what no transformer can do) is not characterized beyond citing prior work.
