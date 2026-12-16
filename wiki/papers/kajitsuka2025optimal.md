---
type: paper
title: "On the Optimal Memorization Capacity of Transformers"
authors: [Tokio Kajitsuka, Issei Sato]
year: 2025
venue: "ICLR 2025"
arxiv: "2409.17677"
summary: Shows that a transformer of width 14 and depth square-root in the number of examples memorizes next-token labels with square-root many parameters, matching a lower bound, and analyzes sequence-to-sequence memorization.
review: draft
---

## What it shows

- Defines a transformer as a stack of blocks, each a residual self-attention layer followed by a residual ReLU feed-forward layer, with token-wise input and output linear maps; width is the maximum of the embedding dimension, the total head dimension and the feed-forward hidden dimension, and depth is the number of blocks (Section 3.2, Eqs. (2)–(4)). See [[Transformer with residual attention and feed-forward blocks (definition)]].
- Introduces token-wise $(r,\delta)$-separatedness of input sequences (Assumption 4.1) and the consistency condition on labels that permutation equivariance forces (Theorem 4.1, item 1).
- Proves that any consistently labelled dataset of $n$ sequences of length $T$ that is token-wise separated with $r\ge1$ and $0<\delta\le1$ can be memorized for next-token prediction by a transformer of width 14 and depth $\tilde O(\sqrt n)$, using $\tilde O(d+\sqrt n)$ parameters, when the sequence length, the number of classes and $r/\delta$ grow at most polynomially in $n$ (Theorem 4.1 and Remark 4.3). See [[A transformer of width 14 memorizes next-token labels with square-root many parameters]].
- Proves that a transformer which shatters $n$ distinct constant-token sequences needs at least $\Omega(\sqrt n)$ parameters (Theorem 4.2). See [[Shattering constant-token sequences needs square-root many parameters]].
- Shows the sequence-to-sequence analogue: memorizing all labels of $n$ sequences of length $T$ needs $\tilde O(\sqrt{nT})$ parameters (Corollary 4.1), and for hardmax attention at least $\Omega(\sqrt{nT/\log(nT)})$ parameters are necessary (Theorem 4.3).
- Shows the next-token construction uses $\tilde O(n)$ bits in total when $d=\tilde O(\sqrt n)$, with bit complexity $\tilde O(\log d+\sqrt n)$ per parameter, optimal up to logarithmic factors for binary labels (Remark 4.4).

> [!notation]
> - $T$ — the sequence length; the source writes it `n`, which this wiki gives to the number of training examples.
> - $r$ — the bound on the Euclidean norm of a token.
> - $\delta$ — the minimum Euclidean distance between two non-equal tokens.

## Limits

- The lower bound of Theorem 4.2 is for transformers in the paper's architecture on constant-token sequences; the sequence-to-sequence lower bound of Theorem 4.3 holds for hardmax attention, and whether softmax attention needs $\Omega(\sqrt{nT})$ parameters is stated as an open problem (Section 4.3).
- The results are constructions of parameters, not statements about training; the paper does not analyse whether optimization finds the construction.
- The upper bound requires the sequence length, number of classes and $r/\delta$ to be polynomial in the number of sequences, and the width is fixed at 14.
- The source's experiments test a single-layer self-attention used as averaging on real and synthetic data (Appendix H), not the full depth construction.
