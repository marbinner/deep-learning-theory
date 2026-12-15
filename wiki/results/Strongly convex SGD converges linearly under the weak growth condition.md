---
type: result
summary: On a strongly convex smooth objective satisfying the weak growth condition, constant-step-size SGD contracts the expected squared distance to the minimizer geometrically.
rigor: proved
kind: theorem
provenance: published
source: "[[vaswani2019fast]]"
locator: "Theorem 5"
assumes: ["[[Lipschitz gradient of the training objective]]", "[[Strong convexity of the training objective]]", "[[Weak growth condition]]", "[[Stochastic gradient descent (definition)]]"]
independent-of: [data, target, architecture, initialization, regime]
shows: []
quantity: []
uses: []
models: []
architectures: []
review: draft
---

Let the training objective $\mathcal{L}$ have a $U$-Lipschitz gradient ([[Lipschitz gradient of the training objective]]), be $\mu$-strongly convex ([[Strong convexity of the training objective]]), and satisfy the [[Weak growth condition]] with constant $\rho$ at its minimizer $\theta^\star$. Run [[Stochastic gradient descent (definition)|stochastic gradient descent]] with the constant step size $\eta = 1/(\rho U)$ from any $\theta_0$. Then for every $k \ge 0$,

$$\mathbb{E}\bigl[\lVert \theta_{k+1} - \theta^\star \rVert^2\bigr] \le \left(1 - \frac{\mu}{\rho U}\right)^{k} \lVert \theta_0 - \theta^\star \rVert^2,$$

where the expectation is over the random gradients. The expected squared distance to the minimizer therefore contracts geometrically.

```quote
#### Theorem 5 (Strongly-convex) .

Under $L$-smoothness and $\mu$ strong-convexity, if $f$ satisfies the WGC with constant $\rho$, then SGD with a constant step-size $\eta=\frac{1}{\rho L}$ achieves the following rate:

$\displaystyle\mathbb{E}\left\|w_{k+1}-w^{*}\right\|^{2}$
$\displaystyle\leq\left(1-\frac{\mu}{\rho L}\right)^{k}\left\|w_{0}-w^{*}\right\|^{2}.$
```

## Proof

The source proves this in Appendix B.4. It uses the weak growth condition to bound the conditional second moment of the stochastic gradient by a multiple of the excess objective, combines this with the smoothness descent inequality and strong convexity, and obtains a contraction of the expected squared distance at step size $1/(\rho U)$.

## Remarks

- The source writes the objective as `f`, the parameters as `w_k`, the minimizer as `w^*`, the smoothness and strong-convexity constants as `L` and `\mu`, and the growth constant as `\rho`; the wiki writes $\mathcal{L}$, $\theta_k$, $\theta^\star$, $U$, $\mu$ and $\rho$.
- The conclusion bounds the expected squared distance to the minimizer, not the excess objective. Strong convexity supplies the unique minimizer $\theta^\star$ that the weak growth condition refers to.
