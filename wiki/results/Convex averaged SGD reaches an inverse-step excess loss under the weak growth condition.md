---
type: result
summary: On a convex smooth objective satisfying the weak growth condition, constant-step-size SGD with averaged iterates reaches expected excess objective of order one over the step count.
rigor: proved
kind: theorem
provenance: published
source: "[[vaswani2019fast]]"
locator: "Theorem 6"
assumes: ["[[Convex training objective]]", "[[Lipschitz gradient of the training objective]]", "[[Weak growth condition]]", "[[Stochastic gradient descent (definition)]]"]
independent-of: [data, target, architecture, initialization, regime]
shows: []
quantity: ["[[Suboptimality of an iterate]]"]
uses: []
models: []
architectures: []
review: draft
---

Let the training objective $\mathcal{L}$ be convex ([[Convex training objective]]), have a $U$-Lipschitz gradient ([[Lipschitz gradient of the training objective]]), and satisfy the [[Weak growth condition]] with constant $\rho$ at a minimizer $\theta^\star$. Run [[Stochastic gradient descent (definition)|stochastic gradient descent]] with the constant step size $\eta = 1/(4\rho U)$ from any $\theta_0$, and let

$$\bar\theta_k = \frac{1}{k}\sum_{i=1}^{k} \theta_i$$

be the averaged iterate after $k$ steps. Then for every $k \ge 1$,

$$\mathbb{E}\bigl[\mathcal{L}(\bar\theta_k)\bigr] - \mathcal{L}(\theta^\star) \le \frac{4U(1 + \rho)\lVert \theta_0 - \theta^\star \rVert^2}{k},$$

where the expectation is over the random gradients. The averaged iterate therefore reaches excess objective $O(1/k)$.

```quote
#### Theorem 6 (Convex) .

Under $L$-smoothness and convexity, if $f$ satisfies the WGC with constant $\rho$, then SGD with a constant step-size $\eta=\frac{1}{4\rho L}$ and iterate averaging achieves the following rate:

$\displaystyle\mathbb{E}[f(\bar{w}_{k})]-f(w^{*})$
$\displaystyle\leq\frac{4L\left(1+\rho\right)\left\|w_{0}-w^{*}\right\|^{2}}{k}.$

Here, $\bar{w}_{k}=\frac{\left[\sum_{i=1}^{k}w_{i}\right]}{k}$ is the averaged iterate after $k$ iterations.
```

## Proof

The source proves this in Appendix B.5. It combines the smoothness descent inequality with the weak growth condition and convexity, sums the resulting one-step inequality over the first $k$ steps, and uses convexity to move from the average of the iterates to the objective at the averaged iterate.

## Remarks

- The source writes the objective as `f`, the iterates as `w_k`, the minimizer as `w^*`, the smoothness constant as `L`, the growth constant as `\rho` and the averaged iterate as `\bar w_k`; the wiki writes $\mathcal{L}$, $\theta_k$, $\theta^\star$, $U$, $\rho$ and $\bar\theta_k$.
- The guarantee is for the averaged iterate and requires convexity but not strong convexity. The step size is $1/(4\rho U)$, smaller than the $1/(\rho U)$ used in the strongly convex rate.
