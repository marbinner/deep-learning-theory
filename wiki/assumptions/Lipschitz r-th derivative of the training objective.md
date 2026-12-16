---
type: assumption
summary: The training objective is infinitely differentiable and its r-th derivative is Lipschitz continuous.
axis: objective
source: "[[carmon2020lower]]"
locator: "Section 2.1 and Definition 1"
review: draft
---

For an integer $r \ge 1$ and a constant $V_r > 0$, the training objective $\mathcal{L}: \mathbb{R}^p \to \mathbb{R}$ is infinitely differentiable and its $r$-th derivative is $V_r$-Lipschitz: along every line $t \mapsto \mathcal{L}(\theta + t v)$ with unit direction $v$,

$$\bigl| \mathcal{L}^{(r)}_{\theta, v}(t) - \mathcal{L}^{(r)}_{\theta, v}(t') \bigr| \le V_r \, \lvert t - t' \rvert \qquad \text{for all } t, t',$$

where $\mathcal{L}^{(r)}_{\theta, v}$ is the $r$-th derivative of that one-dimensional function. No Lipschitz bound is required on derivatives of order below $r$.

```quote
A function $f:\mathbb{R}^{d}\to\mathbb{R}$ has $L_{p}$-Lipschitz $p$th order
derivatives if it is $p$ times continuously differentiable, and for every $x\in\mathbb{R}^{d}$ and direction $v\in\mathbb{R}^{d},\left\|{v}\right\|\leq 1$, the directional
projection $f_{x,v}(t):=f(x+t\cdot v)$ of $f$, defined for
$t\in\mathbb{R}$, satisfies

$$\left|f_{x,v}^{(p)}(t)-f_{x,v}^{(p)}(t^{\prime})\right|\leq L_{p}\left|t-t^{\prime}\right|$$

for all $t,t^{\prime}\in\mathbb{R}$, where $f_{x,v}^{(p)}(\cdot)$ is the $p$th
derivative of $t\mapsto f_{x,v}(t)$.
```

> [!notation]
> - $r$ — the order of smoothness: the largest derivative assumed Lipschitz continuous. (The sources write `p`; the wiki reserves $p$ for the number of parameters.)
> - $V_r$ — the Lipschitz constant of the $r$-th derivative of the training objective. The source writes `L_p`.
> - $v$ — a unit direction vector along which the one-dimensional projection is taken.

## Remarks

- The source's function class consists of infinitely differentiable functions on $\mathbb{R}^d$, over all $d$, with $V_r$-Lipschitz $r$-th derivative and bounded initial suboptimality (Definition 1 of [[carmon2020lower]]); the initial gap is recorded separately in [[Bounded initial suboptimality of the training objective]].
- This condition bounds only the derivative of order $r$, in contrast with [[Higher-order smoothness of the training objective]], which bounds the derivatives of every order $1, \dots, r$. The hard functions used for the all-derivative lower bound also have Lipschitz derivatives of all orders (Lemma 3 of [[carmon2020lower]]), so they satisfy the stronger condition as well.
