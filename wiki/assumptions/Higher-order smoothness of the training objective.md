---
type: assumption
aliases: ["Higher-order smooth objective", "Lipschitz derivatives up to order r"]
summary: The training objective is infinitely differentiable and its derivatives up to order r are Lipschitz continuous.
axis: objective
source: "[[carmon2021lower]]"
locator: "Section 2.1 and Definition 1"
implies: ["[[Lipschitz gradient of the training objective]]"]
review: draft
---

For an integer $r \ge 1$ and constants $V_1, \dots, V_r > 0$, the training objective $\mathcal{L}: \mathbb{R}^p \to \mathbb{R}$ is infinitely differentiable, and for each $q \in \{1, \dots, r\}$ its $q$-th derivative is $V_q$-Lipschitz: along every line $t \mapsto \mathcal{L}(\theta + t v)$ with unit direction $v$,

$$\bigl| \mathcal{L}^{(q)}_{\theta, v}(t) - \mathcal{L}^{(q)}_{\theta, v}(t') \bigr| \le V_q \, \lvert t - t' \rvert \qquad \text{for all } t, t',$$

where $\mathcal{L}^{(q)}_{\theta, v}$ is the $q$-th derivative of that one-dimensional function. In particular the case $q=1$ is [[Lipschitz gradient of the training objective]] with $U = V_1$; for $r \ge 2$ the condition adds Lipschitz continuity of the Hessian and, when $r \ge 3$, of its derivatives.

```quote
A
function $f:\mathbb{R}^{d}\to\mathbb{R}$ has $L_{p}$-Lipschitz $p$th order derivatives if it
is $p$ times continuously differentiable, and for every $x\in\mathbb{R}^{d}$ and
$v\in\mathbb{R}^{d}$, $\left\|{v}\right\|=1$, the directional projection
$t\mapsto f_{x,v}(t):=f(x+t\cdot v)$ of $f$
satisfies

$$\left|f_{x,v}^{(p)}(t)-f_{x,v}^{(p)}(t^{\prime})\right|\leq L_{p}\left|t-t^{\prime}\right|~~\mbox{for~}t,t^{\prime}\in\mathbb{R},$$

where $f_{x,v}^{(p)}(\cdot)$ is the $p$th
derivative of $t\mapsto f_{x,v}(t)$. We occasionally refer to a
function with Lipschitz $p$th order derivatives as $p$th-order smooth.
```

> [!notation]
> - $r$ — the order of smoothness: the largest derivative assumed Lipschitz continuous. (The sources write `p`; the wiki reserves $p$ for the number of parameters.)
> - $q$ — an index over the derivative orders from $1$ to $r$.
> - $V_q$ — the Lipschitz constant of the $q$-th derivative of the training objective, for $q \in \{1, \dots, r\}$.
> - $v$ — a unit direction vector along which the one-dimensional projection is taken.

## Remarks

- The source writes $L_p$ for the Lipschitz constant of the $p$-th derivative; the wiki writes $V_q$ because $L$ is the depth of a network, $p$ is the number of parameters and $U$ is reserved for the Lipschitz constant of the gradient.
- The function class used in [[carmon2021lower]] is the intersection of the classes with $q$-Lipschitz $q$-th derivative for $q \le r$; the statement of the first-order lower bounds in that paper additionally assumes the bounded initial suboptimality of [[Bounded initial suboptimality of the training objective]].
- The condition is global over the parameter space in the source's function classes; a network objective has no such global bound in general. Results that assume it are worst-case oracle results for the stated function class.
