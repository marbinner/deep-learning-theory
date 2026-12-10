---
type: assumption
summary: The inputs are independent draws from a centred Gaussian distribution whose covariance is a positive multiple of the identity.
axis: data
source: "[[gurbuzbalaban2021heavy]]"
locator: "Assumption (A3), Eq. (3.9)"
review: draft
---

The inputs are independent draws from the Gaussian distribution $\mathcal{N}(0, \tau^{2} I)$ in $\mathbb{R}^{d}$, for some variance $\tau^{2} > 0$ that is the same for every input. The covariance is isotropic, so the distribution is unchanged by a rotation of the input space, and its scale may be any positive number.

```quote
we will make the following additional assumption for the rest of the paper which says that the input is Gaussian. [...] (A3) $a_{i}\sim\mathcal{N}(0,\sigma^{2}I_{d})$ are Gaussian distributed for every $i$.
```

> [!notation]
> - $\tau$ — the standard deviation of one coordinate of the input, with $\tau^2$ its variance. The source writes `σ` for it.

## Remarks

- The condition is weaker than [[Isotropic Gaussian covariates]], which fixes the variance at one: here the variance is free, and a result may state how it depends on it.
- The source states the assumption with the variance general and keeps it in its formulas: Lemma 19 writes the growth function in terms of `σ²`, and the tail exponent is the root of that function. The paper does not single out the unit-variance case.
