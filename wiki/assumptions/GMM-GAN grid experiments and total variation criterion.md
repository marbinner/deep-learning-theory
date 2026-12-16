---
type: assumption
summary: On the GMM-GAN, the data means are (-0.5, 0.5), initial generator means range over a grid in [-1, 1], discriminator intervals start randomly, and convergence means total variation distance below 0.1.
source: "[[li2018limitations]]"
locator: "Section 5"
assumes: ["[[GMM-GAN heatmap data and initialization]]", "[[Total variation convergence criterion on the GMM-GAN]]"]
review: draft
---

In the heatmap experiments of [[li2018limitations]], the data means are fixed at $(-0.5,0.5)$, each initial generator mean ranges over a grid in $[-1,1]$, initial discriminator intervals are drawn at random, and convergence means total variation distance to the data distribution below $0.1$. The assumption consists of two conditions:

- the data and initialization setup: the fixed data means, the grid of initial generator means, and the random initial discriminator intervals ([[GMM-GAN heatmap data and initialization]]);
- the convergence criterion: total variation distance below $0.1$, realized by the union-of-intervals discriminator of the model ([[Total variation convergence criterion on the GMM-GAN]]).

```quote
We set $\mu^{*}=(-0.5,0.5)$ as in Figure 1.
We then set a grid for the $\widehat{\mu}$, so that each coordinate is allowed to vary from $-1$ to $1$.
For each of these grid points, we randomly chose a set of initial discriminator intervals, and ran the first order dynamics for 3000 iterations, with constant stepsize $0.3$.
We then repeated this 120 times for each grid point, and plotted the probability that the generator converged to the truth, where we say the generator converged to the truth if the $\mathrm{TV}$ distance between the generator and optimality is $<0.1$.
```
