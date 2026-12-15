---
type: definition
kind: quantity
summary: The squared bias of a learned predictor is the squared gap between its average prediction over training samples and the target; its variance is the spread of its predictions over training samples.
source: "[[adlam2020understanding]]"
locator: "Section 2.1"
review: draft
---

Let the examples $(x, y)$ be drawn from a distribution $\mathcal{D}$, and let $\hat f$ be the predictor that a learning algorithm returns from a training sample $S$ of $n$ examples drawn independently from $\mathcal{D}$. The expectation $\mathbb{E}_S$ below is over the draw of $S$. The **bias** of $\hat f$ at an input $x$ is the difference between its average prediction over training samples and the target,

$$\mathbb{E}_S[\hat f(x)] - f^\star(x),$$

and its **variance** at $x$ is the variance of the prediction over training samples,

$$\operatorname{Var}_S[\hat f(x)] = \mathbb{E}_S\left[ \left( \hat f(x) - \mathbb{E}_S[\hat f(x)] \right)^2 \right].$$

Averaging over the inputs gives the **squared bias** $\mathcal{B}$ and the **variance** $\mathcal{V}$ of the predictor:

$$\mathcal{B} = \mathbb{E}_x\left[ \left( \mathbb{E}_S[\hat f(x)] - f^\star(x) \right)^2 \right], \qquad \mathcal{V} = \mathbb{E}_x\left[ \operatorname{Var}_S[\hat f(x)] \right].$$

```quote
and subsequently averages over the test point to obtain a decomposition of the test error in which the first term is the bias, the second term is the variance, and the third term is the irreducible noise. [...] Using $\mathbb{E}_{\mathbf{x}}$ to denote expectation over the test point, we have

$$E_{\text{test}}\mathrel{\mathop{:}}=\mathbb{E}_{\mathbf{x}}\mathbb{E}_{\boldsymbol{\varepsilon}}\left[{\hat{y}(\mathbf{x})-y(\mathbf{x})}\right]^{2}=\underbrace{\mathbb{E}_{\mathbf{x}}\left({\mathbb{E}_{\boldsymbol{\varepsilon}}[\hat{y}(\mathbf{x})]-y(\mathbf{x})}\right)^{2}}_{\text{Bias}}+\underbrace{\mathbb{E}_{\mathbf{x}}\mathbb{V}_{\boldsymbol{\varepsilon}}\left[{\hat{y}(\mathbf{x})}\right]}_{\text{Variance}}\,.$$

(2)
```

## Remarks

- The definitions are properties of the learning algorithm and the data distribution, not of one fitted predictor. A single trained network has one prediction, and neither a bias nor a variance until the training sample is allowed to vary.
- In the source, the average over the test point is taken under the same distribution as the training inputs (Sections 2.1 and 3).
- When the expectation over $S$ is replaced by conditioning on the training inputs and averaging only over the label noise, the same two quantities are written $\mathcal{B}_X$ and $\mathcal{V}_X$, as in [[Out-of-sample prediction risk]].
- The choice of which randomness to include in $\mathbb{E}_S$ changes the split. [[adlam2020understanding]] include the initialization in the average and decompose the variance further, because the bias term then interprets as the model's erroneous assumptions and the further decomposition gives each term an unambiguous meaning (Section 2.2); they believe this makes double descent easier to understand, while the total variance then mixes sources until it is decomposed further (Sections 2.2 and 4).
- The source writes the predictor as `\hat y(x)` and the conditional mean as `\mathbb{E} y(x)`; they are $\hat f$ and $f^\star$ here.
