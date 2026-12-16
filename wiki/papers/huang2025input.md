---
type: paper
title: "Understanding Input Selectivity in Mamba: Impact on Approximation Power, Memorization, and Associative Recall Capacity"
authors: ["Ningyuan Teresa Huang", "Miguel Sarabia", "Abhinav Moudgil", "Pau Rodriguez", "Luca Zappella", "Federico Danieli"]
year: 2025
venue: "International Conference on Machine Learning (ICML) 2025"
arxiv: "2506.11891"
summary: Proves that a one-layer Mamba or Mamba-2 model solves multi-query associative recall exactly with an embedding and a state that grow only with the number of key-value pairs, and that the input-independent S4D mixer needs a larger embedding.
review: draft
---

## What it shows

- **The S6 layer represents projections onto Haar wavelets, which the diagonal S4D layer cannot** (Theorem 1 and Corollary 1): a combination of three Mamba basis functions, on the input augmented with a time positional encoding, approximates a projection onto a Haar wavelet within any given error; and for a piecewise-constant function with $q$ discontinuities, the $L_2$ error of $N$ basis functions falls exponentially in $N$, as $2^{-N/(3q)}$, while the basis functions of the S4D layer give an error that falls only as $N^{-1}$.
- **A one-layer Mamba model solves multi-query associative recall** (Theorem 2): there is a one-layer Mamba model without gating that solves the task with a number of key-value pairs on an embedding and a state that grow linearly in the number of pairs, up to a logarithmic factor in the vocabulary size.
- **Mamba-2 needs a state that is only logarithmic in the number of pairs** (Theorem 3): with the three independent convolutions of Mamba-2, a one-layer model solves the same task on an embedding and a state that grow only logarithmically in the number of pairs.
- **An input-independent state space layer is not the obstacle** (Theorem 4, and Table 3 of the paper): a one-layer Mamba with an S4D mixer also solves the task exactly, on a larger embedding space and a state of size one; that construction retrieves the pair with the gating branch of the block, since its SSM layer has no input selectivity, so selectivity buys a smaller model rather than solvability.
- **A variant solves induction heads with a size independent of the sequence length** (Lemma 3 and Remark 5): with the state matrix made input-dependent along the state dimension, a one-layer model solves induction heads on an embedding and a state that grow linearly in the vocabulary size, where the two-layer transformer constructions the paper cites scale with the sequence length.
- **The prescribed sizes are tight in practice, with one stated exception** (Section 5.1 and Appendices D.2 and D.3): the model sizes the constructions ask for are close to the line between the trained models that reach exact accuracy and those that do not, on Mamba, Mamba-2 and S4D mixers, over grids of the number of pairs and of the embedding dimension with the state size fixed per architecture (Figures 2 and A.2), and a sweep over the state size itself shows training failing for Mamba below the prescribed $N=\kappa$ and for Mamba-2 below its bound (Figure A.3). The paper names one exception: for Mamba-2 on the simplest task of $\kappa = 4$, $100\%$ accuracy is reached even below the theoretical curve, which it attributes to the asymptotic character of the Johnson–Lindenstrauss bound and to the possibility of a more efficient solution than the one theorized (Appendix D.3).

> [!notation]
> - $N$ — the size of the state of the selective layer, in the sense of Theorems 2 to 4.
> - $\kappa$ — the number of key-value pairs of the task, as in [[Multi-query associative recall task]].
> - $q$ — the number of discontinuities of the piecewise-constant function of Corollary 1.

## Limits

- The theorems are constructions: the weights are written down, and the paper says its analysis "does not consider the aspects of optimization and generalization" (Section 6).
- The task is the multi-query associative recall of [[arora2023zoology]], with the keys drawn from a set of its own size and the values and the noise from a vocabulary of its own, the pairs written first and the keys shuffled among noise tokens afterwards; the paper scores the query positions alone.
- The bounds are on the embedding size and the state size of one layer, and say nothing about the number of parameters of a full model or about training time.
- The paper extends its analysis to induction heads and to a variant of the S6 mixer, and names induction heads with several hops, sequential function composition and pointer value retrieval as tasks it does not treat (Section 6).
- The empirical part is on synthetic tasks at small sizes, and confirms the prescribed sizes rather than measuring a law.