---
type: result
summary: Clipped gradient descent beats gradient descent on a smooth non-convex objective when a small fraction of the coordinates carries the curvature, with a step size above the inverse smoothness constant.
rigor: proved
kind: theorem
provenance: published
source: "[[pan2023toward]]"
locator: "Theorem 1 (informal), with the formal Theorem 2 in Appendix A"
assumes: ["[[Lipschitz gradient of the training objective]]", "[[The Hessian falls to a small norm after removing a small fraction of the coordinates]]", "[[The gradient is spread over a large fraction of the coordinates]]", "[[Gradient clipping (definition)]]", "[[Gradient descent (definition)]]"]
quantity: ["[[Directional sharpness]]"]
independent-of: [data, target, architecture, initialization, regime]
about: ["[[Adam versus SGD on transformers]]"]
review: draft
---

Let the training objective $\mathcal{L}$ be non-convex with a Lipschitz gradient of constant $U$ ([[Lipschitz gradient of the training objective]]), and suppose the curvature falls to a small norm once a small fraction of the coordinates is removed ([[The Hessian falls to a small norm after removing a small fraction of the coordinates]]) and the gradient is not concentrated on a small set of coordinates ([[The gradient is spread over a large fraction of the coordinates]]). Run [[Gradient clipping (definition)|clipped gradient descent]] that clips the largest gradient coordinates of every step, with a step size at least $2/U$. Then one step reduces the loss by at least

$$\mathcal{L}(\theta_{t+1}) \le \mathcal{L}(\theta_t) - \frac{C_1^2}{(4\sqrt{\varepsilon}\,U + 2\kappa)\,C_2} \, \lVert \nabla_\theta \mathcal{L}(\theta_t) \rVert^2 ,$$

where $C_1$ and $C_2$ are the constants of the gradient condition, $\varepsilon$ the fraction of the Hessian's coordinates the condition removes and $\kappa$ the small Hessian norm after they are removed. The source compares the two decrements asymptotically and in the worst case: the decrease of [[Gradient descent (definition)|gradient descent]] with the best step size is $\frac{1}{2U}\lVert \nabla_\theta \mathcal{L}(\theta_t) \rVert^2$, and the clipped decrement is asymptotically the larger one when $\varepsilon$ is small enough and $\kappa \ll U$ and the constants are of order one; equivalently, the [[Directional sharpness]] of the clipped update is bounded by $O(\sqrt{\varepsilon}\,U + \kappa) \ll U$, against $U$ for the gradient step.

```quote
Suppose $f$ is non-convex and $L$-smooth, and there exists $0<\varepsilon<1$ and $\ell\ll L$ such that for every $x$, there is a submatrix of $\nabla^{2}f(x)$ with size $(1-\varepsilon)d\times(1-\varepsilon)d$ that has spectral norm at most $\ell$. [...] Then, in the worst case, if we run SGD that clips the top $\delta$-fraction such that $\delta>\varepsilon$, with step size $\eta\geq\frac{2}{L}$, it achieves loss decrement of [...] which is asymptotically better than SGD with loss decrement $\frac{1}{2L}\|\nabla f(x_{t})\|_{2}^{2}$. In particular, the upper bound on the directional sharpness is at most $O(\sqrt{\varepsilon}L+\ell)\ll L$ compared to $L$ of SGD.
```

> [!notation]
> - $\delta$ — the fraction of the largest gradient coordinates that the algorithm clips; the source requires $\delta > \varepsilon$, the fraction of the coordinates the Hessian condition removes. The source writes it `$\delta$`.
> - $c_t$ — the clipping threshold of step $t$, the largest norm of the clipped gradient; the source writes it `$c_{t}$`.
> - $g_t$ — the gradient of the training objective at the parameters of step $t$, or the stochastic gradient on the batch of step $t$: this note means $g_t$ in that sense, as [[Gradient clipping (definition)]] and [[The gradient is spread over a large fraction of the coordinates]] declare it.

## Proof

In the source, Appendix A, Theorem 2: the Hessian is split into the block on the clipped coordinates and the block on the rest, the directional sharpness of the clipped update is bounded by $2\sqrt{\varepsilon p}\,c_t\,U + \kappa \lVert g_t \rVert^2$, and the descent lemma with the step size $\eta = \bigl(\bigl(2\sqrt{\varepsilon}\,U + \kappa\bigr) C_2\bigr)^{-1}$ gives the display above; the decrease of gradient descent with the step size $1/U$ is the standard descent lemma.

## Remarks

- The source states the result first informally as Theorem 1 (Section 4.2) and proves the formal version, Theorem 2, in Appendix A; the algorithm is "SGD clipping", which clips the largest gradient coordinates at every step.
- The theorem is one step at one point, in the worst case: it compares the loss decrement of the two updates at the same point, and it gives no convergence rate for either method over a run.
- The theorem assumes a step size of at least $2/U$; its proof chooses the step size $\eta = \bigl(\bigl(2\sqrt{\varepsilon}\,U + \kappa\bigr) C_2\bigr)^{-1}$, and the two are not the same step size. The source's own words on why clipping helps are that the gradient could not be too large on the clipped coordinates, so a larger learning rate can be used although the Hessian is unchanged (its Section 4.2); whether $2/U$ is above the stability threshold of gradient descent along the sharpest direction ([[Edge of stability]]) is the wiki's own reading of the two step sizes.
- The conditions are assumed, not derived from the transformer: the source supports the Hessian condition with a Gauss-Newton approximation of the Hessian of a BERT classifier (its Appendix D) and says the properties it assumes are transformer-specific (its Appendix A).
- The theorem compares clipped gradient descent with gradient descent, not with [[Adam]]: the connection to Adam is that adaptive methods enforce a similar constraint on the coordinates (its Section 4.2), which the source argues but does not prove.
- The source writes the objective `f`, the parameters `x`, the smoothness constant `L`, the gradient `g` and the number of parameters `d`; this note writes $\mathcal{L}$, $\theta$, $U$, $g_t$ and $p$, as [[Lipschitz gradient of the training objective]], [[Notation]] and [[The gradient is spread over a large fraction of the coordinates]] do.
