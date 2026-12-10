---
type: assumption
summary: The data come from a mixture of subpopulations whose frequencies follow a long-tailed prior, so that a non-negligible part of the distribution lies in subpopulations observed once.
axis: data
source: "[[feldman2020does]]"
locator: "Sections 1.1, 2.2 and 2.5"
implies: ["[[Mixture of subpopulations with a frequency prior]]"]
review: draft
---

The data are drawn from a mixture of subpopulations, one for each point of a finite domain of size $N$, and the frequency of each subpopulation is drawn independently from a prior $\nu$ over possible frequencies and then normalized to sum to one. The prior is **long-tailed**: the weight it gives to frequencies of order $1/n$ is not negligible, so the expected number of subpopulations that appear exactly once in a sample of $n$ examples is determined by the weight of the tail below $1/n$ and is not negligible.

```quote
In our model, data is sampled from a mixture of subpopulations and our results show that memorization is necessary whenever the distribution of subpopulation frequencies is long-tailed.
```

> [!notation]
> - $\nu$ — the frequency prior: the distribution from which the frequency of each subpopulation is drawn before normalization.
> - $N$ — the number of subpopulations, one for each point of the domain.

## Remarks

- The source writes `\pi` for the frequency prior and `\bar{\pi}^{N}` for the marginal distribution over the frequency of one point that the normalization produces. The wiki writes $\nu$ for the prior, because $\pi$ is the ratio of the circumference of a circle to its diameter on every page.
- In the source's basic model the domain is unstructured and each point is a subpopulation; in its mixture model the subpopulations are continuous and the result needs a coupling condition, which says that a prediction on one example is correlated with predictions on other examples of the same subpopulation.
- The assumption is about the frequencies alone. The labels come from a separate prior over functions, and the source's bounds hold for every such prior.
- The source measures the tail by the quantity it writes `\tau_1`, the expected frequency of a point given that it appears once; it shows that this quantity is of order $1/n$ when the prior has weight at frequencies of order $1/n$, and is negligible when it does not.
