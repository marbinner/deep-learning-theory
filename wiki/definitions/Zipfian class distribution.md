---
type: definition
kind: object
summary: A marginal distribution over classes in which the class of rank r occurs with probability proportional to one over r to the power alpha.
axis: data
source: "[[chan2022data]]"
locator: "Section 3.2, Eq. (1)"
review: draft
---

A **Zipfian class distribution** is the marginal distribution over classes in which the class of rank $r$ — the $r$-th most common class — occurs with probability proportional to $r^{-\alpha}$, as in Eq. (1) of [[chan2022data]]:

$$\mathbb{P}(\text{rank} = r) \propto \frac{1}{r^{\alpha}}, \qquad \alpha \in [0, \infty).$$

The exponent $\alpha$ determines the degree of skew: $\alpha = 0$ is uniform over the classes, and larger $\alpha$ concentrates the data on fewer common classes, with a long tail of rare ones. Many natural phenomena, including word distributions, take this form, and natural languages are best described by an exponent of approximately $1$.

> [!notation]
> - $r$ — the rank of a class: $1$ for the most common class, $2$ for the second, and so on.
> - $\alpha$ — the Zipf exponent: the degree of skew of the class distribution.

```quote
Many natural phenomena such as word distributions take this form, and are classically described as a Zipfian (power law) distribution (Zipf, 1949): [...] Here, $X$ is the rank of the class (e.g. 1 for the most common class), and the exponent $\alpha\in[0,\infty)$ determines the degree of skew.
```

## Remarks

- The source writes the rank as `X` and the distribution as `p(X=x)`; this wiki writes the rank as $r$ and the probability as $\mathbb{P}$, and the source's formula is copied above as it states it.
- The distribution is over classes, not over examples within a class: it is the marginal of the training data, and the burstiness of the sequences is varied on top of it.
- [[In-context and in-weights learning trade off under uniform training but co-exist under skew]] is the result that uses this distribution: the exponent $\alpha = 1$ is the sweet spot where in-context learning and in-weights learning of common classes co-exist.
