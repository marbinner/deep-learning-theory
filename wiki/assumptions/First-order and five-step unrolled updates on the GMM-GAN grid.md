---
type: assumption
summary: The GMM-GAN heatmap experiments run simultaneous first-order updates or unrolled updates with five unrolling steps, constant step size 0.3, for 3000 iterations.
axis: algorithm
source: "[[li2018limitations]]"
locator: "Section 5"
review: draft
---

The heatmap experiments of [[li2018limitations]] run simultaneous first-order dynamics for 3000 iterations with constant step size $0.3$, and repeat the comparison with unrolled discriminator dynamics using five unrolling steps.

```quote
For each of these grid points, we randomly chose a set of initial discriminator intervals, and ran the first order dynamics for 3000 iterations, with constant stepsize $0.3$.
[...]
We also did the same thing for the optimal discriminator dynamics, and for unrolled discriminator dynamics with 5 unrolling steps, as described in (Metz et al., 2017), which attempt to match the optimal discriminator dynamics.
```
