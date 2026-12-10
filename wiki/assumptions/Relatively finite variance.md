---
type: assumption
aliases: [Relatively finite variance of the log density ratio]
summary: The square of the log density ratio is bounded by a constant times its expectation, so that the empirical process that the likelihood defines is well defined where the divergence vanishes.
axis: [data, target]
source: "[[watanabe2022recent]]"
locator: "Section 4.2, Eq. (38)"
review: draft
---

Let $D(\theta)$ be the [[Learning coefficient (definition)|Kullback–Leibler divergence]] from the true distribution of the data to the model's at the parameter $\theta$, and let $\delta(x; \theta)$ be the log density ratio at an example $x$, the logarithm of the true density of the example divided by the model's density at $\theta$. The log density ratio has **relatively finite variance** when there is a constant $c_0 > 0$ such that, for every parameter,

$$\mathbb{E}\bigl[\delta(x; \theta)^2\bigr] \le c_0 \, D(\theta) ,$$

where the expectation is over the true distribution of the data. The ratio of the two sides is then bounded, so the square of the log density ratio vanishes at least as fast as its mean wherever the mean vanishes.

```quote
A function $f(x,\theta)$ is said to have a relatively finite
variance, if there exists a constant $c_{0}>0$ such that,
for an arbitrary $\theta\in\Theta$,

$\displaystyle\int q(x)f(x,\theta)^{2}dx\leq c_{0}K(\theta).$
```

> [!notation]
> - $\delta(x; \theta)$ — the log density ratio at the example $x$ and the parameter $\theta$.
> - $c_0$ — the constant that bounds the ratio of the two sides.

## Remarks

- The source writes the log density ratio as `f(x,\theta)` and its expectation, the divergence, as `K(\theta)`; here they are $\delta(x;\theta)$ and $D(\theta)$, which is the symbol of [[Learning coefficient (definition)]].
- The source reports that the condition holds when the truth is regular for the model and when it is realizable by it, and that it does not hold in general when the truth is neither, so that the free energy then behaves differently ([[watanabe2022recent]], Section 4.2). It is on the data and the target together because the log density ratio is a function of both.
- It is what makes the empirical process of the likelihood well defined where the divergence vanishes: under it the ratio is divisible by the square root of the divergence, so the process has a limit on the resolved space ([[watanabe2022recent]], Section 4.2).
