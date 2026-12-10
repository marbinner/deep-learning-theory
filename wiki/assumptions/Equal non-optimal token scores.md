---
type: assumption
summary: "A self-attention data set in which, within every sequence, all non-optimal tokens have the same token score, so the optimal token is the only one with a scoring advantage."
axis: data
source: "[[vasudeva2024implicit]]"
locator: "Assumption 2"
review: draft
---

Let the data be a set of sequences, each with tokens whose scores under the decoder are $\gamma_{i,\tau}$. The [[Equal non-optimal token scores]] condition (Assumption 2 of the source) holds when, for every sequence $i$ and every non-optimal token $\tau \ne \mathrm{opt}_i$, the token scores satisfy $\gamma_{i,\tau} = \gamma_i$: all non-optimal tokens of a sequence share one score. The source notes that its data example satisfies this by an appropriate choice of the decoder, and that global convergence needs such a condition, because the optimization landscape of self-attention can lead gradient descent to locally-optimal directions that do not select the optimal tokens.

> [!notation]
> - $\gamma_{i,\tau}$ — the score of token $t$ of sequence $i$ under the fixed head, which decides the optimal token.
> - $\tau$ — a token index within a sequence.
> - $\mathrm{opt}_i$ — the optimal token of sequence $i$: the token with the largest score.

```quote
Assumption 2. For any $i\in[n]$, and any $\tau\neq\texttt{opt}_{i}\in[\mathrm{T}]$, the token scores satisfy $\gamma_{i,\tau}=\gamma_{i}$.
```

## Remarks

- The condition restricts the data only: it is a condition on the token scores, not on the loss or the optimizer.
- Together with [[Nearly-orthogonal tokens]], it is the data condition under which the source proves global convergence with finite-time rates, in contrast to the local and asymptotic convergence of earlier work.