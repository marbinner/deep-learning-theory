---
type: result
summary: Any exponentially bounded method that knows neither the Lipschitz bound nor the distance to the solution has a convex Lipschitz objective on which no iterate beats a matching lower bound.
rigor: proved
kind: theorem
provenance: published
source: "[[mishchenko2023prodigy]]"
locator: "Theorem 4"
assumes: ["[[Exponentially bounded algorithm]]", "[[Convex Lipschitz objective]]", "[[Number of steps at most logarithmic in the distance ratio]]"]
independent-of: [data, target, architecture, initialization]
about: ["[[Learning-rate-free methods]]"]
review: draft
---

Let an optimization method be [[Exponentially bounded algorithm|exponentially bounded]], and suppose it is given neither the Lipschitz bound $G$ of the objective nor the [[Distance to the solution|distance to the solution]] $D$. Then there is a fixed gradient oracle and a convex Lipschitz objective $\mathcal{L}$, with $G = 1$ and with every minimizer $\theta^\star$ at distance at most $D$ from $\theta_0$, such that for every number of steps $T$,

$$\min_{t \le T} \mathcal{L}(\theta_t) - \mathcal{L}(\theta^\star) \ge \frac{D G \sqrt{\log_2\!\left( D / \lVert \theta_1 - \theta_0 \rVert \right)}}{2\sqrt{T+1}} ,$$

where $\theta_1$ is the first iterate of the method.

```quote
Consider any exponentially bounded algorithm for minimizing a convex $G$-Lipschitz function
starting from $x_{0}$, which has no knowledge of problem constants G and D. There exists a fixed gradient oracle such that any sequence
of $x_{1,\dots},x_{n}$, there exists a convex Lipschitz problem
$f$ with $G=1$ and $\left\|x_{0}-x_{*}\right\|\leq D$ for all minimizing points $x_{*}$, consistent with the gradient oracle such that:

$$\min_{k\leq n}f(x_{k})-f_{*}\geq\frac{DG\sqrt{\log_{2}(D/x_{1})}}{2\sqrt{n+1}}.$$
```

> [!notation]
> - $T$ — the number of steps taken so far.


## Proof

In the source, the bound is proved by a one-dimensional resisting oracle that chooses the constant $D$ after seeing the first iterate, and the proof is in Appendix B.

## Remarks

- The lower bound has the same dependence on the number of steps and on the initial step as the Prodigy rate, so among exponentially bounded methods the rate of [[Prodigy attains the coin-betting rate without knowing the distance to the solution]] cannot be improved beyond constants.
- The source states that its construction covers only a number of steps small relative to the ratio of the distance to the scale of the first step, of the order of the logarithm of that ratio, and that a more general lower bound is an open problem (Section 3).
- The theorem is a statement about algorithms, not about a model system or an architecture; it names neither, and its lower bound is over convex Lipschitz objectives of any dimension.
- The source writes the starting point `x_0`, the first iterate `x_1` and the number of steps `n`; the wiki writes $\theta_0$, $\theta_1$ and $T$.
