---
type: result
summary: The worst-case bound of gradient descent with a constant step size on a smooth strongly convex objective is smallest at a step size that tends to two over the sum of the two curvature bounds, which gives a linear rate.
rigor: proved
kind: proposition
provenance: published
source: "[[rotaru2024exact]]"
locator: "Proposition 2.14"
assumes: ["[[Bounded curvature of the training objective]]", "[[Strong convexity of the training objective]]", "[[Constant step size below the stability threshold]]", "[[Objective bounded below by its smallest value]]"]
independent-of: [data, target, architecture, initialization]
uses: ["[[Gradient descent (definition)]]"]
quantity: ["[[Gradient norm of the iterates]]"]
about: ["[[Gradient descent]]"]
review: draft
---

Let $\mathcal{L}$ be strongly convex with lower curvature bound $C > 0$ and upper curvature bound $U > C$, so $0 < C < U$. Run [[Gradient descent (definition)|gradient descent]] from any $\theta_0$ for $N$ steps with a constant learning rate $\eta$ such that $0 < \eta U < 2$. Then the worst-case bound of [[Gradient descent with a constant step size has an exact worst-case bound on the gradient norm]] is smallest at the step size $\eta = \overline{\eta}_N / U$, the $N$-th threshold of the source, and the bound reads

$$\frac{1}{2U} \left\lVert \nabla_\theta \mathcal{L}(\theta_N) \right\rVert^2 \le \frac{\mathcal{L}(\theta_0) - L_\star}{\left(1 - \overline{\eta}_N C / U\right)^{-2N}} .$$

As $N \to \infty$ the optimal step size tends to

$$\eta = \frac{2}{U + C} ,$$

and the bound then falls like $\left(\frac{U - C}{U + C}\right)^{2N}$: a linear rate whose factor is the square of the complement of the inverse condition number. The same step size minimizes the bound on the more standard criterion, the gap $\mathcal{L}(\theta_N) - L_\star$ over the squared distance $\lVert \theta_0 - \theta_\star \rVert^2$.

```quote
Let $f\in\mathcal{F}_{\mu,L}$, with $\mu\in(0,L)$, and $N$ iterations of (GD) starting from $x_{0}$ with constant stepsizes. The worst-case rates for strongly convex functions (3) is minimized by the choice $\gamma L=\overline{\gamma L}_{N}{(\kappa)}$, implying the best worst-case bound: [...] To the limit $N\rightarrow\infty$, $\overline{\gamma L}_{N}{(\kappa)}$ becomes $\frac{2}{1+\kappa}$, yielding a rate with $(\frac{1-\kappa}{1+\kappa})^{2N}$ behaviour. [...] The same optimal constant stepsize $\overline{\gamma L}_{N}{(\kappa)}$ is minimizing the worst-case rate for the more standard performance criterion $\frac{f(x_{N})-f_{*}}{\|x_{0}-x_{*}\|^{2}}$, since the denominators are the same.
```

> [!notation]
> - $N$ — the number of steps of gradient descent.
> - $L_\star$ — the smallest value the objective takes, the gap being measured against it.
> - $\theta_\star$ — the minimizer of the objective.
> - $\overline{\eta}_N$ — the $N$-th step size threshold of the source, the step size that minimizes the worst-case bound after $N$ steps, written `\overline{\gamma L}_N(\kappa)` there after dividing by $U$.

## Proof

In the source, Section 2.6.1 and its appendix. The step size is the $N$-th root of a polynomial that the step size thresholds of the source are roots of, and its limit as $N$ grows is taken in the same section.

## Remarks

- The source writes `κ` for the ratio `μ`/`L` and `\overline{\gamma L}_N(\kappa)` for the threshold; the wiki writes the ratio $C/U$ and declares $\overline{\eta}_N$ here. The source's `L` is the upper curvature bound $U$ and its `μ` is the lower one $C$.
- For a finite number of steps the optimal step size is below the limit $2 / (U + C)$ and rises to it as $N$ grows, so a step size chosen for a short run is smaller than the asymptotic one.
- The rate is a worst case over every strongly convex objective with the two curvature bounds, and it is not the rate of a particular run. The step size $2 / (U + C)$ is the same one that the tight contraction factor $\max\{\eta U - 1, 1 - \eta C\}$ is optimized by; the source says that this step size is suboptimal for the gradient-norm criterion, whose optimal step size it derives here.
- The condition $0 < \eta U < 2$ is the range in which a step lowers the objective. A learning rate above it is what [[Edge of stability]] is about.