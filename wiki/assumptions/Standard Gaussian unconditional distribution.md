---
type: assumption
summary: The unconditional data distribution is the standard Gaussian on the data space.
axis: data
source: "[[jin2025stagewise]]"
locator: "Assumption 3.1, A1"
review: draft
---

The unconditional data density is $q(u)=\mathcal{N}(0, I_d)$ on $\mathbb{R}^d$.

```quote
(A1) Unconditional Distribution. $p_{0}({\bm{x}})=\mathcal{N}(\mathbf{0},{\mathbf{I}}_{d})$.
This aligns with the standard Gaussian prior used in latent diffusion models, making it both realistic and analytically convenient.
```

> [!notation]
> - $u$ — a data point in $\mathbb{R}^d$.
> - $q$ — a density on the data space: here the unconditional data density. The source writes `$p_0$`.
