---
type: definition
kind: object
axis: architecture
summary: A two-latent model in which a residual latent acquires a fraction alpha of a feature direction, interpolating between an orthogonal decomposition, partial absorption and a full split.
source: "[[jin2026crosssample]]"
locator: "Section 3, equations (5)-(6)"
review: draft
---

The **cross-latent feature leakage** model is a two-latent description of feature splitting and absorption. There are two ideal unit orthogonal directions $u_1$ and $u_2$, where $u_1$ carries a semantic feature and $u_2$ carries orthogonal residual components. In a sparse autoencoder the learned latent directions can deviate from this basis: with leakage parameter $\alpha \in [0,1]$,

$$\tilde u_1 = u_1, \qquad \tilde u_2 = \frac{(1-\alpha) u_1 + \alpha u_2}{\lVert (1-\alpha) u_1 + \alpha u_2 \rVert}.$$

When $\alpha = 0$ the learned latents are orthogonal and there is no leakage; when $\alpha = 1$ the second latent aligns fully with the first and the feature is split into two disjoint latents; partial leakage $0 < \alpha < 1$ corresponds to partial absorption. On samples $1,\dots,N_1$ only the first latent is active, and on samples $N_1+1,\dots,N_1+N_2$ both a feature component and an orthogonal residual component are present; under leakage the second latent carries a fraction $\alpha$ of the feature direction together with the residual.

```quote
In practice, sparse autoencoders often learn perturbed latent directions, denoted $L_{1}^{\prime}$ and $L_{2}^{\prime}$, that deviate from the ideal basis. We assume $L_{2}^{\prime}$ contains a fraction $\alpha\in[0,1]$ of the feature direction $L_{1}$, forming a new latent that partially overlaps with it:

$$L_{1}^{\prime}=L_{1},\quad L_{2}^{\prime}=\frac{(1-\alpha)L_{1}+\alpha L_{2}}{\|(1-\alpha)L_{1}+\alpha L_{2}\|}.$$

Here $\alpha$ quantifies the degree of cross-latent feature sharing. When $\alpha=0$, $L_{2}^{\prime}$ is perfectly orthogonal to $L_{1}^{\prime}$ (no dispersion). When $\alpha=1$, $L_{2}^{\prime}$ fully aligns with $L_{1}^{\prime}$, corresponding to a complete feature split into two disjoint latents.
```

> [!notation]
> - $u_1$ — the ideal unit latent direction that carries the semantic feature.
> - $u_2$ — the ideal unit latent direction orthogonal to $u_1$ that carries the residual.
> - $\tilde u_1$ — the learned latent direction for the feature under leakage.
> - $\tilde u_2$ — the learned latent direction for the residual under leakage.
> - $\alpha$ — the leakage parameter in $[0,1]$, the fraction of the feature direction carried by the second latent.
> - $N_1$ — the number of samples that activate only the first latent.
> - $N_2$ — the number of samples that carry both the feature component and the orthogonal residual.

## Remarks

The source writes the ideal directions as `L_1` and `L_2`, the learned directions as `L_1'` and `L_2'`, and the two sample blocks as `1,\dots,m` and `m+1,\dots,m+n`; this page writes $u_1$, $u_2$, $\tilde u_1$, $\tilde u_2$, $N_1$ and $N_2$ so that $m$ and $n$ keep their wiki meanings. The exact activation pattern under leakage is given in the source's Table 2. The model is a formalization used to state a local comparison, not a claim that every learned pair of latents has this form.
