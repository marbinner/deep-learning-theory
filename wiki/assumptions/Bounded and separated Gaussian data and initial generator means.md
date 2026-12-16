---
type: assumption
summary: The data means and the generator's initial means lie in a fixed bounded box, and the two data means and two initial generator means are each separated by a fixed margin.
axis: [data, initialization]
source: "[[li2018limitations]]"
locator: "Theorem 4.1"
review: draft
---

In the GMM-GAN of [[li2018limitations]], the data means and the generator's initial means lie in a fixed bounded box, the two data means are separated by a fixed margin, and the two initial generator means are separated by a fixed margin.

```quote
Fix $\delta>0$ sufficiently small and $C>0$.
Let $\mu^{*}\in\R^{2}$ so that $|\mu^{*}_{i}|\leq C$, and $|\mu^{*}_{1}-\mu^{*}_{2}|\geq\delta$.
Then, for all initial points $\widehat{\mu}^{(0)}$ so that $|\widehat{\mu}^{(0)}_{i}|\leq C$ for all $i$ and so that $|\widehat{\mu}^{(0)}_{1}-\widehat{\mu}^{(0)}_{2}|\geq\delta$, [...]
```

## Remarks

- The box size and the separation margin can vary between instances of the theorem; for each fixed choice, both the data means and the initial generator means must satisfy the stated bounds and separation.
