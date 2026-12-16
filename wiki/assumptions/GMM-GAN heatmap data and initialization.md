---
type: assumption
summary: The GMM-GAN heatmap experiments fix the data means at (-0.5, 0.5), vary each initial generator mean on a grid in [-1, 1], and draw random initial discriminator intervals.
axis: [data, initialization]
source: "[[li2018limitations]]"
locator: "Section 5"
review: draft
---

In the heatmap experiments of [[li2018limitations]], the data means are $(-0.5,0.5)$, each initial generator mean ranges over a grid in $[-1,1]$, and initial discriminator intervals are drawn at random.

```quote
We set $\mu^{*}=(-0.5,0.5)$ as in Figure 1.
We then set a grid for the $\widehat{\mu}$, so that each coordinate is allowed to vary from $-1$ to $1$.
For each of these grid points, we randomly chose a set of initial discriminator intervals, [...]
```
