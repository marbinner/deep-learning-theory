---
type: definition
kind: procedure
aliases: [GP regression, Gaussian process posterior]
summary: "Exact Bayesian regression with a Gaussian process prior: the predictive mean and variance at a test input are closed-form functions of the kernel matrix of the training inputs."
source: "[[lee2018deep]]"
locator: "Section 2.4, Equations (7)–(9)"
review: draft
---

Let $f \sim \operatorname{GP}(0, K)$ be a [[Gaussian process]] prior on functions of the input, let the training sample be $n$ pairs $(x_i, y_i)$ whose labels carry the observation noise the source assumes, a Gaussian of variance $\sigma^2$ centred at the training values, and let $x'$ be a test input. Write $K(X, X)$ for the $n \times n$ matrix of the kernel on the training inputs, $K(x', X)$ for the row of the kernel between the test input and the training inputs, and $K(x', x')$ for the kernel at the test input. The **Gaussian process regression** posterior of $f(x')$ is normal, with mean and variance

$$\hat\mu(x') = K(x', X) \bigl( K(X, X) + \sigma^2 I \bigr)^{-1} y,$$

$$\hat v(x') = K(x', x') - K(x', X) \bigl( K(X, X) + \sigma^2 I \bigr)^{-1} K(X, x')^\top .$$

```quote
If the conditions of Section 2.2 or 2.3 apply, our choice of prior over functions implies that $z^{1},...,z^{n},z^{*}$ are $n+1$ draws from a GP and $z^{*},\bm{z}|x^{*},\bm{x}\sim\mathcal{N}(0,\mathbf{K})$ is a multivariate Gaussian whose covariance matrix has the form [...] As is standard in GPs, the integral in Equation 7 can be done exactly, resulting in $z^{*}|\mathcal{D},x^{*}\sim\mathcal{N}(\bar{\mu},\bar{K})$ with [...]
```

> [!notation]
> - $\hat\mu(x')$ — the posterior mean of the Gaussian process regression prediction at the test input $x'$.
> - $\hat v(x')$ — the posterior variance of the prediction at the test input $x'$.

## Remarks

- The formulas are the exact posterior of the prior at the training set: no sampling and no gradient descent are needed, only the inverse of one $n \times n$ matrix. The source gives them as a review of standard Gaussian process regression, and cites Rasmussen and Williams for a comprehensive treatment.
- The variance $\hat v(x')$ does not depend on the labels: it is set by the kernel and the training inputs alone, and it is the quantity that [[Neural network Gaussian process uncertainty tracks prediction error]] correlates with the realized error.
- The source writes `t` for the training labels, `\bm{z}` for the values of the function on the training inputs and `z^*` for the value at the test point; the formulas above translate them into this wiki's $y$, $X$ and $x'$. The source's `\sigma^{2}_{\epsilon}` is this wiki's $\sigma^2$.
- The observation noise is the source's: a Gaussian of variance `\sigma^{2}_{\epsilon}` centred at the training values (line 145 of the source). The source gives the noise no symbol of its own and says nothing about its being independent across examples or of the input; where this note reads the labels as a noiseless value plus an independent noise term, that independence is the [[Gaussian label noise]] condition this page adds and not the source's.