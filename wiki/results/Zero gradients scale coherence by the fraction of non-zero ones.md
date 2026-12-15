---
type: result
summary: "Mixing a distribution of vectors with the zero vector so that a nonzero vector appears with probability rho multiplies its coherence by rho."
rigor: proved
kind: lemma
provenance: published
source: "[[chatterjee2020making]]"
locator: "Lemma 4 (Effect of zero gradients)"
independent-of: [data, target, architecture, initialization, objective, algorithm, regime]
uses: ["[[Gradient coherence]]"]
quantity: ["[[Gradient coherence]]"]
about: ["[[Coherent gradients]]"]
review: draft
---

Let $\mathcal{G}$ be a probability distribution on vectors in $\mathbb{R}^p$ with $\mathbb{E}[v^\top v] > 0$, and let $0 < \rho \le 1$. Let $\mathcal{W}$ be the distribution that draws a vector from $\mathcal{G}$ with probability $\rho$ and the zero vector with probability $1-\rho$. Then

$$\alpha(\mathcal{W}) = \rho\,\alpha(\mathcal{G}),$$

where $\alpha$ is [[Gradient coherence]].

```quote
#### Lemma 4 (Effect of zero gradients) .

If $\mathcal{W}$ denotes the distribution where with probability $p>0$ we pick a vector from $\mathcal{V}$ and with probability $1-p$ we pick the zero vector then $\alpha(\mathcal{W})=p\cdot\alpha(\mathcal{V})$.
```

> [!notation]
> - $\mathcal{W}$ — the distribution that draws from $\mathcal{G}$ with probability $\rho$ and is zero otherwise.
> - $\rho$ — the probability that a draw from $\mathcal{W}$ comes from $\mathcal{G}$ rather than being zero.

## Proof

In the source: expanding the numerator and denominator of $\alpha(\mathcal{W})$ gives a factor $\rho^2$ in the numerator and $\rho$ in the denominator, leaving $\rho\,\alpha(\mathcal{G})$.

## Remarks

- The source writes the probability of a nonzero draw as `p`; this note writes it $\rho$, because $p$ is the number of parameters in the wiki's notation.
- The result is about a distribution on vectors and holds for every choice of the parts of a learning setup; it names no model or architecture.
