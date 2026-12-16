---
type: definition
kind: property
summary: A feature in superposition is in linear superposition if a linear decoder recovers it to within a tolerance measured by its coefficient of determination.
source: "[[prieto2026from]]"
locator: "Definition 2"
uses: ["[[Per-feature coefficient of determination]]"]
review: draft
---

Let $F$ be a set of features in superposition in the sense of Definition 1: for every $i\in F$ there is $j\in F$ with $j\neq i$ such that $\langle E_{\cdot,i},E_{\cdot,j}\rangle\neq 0$, and there exists a decoder $\psi:\mathbb{R}^{m}\to\mathbb{R}^{d}$ such that $\rho_i^2(E,\psi)\ge 1-\varepsilon$ for all $i\in F$. A feature $j\in F$ is in **linear superposition** to tolerance $\varepsilon>0$ if there exists a linear decoder $\psi_{\mathrm{lin}}:\mathbb{R}^{m}\to\mathbb{R}^{d}$ such that

$$\rho_j^2(E,\psi_{\mathrm{lin}}) \ge 1-\varepsilon,$$

where $E \in \mathbb{R}^{m\times d}$ is the encoder and $\rho_j^2$ is the [[Per-feature coefficient of determination|per-feature coefficient of determination]] of feature $j$.

```quote
Definition 2 (Linear Superposition) . Let $F$ be a set of features in superposition. A feature $i\in F$ is in linear superposition if there exists a linear decoder $\psi_{\text{lin}}:\mathbb{R}^{m}\to\mathbb{R}^{d}$ such that $R^{2}_{i}(W,\psi_{\text{lin}})\geq 1-\varepsilon$.
```

> [!notation]
> - $F$ — a set of features represented in superposition.
> - $E$ — the encoder matrix of the autoencoder.
> - $\psi$ — a decoder from the latent space to the feature space, not required to be linear.
> - $\psi_{\mathrm{lin}}$ — a linear decoder from the latent space to the feature space.
> - $\varepsilon$ — the reconstruction tolerance: the fraction of the feature's variance that may remain unrecovered.

## Remarks

- The source writes the encoder as `W` and the feature index as `i`; this note writes them $E$ and $j$, as in [[Per-feature coefficient of determination]].
- Linear superposition is a property of a feature in a learned geometry, not a property of the data alone: the same feature can be in linear superposition under one architecture or width and in [[Non-linear superposition|non-linear superposition]] under another. The source uses the definition to test learned feature directions by training a linear decoder from the latent code.
