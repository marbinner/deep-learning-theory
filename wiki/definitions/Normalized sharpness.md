---
type: definition
kind: quantity
summary: A PAC-Bayesian sharpness measure in which matrix-normalized sharpness scales each layer's Hessian trace by its weight norm and normalized sharpness minimizes over row and column scales.
source: "[[tsuzuku2019normalized]]"
locator: "Equations 9, 13 and 17"
about: ["[[Flat minima]]"]
review: draft
---

For a network with weight matrices $W^{(l)}$ and training objective $\mathcal{L}$, the empirical loss on the sample $S$, define for each weight matrix the scalar

$$T^{(l)} = \sum_{i,j} \frac{\partial^2 \mathcal{L}}{\partial W^{(l)}_{ij}{}^2},$$

the sum of the diagonal entries of the Hessian with respect to the entries of $W^{(l)}$, and let $\lambda > 0$ be a penalty strength. The **matrix-normalized sharpness** is

$$\sum_l \sqrt{\lVert W^{(l)} \rVert_F^2 T^{(l)}}.$$

Let $D^{(l)}_{ij} = \partial^2 \mathcal{L} / \partial W^{(l)}_{ij}{}^2$ denote the diagonal Hessian entries. The **normalized sharpness** replaces the single variance per weight matrix by a positive row scale $\alpha_i$ and a positive column scale $\beta_j$ for each entry $W^{(l)}_{ij}$ and minimizes

$$\sum_l \min_{\alpha_i > 0,\, \beta_j > 0} \sum_{i,j} \left( D^{(l)}_{ij} \alpha_i^2 \beta_j^2 + \frac{(W^{(l)}_{ij})^2}{2\lambda \alpha_i^2 \beta_j^2} \right).$$

> [!notation]
> - $\lVert \cdot \rVert_F$ — the Frobenius norm.
> - $T^{(l)}$ — the sum of the diagonal entries of the Hessian with respect to the entries of $W^{(l)}$; the source writes it `H^{(l)}`.
> - $D^{(l)}_{ij}$ — the diagonal Hessian entry $\partial^2 \mathcal{L} / \partial W^{(l)}_{ij}{}^2$; the source writes the second partial derivative directly.
> - $\alpha_i$ — the positive scale associated with row $i$; the source writes it `\sigma_i`.
> - $\beta_j$ — the positive scale associated with column $j$; the source writes it `\sigma'_j`.

```quote
For the sake of notational simplicity, we introduce the following quantity for each weight matrix $W^{(l)}$.

$$H^{(l)}:=\sum_{i,j}\frac{\partial^{2}\mathcal{L}_{{\mathcal{S}}}\left({{f}}\right)}{\partial W^{(l)}[i,j]\partial W^{(l)}[i,j]},$$

(9)
[...]
Thus, we can use the following as a measure of generalization:

$$\sum_{l}\sqrt{\|{W^{(l)}}\|_{\mathrm{F}}^{2}H^{(l)}}.$$

(13)

We refer to this quantity as matrix-normalized sharpness.
[...]
Applying the same discussion as Sec. 4.2, we define normalized sharpness as the sum of the solutions of the following optimization problem defined for each weight matrix.

$$\min_{{\boldsymbol{\sigma}},{\boldsymbol{\sigma^{\prime}}}}\sum_{i,j}\left(\frac{\partial^{2}\mathcal{L}_{{\mathcal{S}}}\left({{f}}\right)}{\partial W[i,j]\partial W[i,j]}(\sigma_{i}\sigma^{\prime}_{j})^{2}+\frac{W[i,j]^{2}}{2\lambda(\sigma_{i}\sigma^{\prime}_{j})^{2}}\right).$$

(17)
```

## Remarks

- Matrix-normalized sharpness is Equation 13 of the source and is invariant to the layerwise rescaling of Dinh et al. (Section 4.2).
- The source states that normalized sharpness, Equation 17, provides improved invariance over matrix-normalized sharpness; it introduces row and column variance parameters in response to the row and column scaling of Section 5.1 (Sections 5.1 and 5.2).
- The source defines the measure as a sum over layers of the solutions of the per-matrix optimization problems; the inner minimization is over the row and column scales of that matrix.
- The source uses a normalized-softmax-cross-entropy surrogate loss for the second derivatives in its experiments.
