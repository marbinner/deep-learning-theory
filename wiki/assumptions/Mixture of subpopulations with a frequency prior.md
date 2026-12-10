---
type: assumption
summary: The data come from a mixture of subpopulations, one for each point of a finite domain, and the frequency of each point is drawn independently from a prior and normalized.
axis: data
source: "[[feldman2020does]]"
locator: "Section 2.2"
review: draft
---

The data are drawn from a mixture of subpopulations, one for each point of a finite domain of size $N$. The frequency of each point is drawn independently from a prior $\nu$ over possible frequencies and then normalized to sum to one.

```quote
In our model the frequency of each point in $X$ is chosen randomly and independently from the list of possible frequencies $\pi$ and then normalized to sum up to $1$.
```

> [!notation]
> - $\nu$ — the frequency prior: the distribution from which the frequency of each subpopulation is drawn before normalization.
> - $N$ — the number of subpopulations, one for each point of the domain.

## Remarks

- The source writes `\pi` for the frequency prior and `\bar{\pi}^{N}` for the marginal distribution over the frequency of one point that the normalization produces. The wiki writes $\nu$ for the prior, because $\pi$ is the ratio of the circumference of a circle to its diameter on every page.
- The model is the one of Section 2.2: the domain is unstructured, each point is a subpopulation, and the labels come from a prior over functions.
- The long-tail condition [[Long-tailed subpopulation frequencies]] is this condition together with a condition on the tail of $\nu$; it implies this one.
