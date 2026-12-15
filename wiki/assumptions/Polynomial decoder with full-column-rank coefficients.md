---
type: assumption
summary: The decoder of the causal representation model is a finite-degree polynomial whose coefficient matrix over the monomials has full column rank.
axis: architecture
source: "[[ahuja2023interventional]]"
locator: "Assumption 4.2"
review: draft
---

In a [[Causal representation model (definition)|causal representation model]], the decoder $g : \mathbb{R}^r \to \mathbb{R}^d$ is a polynomial of finite degree $q$ in the coordinates of $z$, with coefficient matrix $G$ over the monomials up to degree $q$ of full column rank.

```quote
The decoder $g$ is a polynomial of finite degree $p$ whose corresponding coefficient matrix $G$ has full column rank. Specifically, the decoder $g$ is determined by the coefficient matrix $G$ as follows, $$g(z)=G[1,z,z\bar{\otimes}z,\cdots,\underbrace{z\bar{\otimes}\cdots\bar{\otimes}\;z}_{p\;\text{times}}]^{\top}\qquad\forall z\in\mathbb{R}^{d},$$ where $\bar{\otimes}$ represents the Kronecker product with all distinct entries; for example, if $z=[z_{1},z_{2}]$, then $z\bar{\otimes}z=[z_{1}^{2},z_{1}z_{2},z_{2}^{2}]$.
```

> [!notation]
> - $q$ — the degree of the polynomial decoder.
> - $G$ — the coefficient matrix of the polynomial decoder.

## Remarks

The source writes the polynomial degree as `p`, which this wiki uses for the number of trainable parameters, so this note writes $q$. The assumption is on the `architecture`: it restricts the class of functions that render the latent variables as observations. The source shows that the full-column-rank condition, together with positive degree $q > 0$, makes the decoder injective (Lemma A.1), and that it requires the observation dimension to be at least the number of monomials of degree at most $q$ unless the coefficient matrix is sparse.
