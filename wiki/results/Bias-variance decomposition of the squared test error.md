---
type: result
summary: The expected squared test error of a predictor equals its squared bias, its variance over training samples, and the variance of the label noise.
rigor: proved
kind: proposition
provenance: published
source: "[[adlam2020understanding]]"
locator: "Section 2.1, Eq. (1)"
review: draft
---

Assume that the examples $(x, y)$ are drawn from a distribution $\mathcal{D}$, that the conditional mean of the label is $f^\star(x) = \mathbb{E}[y \mid x]$, and that the conditional variance of the label is $\sigma^2$ for every $x$. Let $\hat f$ be a predictor that a learning algorithm returns from a training sample $S$ of $n$ examples drawn independently from $\mathcal{D}$, and let $\mathcal{B}$ and $\mathcal{V}$ be its [[Bias and variance of a predictor|squared bias and variance]]. Then

$$\mathbb{E}_S \mathbb{E}_{(x,y)}\left[ (y - \hat f(x))^2 \right] = \mathcal{B} + \mathcal{V} + \sigma^2,$$

where the test example $(x, y)$ is drawn independently of $S$.

## Proof

For a fixed input $x$ and a fixed training sample $S$, write $\bar f(x) = \mathbb{E}_S[\hat f(x)]$ and add and subtract $f^\star(x)$:

$$\mathbb{E}_{y \mid x}\left[ (y - \hat f(x))^2 \right] = \mathbb{E}_{y \mid x}\left[ (y - f^\star(x))^2 \right] + \left( f^\star(x) - \hat f(x) \right)^2,$$

because the cross term is $2 (f^\star(x) - \hat f(x))\, \mathbb{E}_{y \mid x}[y - f^\star(x)]$ and the conditional mean of $y$ is $f^\star(x)$. The first term is $\sigma^2$. Taking the expectation over $S$,

$$\mathbb{E}_S\left[ \left( f^\star(x) - \hat f(x) \right)^2 \right] = \left( f^\star(x) - \bar f(x) \right)^2 + \operatorname{Var}_S[\hat f(x)],$$

since $\bar f(x)$ does not depend on $S$. Averaging over $x$ and using that $\sigma^2$ is constant gives $\mathcal{B} + \mathcal{V} + \sigma^2$.

The source states the identity in Eq. (1) with the expectation over the training sample, and in Eq. (2) in the form that conditions on the training inputs and averages only over the label noise.

## Remarks

- The decomposition is an identity for squared loss. For a classification loss such as the zero-one loss there is no decomposition of this form in general; [[neal2019modern]] note this in Section 3.2.
- The last term is irreducible: no predictor can remove the noise in the label. The first two are properties of the learning algorithm, and only they can be changed by choosing a model or a training procedure.
- The identity says nothing about how $\mathcal{B}$ and $\mathcal{V}$ change with model capacity. The classical bias-variance trade-off is an additional claim, that the first falls and the second rises as capacity grows; it is not part of the identity.
- The identity is classical; the source states it in Section 2.1 as the standard decomposition and takes it as the starting point of its own analysis.
- The source writes the predictor as `\hat y(x)` and the conditional mean as `\mathbb{E} y(x)`; they are $\hat f$ and $f^\star$ here.
