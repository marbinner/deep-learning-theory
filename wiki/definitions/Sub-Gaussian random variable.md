---
type: definition
kind: property
summary: A mean-zero real-valued random variable whose moment generating function is bounded by that of a Gaussian, so that its tail falls off at least as fast as a Gaussian's.
source: "[[zhang2021concentration]]"
locator: "Definition 3.2"
review: draft
---

A real-valued random variable $Z$ with mean zero is **sub-Gaussian** with parameter $\kappa \ge 0$ if its moment generating function satisfies

$$\mathbb{E}\left[ \exp(s Z) \right] \le \exp\left( \frac{\kappa^2 s^2}{2} \right), \qquad \text{for every } s \in \mathbb{R}.$$

The smallest $\kappa^2$ for which this holds is the optimal variance proxy of $Z$. A mean-zero Gaussian variable with variance $\sigma^2$ is sub-Gaussian with $\kappa = \sigma$, and a mean-zero random variable whose values lie in an interval is sub-Gaussian with parameter half the length of that interval.

```quote
A r.v. $X\in\mathbb{R}$ with mean zero is sub-Gaussian with a
variance proxy $\sigma^{2}$ (denoted $X\sim\operatorname{subG}\left(\sigma^{2}\right)$) if its MGF satisfies
$\mathrm{E}e^{sX}\leq e^{\frac{\sigma^{2}s^{2}}{2}},~\forall s\in\mathbb{R}.$

The minimal $\sigma^{2}$ is called the optimal variance proxy (Chow, 1966)
```

> [!notation]
> - $Z$ — a real-valued random variable.
> - $\kappa$ — the sub-Gaussian parameter of $Z$: the square root of its variance proxy.
> - $s$ — the argument of the moment generating function.

## Remarks

- The source writes the random variable `X` and the variance proxy `\sigma^{2}`; here the variable is $Z$, because $X$ is the matrix of training inputs throughout the wiki, and the parameter is $\kappa$, because $\sigma$ is the standard deviation of the label noise. The variance proxy is then $\kappa^2$.
- The definition asks for a bound on the moment generating function for positive and negative $s$ alike. A bound for $s > 0$ alone controls the right tail, and one for $s < 0$ controls the left; a variable with a bound on one side only is sub-Gaussian on that side.
- Sub-Gaussianity is a property of the distribution and not of a model or a dataset: it is what a result about a random quantity needs when its proof goes through the moment generating function. The wiki states it as the condition on the inputs in its linear-regression results, and as the condition on the loss in its mutual-information bounds.
- The definition is that of [[zhang2021concentration]], Definition 3.2, which attributes it to Kahane (1960) and the optimal variance proxy to Chow (1966). Section 3.1 of the source gives at least seven equivalent characterisations, among them the Gaussian tail bound that the article on concentration inequalities derives from it.
