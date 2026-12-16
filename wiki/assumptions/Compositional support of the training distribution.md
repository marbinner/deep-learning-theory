---
type: assumption
summary: The training and test distributions have the same marginal support for every component latent.
axis: data
source: "[[wiedemer2023compositional]]"
locator: "Section 3.2, Definition 2"
review: draft
---

The training distribution $P$ over the vector of component latents $\zeta$ has **compositional support** with respect to the test distribution $Q$ when, for every component, the marginal supports of $P$ and $Q$ agree and lie in the latent space of that component. Every component value that occurs in the test distribution therefore occurs in the training distribution; only the combinations of values differ.

```quote
Given two arbitrary distribution $P,Q$ over latents $\boldsymbol{z}=(\boldsymbol{z}_{1},...,\boldsymbol{z}_{K})\in\mathcal{Z}=\mathcal{Z}_{1}\times\cdots\times\mathcal{Z}_{K}$, $P$ has compositional support w.r.t. $Q$ if

$$\supp P_{\boldsymbol{z}_{k}}=\supp Q_{\boldsymbol{z}_{k}}\subseteq\mathcal{Z}_{k}\quad\forall k\in[K].$$
```

> [!notation]
> - $P$ — the training distribution over component latents.
> - $Q$ — the test distribution over component latents.
> - $\zeta$ — the vector of component latents; its entries are written $\zeta_k$. The source writes this vector bold as `z`.

## Remarks

- The condition is necessary for the notion of compositional generalization in [[wiedemer2023compositional]]: if the test distribution contains a component value absent from training, the source treats the problem as interpolation or extrapolation rather than composition (Section 3.2).
- The condition says nothing about combinations: a training distribution supported only on the axes of a product space satisfies it while the test distribution covers the whole product.
