---
type: definition
kind: quantity
summary: "The codimension of the set of solutions in a model's parameter space: the number of degrees of freedom that training in a random subspace has to be given before a solution is found."
source: "[[li2018measuring]]"
locator: "Section 2, Equation (1)"
review: draft
---

A model has $p$ parameters $\theta \in \mathbb{R}^p$, and its training objective has a set of solutions $\mathcal{S} \subset \mathbb{R}^p$: the parameter vectors at which the objective is solved. If that set has dimension $s$, the **intrinsic dimension of the objective landscape** is

$$d_{\mathrm{int}} = p - s,$$

the codimension of the solution set in the parameter space. It is the number of constraints that a solution has to satisfy, and not the number of parameters. When the dimension is measured on a real problem, a threshold relative to a baseline decides which parameter vectors count as solutions (Section 2.2).

```quote
Denoting as $s$ the dimensionality of the solution set, we define the intrinsic dimensionality $d_{\mathrm{int}}$ of a solution as the codimension of the solution set inside of $\mathbb{R}^{D}$: [...] Here the intrinsic dimension $d_{\mathrm{int}}$ is 10 (1000 = 10 + 990), with 10 corresponding intuitively to the number of constraints placed on the parameter vector.
```

> [!notation]
> - $d_{\mathrm{int}}$ — the intrinsic dimension of an objective landscape: the codimension $p - s$ of its solution set.
> - $d_{\mathrm{int90}}$ — the estimate of $d_{\mathrm{int}}$ at a threshold of 90 percent of the performance of the baseline.
> - $\mathcal{S}$ — the set of parameter vectors at which the training objective is solved.
> - $s$ — the dimension of the set $\mathcal{S}$ of solutions, a set of parameter vectors.
> - $P$ — the frozen random matrix whose columns span the subspace in which the parameters are trained.
> - $u$ — the trainable vector of coordinates in that subspace.

## Remarks

- The source writes the number of parameters as `D`; this wiki writes $p$.
- The source measures the estimate at a threshold: $d_{\mathrm{int90}}$ is the smallest subspace dimension at which performance reaches 90 percent of the baseline. The threshold is part of the measurement and not of the definition; another threshold defines another set $\mathcal{S}$ and another dimension.
- The definition is about a solution set inside a fixed parameter space. The same network and data have one landscape, but the solution set depends on the performance threshold and on the baseline it is measured against.
- This is not the [[intrinsic dimension (definition)]] of a set of points. That is the dimension of a manifold on which data or a representation lie, in the space of inputs or of a layer; this is the codimension of a set of parameter vectors in the space in which training moves. The two quantities share a name and are measured by different procedures, and a page that compares them says which one it means.