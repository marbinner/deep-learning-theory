---
type: result
summary: On a smooth objective bounded below and satisfying the strong growth condition, constant-step-size SGD makes the smallest expected squared gradient norm over the iterates at most of order one over the step count.
rigor: proved
kind: theorem
provenance: published
source: "[[vaswani2019fast]]"
locator: "Theorem 3"
assumes: ["[[Lipschitz gradient of the training objective]]", "[[Objective bounded below by its smallest value]]", "[[Strong growth condition]]", "[[Stochastic gradient descent (definition)]]"]
independent-of: [data, target, architecture, initialization, regime]
shows: []
quantity: ["[[Gradient norm of the iterates]]"]
uses: []
models: []
architectures: []
review: draft
---

Let the training objective $\mathcal{L}$ have a $U$-Lipschitz gradient ([[Lipschitz gradient of the training objective]]), be bounded below by $L_\star$ ([[Objective bounded below by its smallest value]]), and satisfy the [[Strong growth condition]] with constant $\rho$. Run [[Stochastic gradient descent (definition)|stochastic gradient descent]] with the constant step size $\eta = 1/(\rho U)$ from any $\theta_0$. Then for every $k \ge 1$,

$$\min_{0 \le i \le k-1} \mathbb{E}\bigl[\lVert \nabla_\theta \mathcal{L}(\theta_i) \rVert^2\bigr] \le \frac{2\rho U}{k}\bigl(\mathcal{L}(\theta_0) - L_\star\bigr),$$

where the expectation is over the random gradients. Thus the run reaches a first-order stationary point on average at rate $O(1/k)$.

```quote
For all points $w$, $v$ and for constants $f^{*}$, $\mu$, and $L$;

$\displaystyle f(w)$
$\displaystyle\geq f^{*}$

(Bounded below)

[...]

#### Theorem 3 (Non-Convex) .

Under $L$-smoothness, if $f$ satisfies SGC with constant $\rho$, then SGD with a constant step-size $\eta=\frac{1}{\rho L}$ attains the following convergence rate:

$\displaystyle\min_{i=0,1,\ldots k-1}\mathbb{E}\left[\left\|\nabla f(w_{i})\right\|^{2}\right]\leq\left(\frac{2\rho L}{k}\right)\left[f(w_{0})-f^{*}\right].$
```

> [!notation]
> - $L_\star$ — the smallest value of the objective, the gap being measured against it.

## Proof

The source proves this in Appendix B.2. Smoothness gives the expected descent inequality with step size at most $1/(\rho U)$, the strong growth condition bounds the expected squared gradient of the stochastic step by $\rho$ times the squared full gradient, and summing the resulting inequality over the first $k$ steps leaves the initial objective gap divided by $k$.

## Remarks

- The source writes the objective as `f`, the parameters as `w_i`, its smallest value as `f^*`, the smoothness constant as `L` and the number of steps as `k`; the wiki writes $\mathcal{L}$, $\theta_i$, $L_\star$, $U$ and $k$.
- The bound is on the smallest expected squared gradient norm among the iterates, not on the objective value or on the last iterate: it says the run visits a first-order stationary point on average but not which point it approaches.
- No convexity is assumed; the source proves the rate under smoothness, the strong growth condition and boundedness below alone.
