---
type: assumption
summary: The data and the generator are mixtures of two univariate unit-variance Gaussians with equal mixing weight, and the discriminator is a union of at most two intervals.
axis: [data, architecture]
source: "[[li2018limitations]]"
locator: "Section 3, Eqs. (2) and (5)"
review: draft
---

In the GMM-GAN setting of [[li2018limitations]], the data distribution and every generator distribution are mixtures of two univariate Gaussians with unit variance and uniform mixing weight,

$$\mathcal{G}=\left\{\frac{1}{2}\mathcal{N}(\mu_1,1)+\frac{1}{2}\mathcal{N}(\mu_2,1)\mid\mu_1,\mu_2\in\mathbb{R}\right\},$$

and the discriminator class is the set of indicator functions of sets that are unions of at most two disjoint intervals.

> [!notation]
> - $\mathcal{G}$ — the generator class of the GMM-GAN.
> - $\mu$ — the pair of Gaussian means; $\mu_1$ and $\mu_2$ are the two component means.

```quote
We assume that the true distribution and the generator distributions are all mixtures of two univariate Gaussians with unit variance, and uniform mixing weights. Formally, our generator set is $\mathcal{G}$, where

$$\mathcal{G}=\left\{\frac{1}{2}\normal(\mu_{1},1)+\frac{1}{2}\normal(\mu_{2},1)\mid\mu_{1},\mu_{2}\in\R\right\}\;.$$

[...]

Now, the above discussion motivates our definition of discriminators to be

$$\mathcal{D}=\{\I_{[\ell_{1},r_{1}]}+\I_{[\ell_{2},r_{2}]}|\ell,r\in\R^{2}~\mbox{s.t.}~\ell_{1}\leq r_{1}\leq\ell_{2}\leq r_{2}\}\;.$$
```

## Remarks

- Equal mixing weight and equal unit variance are built into the setting, so it contains no low-probability mode and no difference in mode width.
- The source shows in Appendix A.1 that on this family the discriminator class realizes total variation distance, expressing the distance as the maximum over unions of two disjoint intervals.
