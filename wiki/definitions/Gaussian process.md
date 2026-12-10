---
type: definition
kind: object
aliases: [GP]
summary: A random function whose every finite collection of values is jointly normal, fixed by a mean function and a covariance kernel.
source: "[[lee2018deep]]"
locator: "Section 2.2"
review: draft
---

A **Gaussian process** on an input space $\mathcal{X}$ is a collection of random variables $f(x)$, one for every input $x \in \mathcal{X}$, such that every finite collection $f(x_1), \dots, f(x_k)$ is jointly normal. It is fixed by its **mean function** $\mu(x) = \mathbb{E}\left[ f(x) \right]$ and its **covariance kernel** $K(x, x') = \operatorname{Cov}\left( f(x), f(x') \right)$, and is written $f \sim \operatorname{GP}(\mu, K)$.

```quote
Likewise, from the multidimensional Central Limit Theorem, any finite collection of $\{z^{1}_{i}(x^{\alpha=1}),...,z^{1}_{i}(x^{\alpha=k})\}$ will have a joint multivariate Gaussian distribution, which is exactly the definition of a Gaussian process. Therefore we conclude that $z^{1}_{i}\sim\mathcal{GP}(\mu^{1},K^{1})$, a GP with mean $\mu^{1}$ and covariance $K^{1}$, which are themselves independent of $i$.
```

> [!notation]
> - $\mu(x)$ — the mean function of a Gaussian process: $\mu(x) = \mathbb{E}\left[ f(x) \right]$.
> - $\operatorname{GP}$ — the law of a Gaussian process: $f \sim \operatorname{GP}(\mu, K)$ says that the function $f$ is a draw from the Gaussian process with mean function $\mu$ and covariance kernel $K$.

## Remarks

- The definition is in terms of finite collections: a Gaussian process is its consistent family of finite-dimensional distributions, as [[matthews2018gaussian]] say in Section 2.2 via the Kolmogorov extension theorem; in [[lee2018deep]] Section 2.2 the outputs of a one-hidden-layer network, as its width grows, are shown to have every finite collection jointly normal. [[matthews2018gaussian]] say in Section 2.2 that many uses of Gaussian processes in machine learning can be expressed in terms of finite-dimensional multivariate normal distributions.
- The covariance kernel $K$ is a kernel in the sense of the wiki's notation: [[Notation for data and models]] defines a kernel to be symmetric and positive semi-definite, and $K(X, X)$ is the $n \times n$ matrix of its values on the training inputs. Neither paper the note cites states this property of the covariance; it is a standard fact of the mathematics the notation registry records.
- A Gaussian process needs no parametrization: the distribution over functions is the object, and the regression formulas of [[Gaussian process regression (definition)]] act on it directly.
- The source states the definition for the outputs of a one-hidden-layer network, where the process arises as a limit of widths; the wiki's statement above is the definition itself, which the source quotes.