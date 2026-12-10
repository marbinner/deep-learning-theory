---
type: assumption
summary: The model is a regular k-dimensional parametric family, an exponential family or a curved exponential family, so that the MDL expansion of its code length holds.
axis: data
source: "[[grunwald2019minimum]]"
locator: "Section 2.2"
review: draft
---

The model is a **regular parametric model**: a $k$-dimensional exponential family or curved exponential family, such as the Bernoulli, multinomial, normal, gamma, beta or Poisson family, or a generalized linear model. The data sequence is also required to be regular, in the sense that its maximum likelihood estimate stays for all large $n$ in a bounded subset of the parameter space that does not touch its boundary.

```quote
Essentially, ‘sufficiently regular’ parametric models are all exponential families (such as Bernoulli, multinomial, normal, gamma, beta, Poisson,…) and curved exponential families; corresponding results also hold for regression with (generalized) linear models. ‘Sufficiently regular data’ are all sequences for which there is an INECCSI subset $\Theta_{0}$ of the parameter space $\Theta$ such that, for all large $n$, the ML estimator of the sequence lies within $\Theta_{0}$.
```

## Remarks

- The source's condition on the data sequence is a condition on the sequence, not on a distribution, which is why it is stated here as part of the regularity rather than as a separate condition on the data.
- The condition fails for singular models, such as mixture models and networks, where the number of effective parameters is not the dimension of the parameter space; the source reports that the widely applicable Bayesian information criterion is an expansion that covers those, with a real log canonical threshold in place of half the dimension.
