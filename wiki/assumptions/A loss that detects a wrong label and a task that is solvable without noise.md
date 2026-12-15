---
type: assumption
summary: The loss is zero on a correct prediction and bounds it from below by a strictly convex function of the distance, and the task is solvable without noise, so the labels are a function of the inputs.
axis: objective
source: "[[petrache2023approximation]]"
locator: "Section 5, assumptions 1 and 2"
review: draft
---

Two conditions on the loss and on the task, which together make the approximation error of a hypothesis class the same as its bias.

The loss **detects a wrong prediction**: $\ell(\hat y, y) = 0$ if $\hat y = y$, and $\ell(\hat y, y) \ge \mathrm{conv}(\mathsf{d}(\hat y, y))$ for a strictly convex function $\mathrm{conv}$ vanishing at $0$, where $\mathsf{d}$ is a distance on the label space. The source states the first direction only — the loss is zero when the prediction is correct — and the converse, that a zero loss means a correct prediction, follows from the convex bound when $\mathrm{conv}$ is strictly convex and vanishes only at $0$; the source does not state it as a separate condition.

The task is **solvable without noise**: minimizing the expected loss over every measurable predictor reaches zero, which happens exactly when the data distribution is concentrated on the graph of the target $f^\star$, so the labels carry no noise and the problem is to approximate $f^\star$.

```quote
The loss function quantitatively detects whether the label is correct, i.e. we have $\ell(y,y^{\prime})=0$ if $y=y^{\prime}$, and $\ell(y,y^{\prime})\geq\varphi(\mathsf{d}_{\mathcal{Y}}(y,y^{\prime}))$ for a strictly convex $\varphi$ with $\varphi(0)=0$, [...] The minimization across all measurable functions $\widetilde{\mathcal{F}}=\mathcal{M}$ produces a zero-risk solution, i.e. $\min_{F\in\mathcal{M}^{\prime}}\mathbb{E}[F(Z)]=0$ is achieved by a measurable function $y^{*}:\mathcal{X}\to\mathcal{Y}$. [...] Under this assumption, the task becomes to approximate to high accuracy the (unknown) solution $y^{*}$.
```

> [!notation]
> - $\mathrm{conv}$ — the strictly convex function that bounds the loss from below by the distance to the true label; the source writes it with the letter the wiki uses for the activation function.
> - $\mathsf{d}$ — the distance on the label space.

## Remarks

- The source takes the squared loss $\ell(\hat y, y) = \mathsf{d}(\hat y, y)^2$ from the second condition onwards, noting that a strictly convex $\mathrm{conv}$ with $\mathrm{conv}(0) = 0$ is bounded below by a multiple of $t^2$, so the general case reduces to it.
- The first condition is stronger than [[A loss that is non-negative and vanishes only at the true label]], which asks only that the loss be non-negative and zero on the truth; the convex bound is what turns a small expected loss into a small expected distance.
- The second condition is the noiseless case of [[The label is a deterministic function of the input]], read on the true distribution rather than on the training sample, and it is what makes the approximation error of a class equal to its bias: with noise the two differ by the irreducible risk.
- Under these conditions the approximation error of a hypothesis class measures the bias of enforcing it, and the generalization error measures its variance; the trade-off of Theorem 6.1 of the source is the sum of the two.