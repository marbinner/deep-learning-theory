---
type: definition
kind: property
summary: A distribution whose right or left tail decays more slowly than any exponential, so that its extreme values are far larger than a Gaussian's.
source: "[[gurbuzbalaban2021heavy]]"
locator: "Section 2"
review: draft
---

A real-valued random variable is **heavy-tailed** if its right tail or its left tail decays more slowly than that of any exponential distribution: no rate makes the probability of a value beyond a threshold vanish exponentially fast in that threshold. A random vector is heavy-tailed if its projection onto some unit direction is.

```quote
A real-valued random variable $X$ is said to be heavy-tailed if the right tail or the left tail of the distribution decays slower than any exponential distribution. We say $X$ has heavy (right) tail if $\lim_{x\rightarrow\infty}\mathbb{P}(X\geq x)e^{cx}=\infty$ for any $c>0$.
```

## Remarks

- The property is the one of [[gurbuzbalaban2021heavy]], Section 2, where the definition is written for a real-valued variable and extended to a vector through its projections. Its examples there are stable distributions, the Pareto distribution, the log-normal distribution and the Weibull distribution.
- The property says nothing about the rate: a heavy tail may follow a power law, as in the [[Tail index|definition of the tail index]], or decay faster than any power law and still more slowly than any exponential, as a log-normal tail does.
- The name is used for the distribution of a random variable and, in this wiki, for the distribution of a vector of parameters or of gradient noise; in each case it is the projection that the definition tests.
