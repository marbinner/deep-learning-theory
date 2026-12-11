---
type: result
summary: On the cubic-regularized problem, heavy ball momentum reaches the region where the objective is one-point strongly convex around its unique minimizer in fewer iterations, by a factor that grows with the momentum parameter.
rigor: proved
kind: theorem
provenance: published
source: "[[wang2021quickly]]"
locator: "Theorem 2"
assumes: ["[[Heavy Ball update]]", "[[Small constant learning rate]]", "[[Cubic-regularized objective with a unique minimizer]]", "[[Initial point against the linear term in the cubic-regularized problem]]"]
independent-of: [data, target, regime]
about: ["[[Momentum]]"]
review: draft
---

Let the objective be the cubic-regularized problem

$$\mathcal{L}(\theta) = \tfrac{1}{2} \theta^\top A \theta + v^\top \theta + \tfrac{\mu}{3} \lVert \theta \rVert^3,$$

with $A$ symmetric and possibly indefinite, $\mu > 0$, and a unique minimizer $\theta_\star$ (so $\mu \lVert \theta_\star \rVert > \gamma$, where $\gamma$ is the negative of the smallest eigenvalue of $A$). Run the [[Heavy Ball update|heavy ball update]] with step size $\eta$ and momentum parameter $\beta \in [0, 1]$ from an initial point with $\theta_0^{(1)} v^{(1)} \le 0$, where $\theta_0^{(1)}$ and $v^{(1)}$ are the coordinates of $\theta_0$ and $v$ on the eigenvector of the smallest eigenvalue of $A$. If

$$\eta \le \frac{1}{\lVert A \rVert_2 + \mu \lVert \theta_\star \rVert},$$

then heavy ball enters the benign region in at most

$$T_\delta \le \frac{2}{\eta \delta \bigl(1 + \beta/(1+\eta\delta)\bigr)} \log\Bigl(1 + \frac{\gamma_+^2 (1+\beta/(1+\eta\delta))}{4\mu |v^{(1)}|}\Bigr)$$

iterations, where $T_\delta$ is the first step at which $\mu \lVert \theta_{t+1} \rVert \ge \gamma - \delta$. The momentum parameter reduces the number of iterations by the factor $1 + \beta/(1+\eta\delta)$; at $\beta = 0$ the bound reduces to the gradient descent result of Carmon and Duchi.

```quote
Fix any number $\delta$ that satisfies $\delta>0$. [...] Suppose that the initialization satisfies $w_{0}^{(1)}b^{(1)}\leq 0$. [...] If the step size $\eta$ satisfies $\eta\leq\frac{1}{\|A\|_{2}+\rho\|w_{*}\|}$, then Heavy Ball (Algorithm 1 & 2) takes at most [...] number of iterations required to enter the benign region $\mathbbm{B}$.
```

> [!notation]
> - $A$ — the symmetric, possibly indefinite matrix of the quadratic term of the objective.
> - $v$ — the vector of the linear term of the objective. The source writes `b`; the wiki reserves `b` for a bias, so this note writes `v`.
> - $\mu$ — the coefficient of the cubic regularizer. The source writes `\rho`; the wiki writes $\rho$ for the momentum parameter of [[Stochastic gradient descent with momentum]], so this note writes $\mu$.
> - $\theta_\star$ — the unique minimizer of the objective. The source writes `w_\star`.
> - $\gamma$ — the negative of the smallest eigenvalue of $A$, written `-lambda^(1)(A)` in the source; $\gamma_+$ is its positive part. The smallest eigenvalue may be negative.
> - $\delta$ — any positive number; $T_\delta$ is the first step at which $\mu \lVert \theta_{t+1} \rVert \ge \gamma - \delta$.
> - $T_\delta$ — the first step at which the iterate is in the benign region.

## Proof

The source proves it in Section 4 and Appendix E, by bounding the growth of the coordinate of the iterate on the direction of the smallest eigenvector with the same scalar recursion as in the phase retrieval case, and by showing that once $\mu \lVert \theta_t \rVert$ exceeds $\gamma$ the objective is one-point strongly convex around $\theta_\star$.

## Remarks

- The cubic-regularized problem is a sub-routine of the Nesterov–Polyak cubic-regularized method for finding second-order stationary points of a general smooth non-convex objective; this result is about that sub-routine, not about the full method.
- The result is for the deterministic heavy ball update. The source is not aware of a result that heavy ball stays in the benign region once it enters; it observes this empirically, so the theorem bounds the time to enter, not the convergence after.
- The condition $\theta_0^{(1)} v^{(1)} \le 0$ can be met by taking the initial point $\theta_0 = \theta_{-1}$ to be a negative multiple of $v/\lVert v \rVert$, as the source notes.
- Unlike [[Heavy ball momentum enters the benign region of phase retrieval faster than gradient descent]], this result has no erratum attached to it in the source.