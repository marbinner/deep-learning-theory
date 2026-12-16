---
type: assumption
summary: The noisy point is the straight-line interpolation z_t = t x + (1-t) ε between clean data x and independent noise ε, and the velocity target is v = x - ε.
axis: [data, target]
source: "[[kim2026analyzing]]"
locator: "Section 4, Proposition 1"
review: draft
---

The clean data $x$ is drawn from a data distribution on $\mathbb{R}^D$, and the noise $\varepsilon$ is drawn independently of $x$ from $\mathcal{N}(0, I_D)$. The noisy observation at interpolation time $t \in (0,1)$ is the straight-line path between clean data $x$ and noise $\varepsilon$,

$$z_t = t x + (1 - t)\varepsilon, \qquad v = x - \varepsilon,$$

where $(x, \varepsilon)$ is sampled from the data and noise distributions. The clean-data, noise and velocity targets are therefore related by the affine identities at each $z_t$ and $t$.

> [!notation]
> - $D$ — the ambient dimension of the data.
> - $z_t$ — the noisy observation at interpolation time $t$.
> - $\varepsilon$ — the noise variable.
> - $v$ — the velocity field of the flow, the object the method regresses onto or that the interpolant has.

```quote
We consider training data $x\sim p_{\mathrm{data}}$ in $\mathbb{R}^{D}$ and noise $\epsilon\sim\mathcal{N}(0,\mathrm{I}_{D})$. [...] Assume the linear interpolation and velocity definition

$$z_{t}=tx+(1-t)\epsilon,\qquad v=x-\epsilon,\qquad t\in(0,1),$$

with $(x,\epsilon)$ sampled from the data and noise distributions. [...] Isotropic noise: $\epsilon\sim\mathcal{N}(0,\mathrm{I}_{D})$, independent of $x$.
```

## Remarks

- The wiki reserves $t$ for training time in its notation. In this line of work $t$ is the interpolation or noise time; the notes that use this assumption declare it here and in their own notation blocks where needed.
- The source uses this linear schedule for its loss-space proposition and its bottleneck analysis.
