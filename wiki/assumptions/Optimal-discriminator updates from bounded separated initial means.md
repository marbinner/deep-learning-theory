---
type: assumption
summary: The data and generator start with bounded, separated Gaussian means and every update uses the discriminator that is exactly optimal for the current generator.
source: "[[li2018limitations]]"
locator: "Section 3, Eq. (8); Theorem 4.1"
assumes: ["[[Bounded and separated Gaussian data and initial generator means]]", "[[Optimal-discriminator updates]]"]
review: draft
---

The assumption consists of two conditions:

- the data means and the generator's initial means lie in a fixed bounded box, the two data means are separated by a fixed margin, and the two initial generator means are separated by a fixed margin ([[Bounded and separated Gaussian data and initial generator means]]);
- at each step the discriminator is chosen to maximize the game exactly for the current generator, and the generator takes one gradient step in that direction ([[Optimal-discriminator updates]]).

```quote
Fix $\delta>0$ sufficiently small and $C>0$.
Let $\mu^{*}\in\R^{2}$ so that $|\mu^{*}_{i}|\leq C$, and $|\mu^{*}_{1}-\mu^{*}_{2}|\geq\delta$.
Then, for all initial points $\widehat{\mu}^{(0)}$ so that $|\widehat{\mu}^{(0)}_{i}|\leq C$ for all $i$ and so that $|\widehat{\mu}^{(0)}_{1}-\widehat{\mu}^{(0)}_{2}|\geq\delta$, if we let $\eta=\poly(1/\delta,e^{-C^{2}})$ and $T=\poly(1/\delta,e^{-C^{2}})$, then if $\widehat{\mu}^{(T)}$ is specified by the optimal discriminator dynamics, we have $d_{\mathrm{TV}}(G_{\mu^{*}},G_{\widehat{\mu}^{(T)}})\leq\delta$.
```
