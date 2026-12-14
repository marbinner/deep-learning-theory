---
type: assumption
summary: Inputs are independent draws from the uniform distribution on the sphere of radius root d in d dimensions.
axis: data
implies: ["[[Inputs uniform on a compact manifold]]"]
source: "[[mei2022generalization]]"
locator: "Section 1"
review: draft
---

The inputs are independent draws from the uniform distribution on the sphere of radius $\sqrt{d}$ in $\mathbb{R}^d$, $x \sim \operatorname{Unif}\left(\mathbb{S}^{d-1}(\sqrt{d})\right)$.

```quote
More precisely, we consider the problem of learning a function $f_{d}\in L^{2}(\mathbb{S}^{d-1}(\sqrt{d}))$ on the $d$-dimensional sphere. (Here and below $\mathbb{S}^{d-1}(r)$ denotes the sphere of radius $r$ in $d$ dimensions, and we set $r=\sqrt{d}$ without loss of generality.) We are given i.i.d. data $\{({\bm{x}}_{i},y_{i})\}_{i\leq n}\sim_{iid}\mathbb{P}_{{\bm{x}},y}$, where ${\bm{x}}_{i}\sim_{iid}{\rm Unif}(\mathbb{S}^{d-1}(\sqrt{d}))$ and $y_{i}=f_{d}({\bm{x}}_{i})+\varepsilon_{i}$, with $\varepsilon_{i}\sim_{iid}\mathbb{P}_{\varepsilon}$ independent of ${\bm{x}}_{i}$.
```

## Remarks

- The source sets the radius $\sqrt{d}$ without loss of generality, and takes the first-layer weights to have norm $\sqrt{d}$, so that the inner product of a weight with an input, divided by $\sqrt{d}$, is of order one.
- The source of [[baek2023asymptotics]] draws its inputs i.i.d. from the uniform measure on the sphere $\mathbb{S}^{d-1}(\sqrt{d})$, under assumptions identical to those of [[mei2022generalization]], and its main results assume [[proportional asymptotics]]: $m/d$ and $n/d$ converge to finite limits, with $m$ the number of features. Its results on [[number of features much larger than the input dimension]] and on [[number of samples much larger than the input dimension]] are re-statements of the same asymptotics in which $m/d \to \infty$ and $n/d \to \infty$, the limits taken after it, and they simplify the formulae of the finite case.
