---
type: assumption
summary: The training support lies in an open set and, at each component latent value, spans the composition function's derivatives with full rank.
axis: [data, target]
source: "[[wiedemer2023compositional]]"
locator: "Section 3.3, Definition 3"
review: draft
---

The training distribution $P$ over component latents $\zeta$ has **sufficient support** with respect to a compositional representation of a target function with composition function $C$ when its support lies in an open set and, for every value of a component latent, there is a finite set of training points with that value at which the sum of the total derivatives of $C$ with respect to the component representation has full row rank, equal to the dimension of the component representation space. The condition depends on the composition function as well as on the support.

```quote
A distribution $P$ over latents $\boldsymbol{z}=(\boldsymbol{z}_{1},...,\boldsymbol{z}_{K})\in\mathcal{Z}$, has sufficient support w.r.t. a compositional representation of a function $\boldsymbol{f}$, if $\supp P$ is in an open set and for any latent value $\boldsymbol{z}_{k}^{*}$, there exists a (finite) set of points $P^{\prime}_{k}(\boldsymbol{z}_{k}^{*})\subseteq\{\boldsymbol{p}\in\supp P|\boldsymbol{p}_{k}=\boldsymbol{z}_{k}^{*}\}$ for which the sum of total derivatives of $\boldsymbol{C}$ has full rank. That is,

$$\rank\sum_{\boldsymbol{p}\in P^{\prime}_{k}(\boldsymbol{z}_{k}^{*})}\frac{\partial\boldsymbol{C}}{\partial\boldsymbol{\varphi}_{k}}\big(\boldsymbol{\varphi}(\boldsymbol{p})\big)=M,$$

where $M$ is the dimension of the component space $\mathcal{\tilde{X}}_{k}\subseteq\mathbb{R}^{M}$.
```

> [!notation]
> - $P$ — the training distribution over component latents.
> - $\zeta$ — the vector of component latents; its entries are $\zeta_k$. The source writes it bold as `z`.
> - $\zeta_k^\star$ — a value of component $k$; the source writes it `z_k^*`.
> - $C$ — the composition function that combines component representations into a data point.

## Remarks

- The full-rank condition is what lets a proof reconstruct the Jacobian of each component function from the Jacobian of the composition (Section 3.3). The source notes that whether support is sufficient depends strongly on the composition function.
- The source writes the support as `\supp P`. The condition combines with [[Compositional support of the training distribution]] in Theorem 1 of [[wiedemer2023compositional]].
