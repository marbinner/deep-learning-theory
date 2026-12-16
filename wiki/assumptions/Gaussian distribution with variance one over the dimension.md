---
type: assumption
summary: The distribution is the isotropic centred Gaussian whose covariance is the identity divided by the input dimension.
axis: data
source: "[[arora2017generalization]]"
locator: "Lemma 1"
review: draft
---

The distribution $\mu$ on $\mathbb{R}^d$ is the centred Gaussian $\mathcal{N}(0, I_d/d)$, with one dimension-scaled unit of variance in each coordinate.

```quote
Let $\mu$ be uniform Gaussian distributions $\mathcal{N}(0,\frac{1}{d}I)$ and $\hat{\mu}$ be an empirical versions of $\mu$ with $m$ examples.
```

> [!notation]
> - $\mu$ — the isotropic centred Gaussian distribution with covariance $I_d/d$.

## Remarks

- The source writes the covariance as `\frac{1}{d}I` and calls the distribution a uniform Gaussian distribution; this note writes the covariance as $I_d/d$ and calls it isotropic centred Gaussian.
- The source's text has `m` examples in the same lemma; this note uses $n$ for the sample size, as in [[Independent samples from a distribution]].
