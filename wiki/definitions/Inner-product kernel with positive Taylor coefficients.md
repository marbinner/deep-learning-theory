---
type: definition
kind: object
axis: architecture
summary: A kernel of the form h(x^T z / d), where h is a smooth function whose Taylor coefficients are all non-negative.
source: "[[liang2020multiple]]"
locator: "Section 2.1, Eqs. (3) and (4)"
review: draft
---

An **inner-product kernel with positive Taylor coefficients** is a kernel $K(x,z) = h(x^\top z/d)$ on $\mathbb{R}^d \times \mathbb{R}^d$, where $h$ is a smooth function whose Taylor expansion $h(t) = \sum_{i \ge 0} a_i t^i$ converges for every real $t$ and has $a_i \ge 0$ for every $i$. The kernel depends on the two inputs only through their inner product divided by the dimension.

```quote
Consider a function $h\in\mathcal{C}^{\infty}(\mathbb{R})$ whose Taylor expansion converges for all $t\in\mathbb{R}$

$$h(t)=\sum_{i=0}^{\infty}\alpha_{i}t^{i}$$

(3)

with all coefficients $\alpha_{i}\geq 0$. We define a kernel function $k(\cdot,\cdot):\mathcal{X}\times\mathcal{X}\rightarrow\mathbb{R}$ induced by $h$

$\displaystyle k(x,z):=h\left(\frac{x^{\top}z}{d}\right).$
```

> [!notation]
> - $h$ — the smooth function whose Taylor series defines the kernel.
> - $a$ — a Taylor coefficient of $h$; $a_i$ is the $i$-th, and every one is non-negative.
> - $z$ — the second input of the kernel, a vector in $\mathbb{R}^d$.

## Remarks

- The source writes the kernel as `k` and the Taylor coefficients as `\alpha_i`; this note writes $K$ and $a_i$, because k is an index in the wiki and the letter alpha is the sample complexity in [[Proportional asymptotics]].
- The neural tangent kernel of an infinitely wide network is of the related form (10) of the source, $\lVert x\rVert \lVert x'\rVert \sum_i a_i (\cos\angle(x,x'))^i$, which reduces to the inner-product kernel only when the inputs lie on a sphere of fixed radius; the source proves a separate corollary for it (Section 4).
- The condition is on the function class of the model, which is the architecture part of the setup; the number of features is not fixed by it.
