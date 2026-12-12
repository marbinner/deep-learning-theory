---
type: paper
title: "Hungry Hungry Hippos: Towards Language Modeling with State Space Models"
authors: [Daniel Y. Fu, Tri Dao, Khaled K. Saab, Armin W. Thomas, Atri Rudra, Christopher Ré]
year: 2023
venue: "International Conference on Learning Representations (ICLR) 2023, Spotlight"
arxiv: "2212.14052"
summary: "Introduces H3, a state-space layer that stacks a shift state space model and a diagonal state space model with multiplicative interactions, and FlashConv, an efficient algorithm for training state space models."
review: draft
---

## What it shows

- Defines the H3 layer: the input is projected into queries, keys and values, the keys pass through a state space model whose state matrix is a shift matrix, the result is multiplied elementwise with the values and passed through a state space model whose state matrix is diagonal, and the output is multiplied elementwise with the queries (Section 3.2, Algorithm 1).
- Shows that a two-layer H3 model solves the induction-head and associative-recall synthetic tasks where S4D and gated state spaces fail, reaching 100.0 and 99.8 percent accuracy against 35.6 and 86.0 for S4D (Table 2, Section 3.3).
- Reports that a 12-layer, 125M-parameter H3 model trained for 50B tokens comes within 0.4 perplexity of Transformers on OpenWebText, and that a 125M-parameter hybrid H3-attention model with two attention layers outperforms Transformers there by 1.0 perplexity (Section 3.3, Table 3).
- Proves that the H3 layer takes $O(m^{2}T+mT\log T)$ time and $O(mT)$ space for sequence length $T$ and hidden dimension $m$, with the head dimension of order one (Proposition 1, Appendix D.3).

> [!notation]
> - $T$ — the length of the sequence.

- Proposes FlashConv, a fused block FFT and state-passing algorithm, and reports that it speeds up S4 on the Long Range Arena benchmark by $2\times$ (Section 6) and trains H3 $4$--$8\times$ faster than attention for long sequences (Section 1).

## Limits

The language-modeling results are empirical, at sizes up to 2.7B parameters, and the paper reports that it did not tune the hyperparameters of its H3 language models (Appendix E.4). The formal expressivity result is a construction of weights that solves the associative-recall task, not a statement about what trained models learn (Appendix D.1); the induction-head and associative-recall results in Table 2 are from trained two-layer models.
