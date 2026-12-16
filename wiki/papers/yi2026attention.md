---
type: paper
title: "Attention Can Hold Tokens Apart: Stable Clusters Beyond the Value Spectrum in Causal Self-Attention"
authors:
  - Jinran Yi
year: 2026
venue: arXiv preprint
arxiv: "2611.39030"
summary: "Shows that causal self-attention can have stable off-eigenvector token clusters even when the value matrix has distinct positive eigenvalues, and characterizes when repeated top eigenvalues restore consensus."
review: draft
---

## What it shows

- Defines the causal self-attention flow on the sphere with a fixed score matrix $A=\beta Q^\top K$ and value matrix $V$ (Section 2, Eq. (CSA)).
- Constructs, for every $d\ge 2$ and $N\ge 2$, value matrices with distinct positive eigenvalues, tied invertible queries and keys, and an open set of initializations for which a token converges neither to the top eigenvector nor to its antipode; the two-token equilibrium is a hyperbolic sink, and the same configuration is an attracting fixed point of the normalized residual update for every positive step size (Theorem 3.1 and Lemma 2.3).
- For two tokens in the plane derives the phase law in terms of the score gap (Section 4), and constructs a stable configuration of three clusters pairwise at least $90^\circ$ apart in the plane, $d=2$, $n=3$ (Theorem 5.1).
- When the top eigenvalue of $V$ is repeated, proves that every non-consensus equilibrium is unstable, that a token facing a consensus prefix joins it at an explicit exponential rate, and that all tokens reach consensus from almost every initialization when the number of tokens is at most the multiplicity or the complement is one-dimensional (Theorems 6.2–6.5 and Proposition 6.6).

> [!notation]
> - $N$ — the number of tokens; the source writes `n`.
> - $A$ — the score matrix, equal to $\beta Q^\top C$.
> - $\beta$ — the inverse temperature of the attention.
> - $Q$ — the query matrix.
> - $C$ — the key matrix; the source writes `K`.
> - $V$ — the value matrix.

## Limits

All results concern one attention head with fixed depth-shared matrices, causal masking, no feed-forward layers or positional encodings, and tokens normalized to the sphere; the constructed attractors are specific configurations rather than predictions for trained language models. The source notes that its model class is an idealization and that a single head's value map in a trained transformer has rank at most the head dimension, while rotary encodings make scores position dependent (Section 7).
