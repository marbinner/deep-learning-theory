---
type: assumption
summary: The number of tokens in the causal self-attention sequence tends to infinity, with positions rescaled to the unit interval.
axis: regime
source: "[[duerinckx2026kinetic]]"
locator: "Section 1.1, before Theorem 1.1"
review: draft
---

The number $N$ of tokens tends to infinity, while positions are rescaled to the interval $(0,1]$ by $\sigma=j/N$, so the causal interaction has a continuum limit and the retrieval profile is a function of the normalized source position. The leading correction to the soft accuracy is of order $O(N^{-1})$ and is the quantity whose U-shape is proved.

> [!notation]
> - $N$ — the number of tokens in the sequence.

```quote
Our first result describes the mean-field limit of the system as $N\to\infty$.
```

## Remarks

The source proves the mean-field limit and correlation errors with explicit rates in $N$ (Theorems 1.1 and 1.2) and then studies the leading correlation profile as a function of the rescaled source position $\sigma_0\in(0,1]$. The finite-$N$ approximation is stated in Eq. (1.24).
