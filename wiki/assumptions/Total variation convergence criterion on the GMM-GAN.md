---
type: assumption
summary: In the GMM-GAN heatmap experiments, the generator counts as converged when its total variation distance to the data distribution is below 0.1.
axis: objective
source: "[[li2018limitations]]"
locator: "Section 5"
review: draft
---

In the GMM-GAN heatmap experiments of [[li2018limitations]], convergence is declared when the total variation distance between the generator and the data distribution is below $0.1$, realized by the union-of-intervals discriminator of the model.

```quote
[...] we say the generator converged to the truth if the $\mathrm{TV}$ distance between the generator and optimality is $<0.1$.
```
