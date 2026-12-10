---
type: assumption
summary: The labels carry noise, so that the expected conditional variance of the label given the input is positive.
axis: target
source: "[[bubeck2023universal]]"
locator: "Theorem 4, assumption 3"
review: draft
---

The expected conditional variance of the label given the input is positive:

$$\sigma^2 \equiv \mathbb{E}\left[\operatorname{Var}[y \mid x]\right] > 0,$$

where the expectation is over the distribution of the inputs. The quantity $\sigma^2$ is the noise level of the problem.

```quote
The expected conditional variance of the output is strictly positive, denoted $\sigma^{2}\equiv\mathbb{E}^{\mu}[Var[y|x]]>0$.
```

## Remarks

- The condition is not a bound on the noise: any positive variance, however small, is enough for the statements that assume it, which need the noise to be present rather than to be large.
- The source writes that without it a smooth function in the class could fit the data exactly, and then no lower bound on the size of the class would follow; it reads $\sigma^2$ as the error of the difficult part of the learning problem, of the order of a couple of percent on MNIST.
- The source's symbol for the noise level is `\sigma^2`, as in the wiki.
