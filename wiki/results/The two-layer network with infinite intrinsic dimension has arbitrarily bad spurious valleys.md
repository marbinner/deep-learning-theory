---
type: result
summary: A two-layer network with a nonnegative activation whose lower intrinsic dimension is infinite one input dimension below its own, the square loss, and width at most half it has, for some data, spurious valleys of arbitrarily bad risk.
rigor: proved
kind: theorem
provenance: published
source: "[[venturi2019spurious]]"
locator: "Theorem 13"
assumes: ["[[Squared loss]]", "[[An activation of infinite lower intrinsic dimension]]"]
independent-of: [initialization, algorithm, regime]
shows: ["[[Spurious valley]]"]
uses: ["[[Spurious valley]]"]
models: ["[[Two-layer network]]"]
review: draft
---

Let the network be a two-layer network of width $m$ with the [[Squared loss|square loss]] and a nonnegative activation $\varphi \ge 0$ that is square integrable against the Gaussian weight. Suppose the activation has infinite lower intrinsic dimension at the input dimension one less than the network's, $\dim_\ast(\varphi, d-1) = \infty$, and the width satisfies $m \le \tfrac{1}{2}\dim_\ast(\varphi, d-1)$. Then there is a data distribution $(x, y)$ for which the training objective $\mathcal{L}(\theta)$ has [[Spurious valley|spurious valleys]] of arbitrarily bad risk: for every $M > 0$ there is a non-empty open set of parameters $\Omega$ on which the loss is at least $M$ above its global minimum, every path that starts in $\Omega$ climbs at least $M$ above the lowest loss on $\Omega$ along the way, and so — combining the two — every path from $\Omega$ to a global minimum climbs at least $2M$ above the global minimum.

> [!notation]
> - $M$ — the size of the risk gap between the valley and the global minimum; the theorem makes it arbitrarily large.

```quote
Consider the square loss function $L({\boldsymbol{\theta}})=\expval\lVert{\boldsymbol{\Phi}}({\mathbf{X}};{\boldsymbol{\theta}})-{\mathbf{Y}}\rVert^{2}$ for one-hidden-layer NNs ${\boldsymbol{\Phi}}({\mathbf{x}};{\boldsymbol{\theta}})={\mathbf{U}}\sigma({\mathbf{W}}{\mathbf{x}})$ with non-negative activation function $\sigma\geq 0$ such that $\sigma\in L^{2}(\mathbb{R},e^{-x^{2}}\,dx)$. If $p\leq\frac{1}{2}\mathrm{dim}_{*}(\sigma,n-1)$, then there exists a r.v. $({\mathbf{X}},{\mathbf{Y}})$ such that the square loss function $L$ admits spurious valleys.
```

## Proof

In the source, Section 4, Theorem 13 and its proof in Appendix D. The proof builds, for a width below half the lower intrinsic dimension, a data distribution whose labels force the network's first layer into a configuration from which no descent path escapes without climbing.

## Remarks

- The source writes the activation as `σ`, the width as `p` and the lower intrinsic dimension as `dim_*`; this note writes them $\varphi$, $m$ and $\operatorname{dim}_{\ast}$, the wiki's symbols. The source states the square-integrability of the activation against a Gaussian weight of the square of the variable; the wiki writes the exponential $\exp$ and the constant $\mathrm{e}$, and this note leaves the weight to the assumption note.
- The width condition is $m \le \tfrac{1}{2}\dim_\ast(\varphi, d-1)$, the source's half of `dim_*(σ, n-1)`: the lower intrinsic dimension at the input dimension one less than the network's, because the construction in the source's Appendix B splits the input into a part of dimension $n-1$ and a single coordinate. Lemma 7 makes $\dim_\ast(\varphi, n)$ infinite for every non-polynomial continuous activation, so for such an activation the condition is vacuous and the conclusion holds at every width; that is the form [[venturi2019spurious]]'s Corollary 15 states, for input dimension $n \ge 2$, the square loss and a nonnegative activation. The proof of Theorem 13 is written for a one-dimensional output and extends to more (the first line of its Appendix B).
- The result is a worst-case statement: it exhibits a data distribution for which bad valleys exist, for every width, and says nothing about whether the distributions encountered in practice have them. The source notes that the valleys have positive Lebesgue measure, so a random initialization falls in one with positive probability (its discussion after Theorem 13).
- The corollaries the source draws from it (its Corollaries 14 and 15) give the concrete activations: every homogeneous even-degree polynomial of the form the variable raised to an even power has finite lower intrinsic dimension, and every continuous nonnegative activation that is not a polynomial — ReLU, softplus, sigmoid and the error function included — has infinite lower intrinsic dimension, so each of them has arbitrarily bad spurious valleys at every width for some data.
- The theorem takes the square loss and a nonnegative activation; it says nothing about other losses or about activations that take negative values.
- The two displayed inequalities of the theorem share the one constant $M$. Equation (5) bounds the loss on $\Omega$ from below by $M$ above the global minimum and from above by $M/2$ above the lowest loss on $\Omega$; equation (6) bounds the climb of any path out of $\Omega$ from below by $M$ above the lowest loss on $\Omega$. Chaining the lower bound of (5) into (6) gives a climb of at least $2M$ above the global minimum, which the statement records. The source's own sentence after the theorem reads equation (6) as an up-climb of "at least $M/2$"; that is a looser reading of the same inequality, and since $M$ is arbitrary the two readings say the same thing — the valleys are arbitrarily bad — but the statement keeps the constants the theorem displays.