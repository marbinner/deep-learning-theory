---
type: result
summary: For univariate functions, fitting an unbounded-width two-layer ReLU network by a loss plus a penalty on its non-bias weights is equivalent to fitting the function by the same loss plus that penalty on the representation cost.
rigor: proved
kind: corollary
provenance: published
source: "[[savarese2019infinite]]"
locator: "Corollary 3.2"
assumes: ["[[Two-layer ReLU network with a free hidden bias]]", "[[Unbounded width]]", "[[One-dimensional inputs]]", "[[Weight decay on the non-bias weights]]"]
independent-of: [target, initialization, algorithm]
quantity: "[[Representation cost (definition)]]"
models: ["[[Two-layer network]]"]
review: draft
---

Let the architecture be a [[Two-layer ReLU network with a free hidden bias]] with [[Unbounded width]], let the inputs be real numbers ([[One-dimensional inputs]]), and let the training objective be a loss plus a penalty on the non-bias weights ([[Weight decay on the non-bias weights]]), with penalty strength $\lambda>0$. Then minimizing the objective over the parameters,

$$\min_{\theta}\ J(h_\theta)+\lambda\,C(\theta),$$

is equivalent to minimizing over the functions $f:\mathbb{R}\to\mathbb{R}$,

$$\min_{f}\ J(f)+\lambda\,R_{\mathrm{rep}}(f),$$

in the sense in which the source states it: the two argmins coincide, so that the parameter vectors that minimize the first compute exactly the functions that minimize the second. Here $J$ is any loss functional on functions and $C(\theta)$ is the parameter cost of [[Weight decay on the non-bias weights]].

> [!notation]
> - $J$ — the loss functional on functions, which the objective evaluates at the function the network computes.

```quote
For any loss function $L(f)$ over $f:\mathbb{R}\to\mathbb{R}$,
fitting a regularized infinite width ReLU network by minimizing $\argmin_{\theta\in\Theta_{2}}L(h_{\theta})+\lambda\cdot C(\theta)$ is equivalent to :

$$\argmin_{f:\mathbb{R}\rightarrow\mathbb{R}}L(f)+\lambda\cdot\max\left(\,\int_{-\infty}^{\infty}\!\!\!\!\!\left\lvert{f^{\prime\prime}(x)}\right\rvert\mathop{}\!\mathrm{d}x\,,\,\left\lvert{f^{\prime}(-\infty)+f^{\prime}(\infty)}\right\rvert\,\right)$$
```

## Proof

In the source, Corollary 3.2 follows from Theorem 3.1: the penalty on the representation cost in the second problem is exactly the maximum that the theorem evaluates, so the objective over functions is the objective over parameters with the parameter norm replaced by its smallest value for the function ([[The representation cost of a univariate two-layer ReLU network is the maximum of the variation and the end-slope sum]]).

## Remarks

- The source writes the loss functional as `L(f)`; this note writes it $J$, because $L$ is the depth of a network throughout this wiki. It writes the cost as `C(\theta)`, as this note does.
- The source states the equivalence as an equality of the two argmins, which compares a set of parameters with a set of functions; the note states it as the correspondence of minimizers, which is what the proof gives: a parameter vector minimizes the first problem exactly when the function it computes minimizes the second.
- This is the general statement that weight decay is a penalty in function space: the parameter cost has been replaced by the representation cost, which is a seminorm on functions, not a norm, because it vanishes on every constant function ([[savarese2019infinite]], Theorem 3.1 and Eq. (7)). For the one-dimensional two-layer case the function-space penalty is the closed form of the theorem above.
- The statement does not name the algorithm that finds a minimizer: it is about the minimizers of the objective, and which minimizer an optimizer reaches is a separate question. The paper's Figure 1 shows two trained networks that reach different minimizers of the same value.