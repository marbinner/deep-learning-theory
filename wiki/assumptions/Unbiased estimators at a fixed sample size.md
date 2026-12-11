---
type: assumption
summary: "Each generation of the recursive model is fitted with the unbiased sample mean and the unbiased sample variance of its training sample, and every generation is fitted from a sample of the same fixed size."
axis: algorithm
source: "[[shamailov2023curse]]"
locator: "Section 4.2 of the preprint"
about: "[[Model collapse]]"
review: draft
---

In the recursive setting of [[Recursive training on generated data]], every generation is fitted with the **unbiased** estimators of its training sample: the sample mean, and the sample variance with the $M - 1$ denominator rather than $M$; and every generation is fitted from a sample of the same fixed size. The fitted distribution of a generation is then sampled to produce the next generation's data.

> [!notation]
> - $M$ — the number of samples a generation is fitted from, in the notation of [[shamailov2023curse]].

```quote
We can estimate them using the unbiased sample mean and variance estimators: [...] Note here, that if we were to use maximum likelihood estimation, we would instead arrive at a biased variance estimator.
```

## Remarks

- The condition is on the estimator and on the sample size, both parts of the algorithm of the loop: which estimator a generation uses, and how much data it is fitted from.
- The maximum-likelihood variance estimator, with the $M$ denominator, is biased; [[shamailov2023curse]] note that using it "would instead arrive at a biased variance estimator" (their Equation 1). The unbiasedness is what makes the covariance of the fitted model a supermartingale that converges to zero.
- [[bertrand2024stability]] and [[alemohammad2024self]] analyse the same estimator in their Gaussian models: [[bertrand2024stability]]'s Proposition 1 uses the same unbiased sample mean and covariance, and [[alemohammad2024self]]'s Proposition uses the same estimators with a sampling-bias factor.
- The Nature version states the same condition in the hypothesis of its Theorem 3.1 ("fit recursively using the unbiased sample mean and variance estimators [...] with a fixed sample size"); the quote above is from the preprint, whose text `dlt source` prints.