---
type: result
summary: The expected squared test error of a predictor equals its squared bias, its variance over training samples, and the average over inputs of the conditional variance of the label.
rigor: proved
kind: proposition
provenance: published
source: "[[adlam2020understanding]]"
locator: "Section 2.1, Eq. (1)"
review: draft
---

Assume that the examples $(x, y)$ are drawn from a distribution $\mathcal{D}$, that the conditional mean of the label is $f^\star(x) = \mathbb{E}[y \mid x]$, and that the conditional variance of the label is $\operatorname{Var}[y \mid x]$. Let $\hat f$ be a predictor that a learning algorithm returns from a training sample $S$ of $n$ examples drawn independently from $\mathcal{D}$, and let $\mathcal{B}$ and $\mathcal{V}$ be its [[Bias and variance of a predictor|squared bias and variance]]. Then

$$\mathbb{E}_S \mathbb{E}_{(x,y)}\left[ (y - \hat f(x))^2 \right] = \mathcal{B} + \mathcal{V} + \mathbb{E}_x\left[ \operatorname{Var}[y \mid x] \right],$$

where the test example $(x, y)$ is drawn independently of $S$.

```quote
For a given test point $\mathbf{x}$, it decomposes the expected error as
$$\mathbb{E}\left[{\hat{y}(\mathbf{x})-y(\mathbf{x})}\right]^{2}=\left({\mathbb{E}\hat{y}(\mathbf{x})-\mathbb{E}y(\mathbf{x})}\right)^{2}+\mathbb{V}\left[{\hat{y}(\mathbf{x})}\right]+\mathbb{V}[{y(\mathbf{x})}]\,,$$

(1)

and subsequently averages over the test point to obtain a decomposition of the test error in which the first term is the bias, the second term is the variance, and the third term is the irreducible noise.
```

## Proof

The source states the identity without proof, in Section 2.1; the proof below is this wiki's own.

For a fixed input $x$ and a fixed training sample $S$, write $\bar f(x) = \mathbb{E}_S[\hat f(x)]$ and add and subtract $f^\star(x)$:

$$\mathbb{E}_{y \mid x}\left[ (y - \hat f(x))^2 \right] = \mathbb{E}_{y \mid x}\left[ (y - f^\star(x))^2 \right] + \left( f^\star(x) - \hat f(x) \right)^2,$$

because the cross term is $2 (f^\star(x) - \hat f(x))\, \mathbb{E}_{y \mid x}[y - f^\star(x)]$ and the conditional mean of $y$ is $f^\star(x)$. The first term is $\operatorname{Var}[y \mid x]$. Taking the expectation over $S$,

$$\mathbb{E}_S\left[ \left( f^\star(x) - \hat f(x) \right)^2 \right] = \left( f^\star(x) - \bar f(x) \right)^2 + \operatorname{Var}_S[\hat f(x)],$$

since $\bar f(x)$ does not depend on $S$. Averaging over $x$ gives $\mathcal{B} + \mathcal{V} + \mathbb{E}_x[\operatorname{Var}[y \mid x]]$.

The source states the identity at a test point in Eq. (1), with its expectations left between the two conventions, and then adopts the convention that conditions on the training inputs and averages only over the label noise, which gives Eq. (2).

## Remarks

- The decomposition is an identity for squared loss. For a classification loss such as the zero-one loss there is no decomposition of this form in general; [[neal2019modern]] note this in Section 3.2.
- The source calls the third term the irreducible noise (Section 2.1).
- The identity says nothing about how $\mathcal{B}$ and $\mathcal{V}$ change with model capacity. The classical bias-variance trade-off — that as model capacity grows the bias falls and the variance rises — is a further claim of the classical literature the source surveys ([[adlam2020understanding]], Section 1.1); it is not part of the identity.
- The identity is classical; the source states it in Section 2.1 as the standard decomposition and takes it as the starting point of its own analysis.
- The source writes the predictor as `\hat y(x)` and the conditional mean as `\mathbb{E} y(x)`; they are $\hat f$ and $f^\star$ here.
