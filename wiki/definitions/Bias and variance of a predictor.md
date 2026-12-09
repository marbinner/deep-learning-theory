---
type: definition
kind: quantity
summary: The squared bias of a learned predictor is the squared gap between its average prediction over training samples and the target; its variance is the spread of its predictions over training samples.
source: "[[adlam2020understanding]]"
locator: "Section 2.1"
review: draft
---

Let the examples $(x, y)$ be drawn from a distribution $\mathcal{D}$, and let $\hat f$ be the predictor that a learning algorithm returns from a training sample $S$ of $n$ examples drawn independently from $\mathcal{D}$. The expectation $\mathbb{E}_S$ below is over the draw of $S$ and over any other randomness of the algorithm, such as its initialization. The **bias** of $\hat f$ at an input $x$ is the difference between its average prediction over training samples and the target,

$$\mathbb{E}_S[\hat f(x)] - f^\star(x),$$

and its **variance** at $x$ is the variance of the prediction over training samples,

$$\operatorname{Var}_S[\hat f(x)] = \mathbb{E}_S\left[ \left( \hat f(x) - \mathbb{E}_S[\hat f(x)] \right)^2 \right].$$

Averaging over the inputs gives the **squared bias** $\mathcal{B}$ and the **variance** $\mathcal{V}$ of the predictor:

$$\mathcal{B} = \mathbb{E}_x\left[ \left( \mathbb{E}_S[\hat f(x)] - f^\star(x) \right)^2 \right], \qquad \mathcal{V} = \mathbb{E}_x\left[ \operatorname{Var}_S[\hat f(x)] \right].$$

## Remarks

- The definitions are properties of the learning algorithm and the data distribution, not of one fitted predictor. A single trained network has one prediction, and neither a bias nor a variance until the training sample is allowed to vary.
- The average over the inputs is taken under the same distribution $\mathcal{D}$ from which the training examples are drawn. If the test distribution differs, the two terms must be averaged under the test distribution, and they no longer describe the training distribution.
- When the expectation over $S$ is replaced by conditioning on the training inputs and averaging only over the label noise, the same two quantities are written $\mathcal{B}_X$ and $\mathcal{V}_X$, as in [[Out-of-sample prediction risk]].
- The choice of which randomness to include in $\mathbb{E}_S$ changes the split. [[adlam2020understanding]] show that including the initialization in the average and then decomposing the variance further gives terms with a clearer interpretation than conditioning on it (Sections 2.2 and 4).
- The source writes the predictor as `\hat y(x)` and the conditional mean as `\mathbb{E} y(x)`; they are $\hat f$ and $f^\star$ here.
