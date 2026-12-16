---
type: definition
kind: property
summary: A feature in superposition is in non-linear superposition if some decoder recovers it but no linear decoder does within the tolerance.
source: "[[prieto2026from]]"
locator: "Definition 3"
uses: ["[[Per-feature coefficient of determination]]", "[[Linear superposition]]"]
review: draft
---

Let $F$ be a set of features in superposition as in Definition 1, let $E \in \mathbb{R}^{m\times d}$ be the encoder, and let $\varepsilon>0$. A feature $j \in F$ is in **non-linear superposition** if:

1. there exists a decoder $\psi:\mathbb{R}^{m}\to\mathbb{R}^{d}$ with $\rho_j^2(E,\psi)\ge 1-\varepsilon$, and
2. every linear decoder $\psi_{\mathrm{lin}}:\mathbb{R}^{m}\to\mathbb{R}^{d}$ satisfies $\rho_j^2(E,\psi_{\mathrm{lin}})<1-\varepsilon$,

where $\rho_j^2$ is the [[Per-feature coefficient of determination|per-feature coefficient of determination]].

```quote
Definition 3 (Non-linear Superposition) . A feature $i\in F$ is in non-linear superposition if:
- 1.
There exists a decoder $\psi$ with $R^{2}_{i}(\mathbf{W},\psi)\geq 1-\varepsilon$, and
- 2.
For all linear decoders $\psi_{\text{lin}}$, we have $R^{2}_{i}(\mathbf{W},\psi_{\text{lin}})<1-\varepsilon$.
```

> [!notation]
> - $F$ — a set of features represented in superposition.
> - $E$ — the encoder matrix of the autoencoder.
> - $\psi$ — a decoder from the latent space to the feature space, not required to be linear.
> - $\psi_{\mathrm{lin}}$ — a linear decoder from the latent space to the feature space.
> - $\varepsilon$ — the reconstruction tolerance: the fraction of the feature's variance that may remain unrecovered.

## Remarks

- The source writes the encoder as `W` and the feature index as `i`; this note writes them $E$ and $j$. The source names the set of features `F` and assumes it is in superposition; this note makes that assumption explicit.
- A feature can be reconstructed to tolerance by a non-linear decoder while no linear decoder reaches that tolerance; this is the situation in which a ReLU or another nonlinearity is doing work that a linear read-out cannot do. The distinction is the source's criterion for whether superposition is being used for linear or non-linear reconstruction.
