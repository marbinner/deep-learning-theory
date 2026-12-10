---
type: assumption
summary: "A self-attention data set whose tokens are nearly orthogonal: each token's norm dominates its inner products with the non-optimal tokens of other sequences, and the optimal tokens of same-label sequences are aligned."
axis: data
source: "[[vasudeva2024implicit]]"
locator: "Assumption 1"
review: draft
---

Let the data be a set of sequences, each with tokens $x_{i,\tau}$ and an optimal token indexed by $\mathrm{opt}_i$. The [[Nearly-orthogonal tokens]] condition (Assumption 1 of the source) holds when, for every pair of sequences and tokens, $\lVert x_{i,\tau} \rVert^2 \ge 4n\Upsilon T\, |\langle x_{i,\tau}, x_{j,\tau'} \rangle|$ for the non-optimal tokens $\tau' \ne \mathrm{opt}_j$ of other sequences $j \ne i$, and $\langle x_{i,\mathrm{opt}_i}, x_{j,\mathrm{opt}_j} \rangle \ge 4n\Upsilon T\, |\langle x_{i,\tau}, x_{k,\tau'} \rangle|$ when sequences $i$ and $j$ share a label and $k$ does not. Here $n$ is the number of sequences and $T$ the number of tokens per sequence. The source's example shows that when the dimension is $\tilde\Omega(n^2 T^2)$ and the signal-to-noise ratio is high enough, Gaussian-distributed tokens satisfy this condition with high probability.

> [!notation]
> - $\Upsilon$ — the conditioning parameter of the source, measuring the variability in token-score gaps across sequences.
> - $T$ — the length of each input sequence.
> - $\tau$ — a token index within a sequence.
> - $\mathrm{opt}_i$ — the optimal token of sequence $i$: the token with the largest score.

```quote
Assumption 1 (Nearly-orthogonal Tokens). For any $i,j,k\in[n]$, and for any $\tau,\tau^{\prime}\in[\mathrm{T}]$, $\lVert{\bm{x}}_{i,\tau}\rVert^{2} \geq 4n\Upsilon\mathrm{T}|\langle{\bm{x}}_{i,\tau},{\bm{x}}_{j,\tau^{\prime}}\rangle|,\quad j\neq i,\tau^{\prime}\neq\texttt{opt}_{j}$.
```

## Remarks

- The condition restricts the data only: it is a geometric condition on the tokens, not on the loss or the optimizer.
- The source uses it to lower-bound the softmax score of the optimal token throughout the trajectory; it makes no assumption on the direction of the initialization, only on its scale.