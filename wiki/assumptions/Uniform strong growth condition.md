---
type: assumption
summary: The norm of every per-example gradient is at most a constant times the norm of the full gradient, at every parameter value.
axis: objective
source: "[[schmidt2013fast]]"
locator: "Section 2, Eq. (5)"
implies: ["[[Strong growth condition]]"]
review: draft
---

Let the training objective be the finite average $\mathcal{L}(\theta) = \frac{1}{n}\sum_{i=1}^{n} \ell_i(\theta)$. The **uniform strong growth condition** holds with constant $\kappa$ if, for all $\theta$,

$$\max_{1 \le i \le n} \lVert \nabla_\theta \ell_i(\theta) \rVert \le \kappa \, \lVert \nabla_\theta \mathcal{L}(\theta) \rVert.$$

```quote
The particular condition we consider in this work is that for all $x$ we have

$$\max_{i}\{||f_{i}^{\prime}(x)||\}\leq B||f^{\prime}(x)||,$$

(5)

for some constant $B$. This condition states that the norms of the gradients of the individual functions are bounded by a linear function of the norm of the average gradient. Note that this condition is very strong and is not satisfied in most applications. In particular, this condition requires that any optimal solution for problem (1) must also be a stationary point for each $f_{i}(x)$, so that

$$(f^{\prime}(x)=0)\Rightarrow(f_{i}^{\prime}(x)=0),\forall_{i}.$$

In the context of non-linear least squares problems this condition requires that all residuals be zero at the solution,
a property that can be used to show local superlinear convergence of Gauss-Newton algorithms (Bertsekas, 1999, §1.5.1).
```

> [!notation]
> - $\kappa$ — the constant of the uniform strong growth condition: the largest ratio of a per-example gradient norm to the full gradient norm. The source writes it `B`, which is the batch size in the wiki.

## Remarks

- The source writes the parameter vector `x`, the per-example functions `f_i`, the average `f`, the gradients `f_i'` and `f'`, and the constant `B`; the wiki writes $\theta$, $\ell_i$, $\mathcal{L}$, $\nabla_\theta \ell_i$, $\nabla_\theta \mathcal{L}$ and $\kappa$.
- Since the square of the maximum bounds the mean of the squares, this condition implies the [[Strong growth condition]] with constant $\kappa^2$.
- The condition forces every per-example gradient to vanish at every stationary point of the average, and vanishes at a minimizer only when each term is stationary there. The source notes that it is not satisfied in most applications.
