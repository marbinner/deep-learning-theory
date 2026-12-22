---
type: assumption
axis: regime
summary: The length of the sequence, divided by the largest number of leaves of a tree in the causal graph, exceeds a polynomial in the alphabet size and in the inverse margin of the data.
source: "[[nichani2024transformers]]"
locator: "Definition 4 and Theorem 1"
review: draft
---

In [[Random sequences with a latent causal tree]], the **effective sequence length** is

$$T_{\mathrm{eff}}=\frac{T}{\text{largest number of leaves of a tree in the causal graph}} .$$

It is at least some polynomial in the alphabet size $q$ and in $1/\gamma$, where $\gamma$ is the margin in the [[Symmetric non-degenerate prior over transition matrices|condition on the prior]].

```quote
Let $L_{i}$ denote the number of leaves of tree $\mathcal{T}_{i}$. Then, $T_{\text{eff}}:=\frac{T}{\max_{i=1}^{k}L_{i}}$. [...] The effective sequence length roughly captures the number of independent samples present in the sequence $s_{1:T}$, and is related to the mixing time of the process on $\mathcal{G}$.
```

> [!notation]
> - $T_{\mathrm{eff}}$ — the effective sequence length.

## Remarks

- For a Markov chain, and for a list of pairs, every tree has one leaf and $T_{\mathrm{eff}}=T$.
- The condition says that the context holds many examples of every transition. The source contrasts this with an earlier analysis of the [[Simplified two-layer transformer with frozen embeddings|two-layer transformer with frozen embeddings]], which needs an alphabet much larger than the context is long.
