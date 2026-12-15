---
type: assumption
summary: The number of latent factors is much smaller than the input dimension.
axis: regime
source: "[[li2025optimal]]"
locator: "Section 3.1"
review: draft
---

The input dimension $d$ is much larger than the dimension $r$ of the latent factor, so the tasks are generated from a low-dimensional latent space; the source takes the limit $r/d \to 0$.

```quote
The introduction of this low-dimensional latent factor $\bm{s}$ is motivated by the presence of low-dimensional latent structures in many real-world datasets (Yu et al., 2017; Cohen et al., 2020). [...] Below we focus on $N_{x}\gg N_{s}$ regime.
```

> [!notation]
> - $r$ — the dimension of the latent factor; the source writes it `N_s`.

## Remarks

- The source writes the input dimension as `N_x` and the latent dimension as `N_s`; this note writes them $d$ and $r$, and states the same limit as `N_s/N_x -> 0` in Theorem 3.1.
