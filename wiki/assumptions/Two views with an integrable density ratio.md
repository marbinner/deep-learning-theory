---
type: assumption
summary: The joint law of two views has a density with respect to the product of its marginals, and this density has a finite mean under the joint law.
axis: data
source: "[[arbel2026peira]]"
locator: "Assumption (A), Appendix A.1"
uses: ["[[Nonlinear canonical correlations of two views]]"]
review: draft
---

The joint law of the two views $x_1$ and $x_2$ has a density $\rho(x_1, x_2)$ with respect to the product of its two marginal laws, and

$$\mathbb{E}\bigl[\rho(x_1, x_2)\bigr] < \infty ,$$

where the expectation is over the joint law.

```quote
The density ratio $f(x,y)$, i.e., Radon-Nikodym derivative, of $\mathbb{P}$ with respect to $\mathbb{P}_{X}\otimes\mathbb{P}_{Y}$ exists and is integrable under $\mathbb{P}$, i.e., $\mathbb{E}[f(x,y)]<\infty$.
```

> [!notation]
> - $\rho$ — the density of the joint law of the two views with respect to the product of its marginals.

## Remarks

- Under this condition the two views have [[Nonlinear canonical correlations of two views|canonical correlations and canonical directions]], and if there are infinitely many correlations they tend to zero (Appendix A.2 and Proposition A.1 of the source, which credits Michaeli et al. 2015).
- It rules out views that determine each other, such as two equal copies of a continuous input.
- It holds, for example, on a compact input space when the two views come from a pair of latent samples, each perturbed by noise of its own, and the noise densities are bounded above and away from zero (Remark A.1 of the source).
