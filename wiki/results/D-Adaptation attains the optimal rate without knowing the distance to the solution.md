---
type: result
summary: For a convex Lipschitz objective, dual averaging with D-Adaptation converges at the optimal rate of the subgradient method as the number of steps grows, although it starts from a bound below the distance to the solution.
rigor: proved
kind: theorem
provenance: published
source: "[[defazio2023dadaptation]]"
locator: "Theorem 1"
assumes: ["[[Convex Lipschitz objective]]", "[[D-Adaptation]]", "[[Infinite training time]]"]
independent-of: [data, target, architecture, initialization]
about: ["[[Learning-rate-free methods]]"]
review: draft
---

Let the objective $\mathcal{L}$ satisfy [[Convex Lipschitz objective]], so that it is convex and its subgradients are bounded by $G$ in norm, and let $\theta^\star$ be a minimizer. Run [[D-Adaptation]] from $\theta_0$ with an initial bound $\delta_0 \le D$, where $D$ is the [[Distance to the solution|distance to the solution]], and let $\hat\theta$ be the weighted average of its iterates after $T$ steps. Then, as the number of steps tends to infinity,

$$\mathcal{L}(\hat\theta) - \mathcal{L}(\theta^\star) = O\left( \frac{D G}{\sqrt{T}} \right).$$

```quote
For a convex $G$-Lipschitz function $f$, Algorithm 1
returns a point $\hat{x}_{n}$ such that:

$$f(\hat{x}_{n})-f(x_{*})=\mathcal{O}\left(\frac{DG}{\sqrt{n+1}}\right),$$

as $n\rightarrow\infty$, where $D=\left\|x_{0}-x_{*}\right\|$ for any $x_{*}$ in
the set of minimizers of $f$, as long as $d_{0}\leq D$.
```

> [!notation]
> - $T$ — the number of steps taken so far.

## Proof

In the source, Theorem 1 is proved in Appendix A.1. Lemma 10 bounds the weighted sum of the suboptimalities in terms of $D$, the last bound $\delta_T$ and the accumulated gradient norms; the proof then uses that the bound is non-decreasing and stays below $D$, together with Jensen's inequality, to turn that bound into the rate for the average iterate. The source states the corresponding non-asymptotic bound as Theorem 2 in Section 2.

## Remarks

- The rate is the worst-case optimal rate for convex Lipschitz minimization, so the method loses nothing asymptotically by not knowing $D$; the source notes that the asymptotic statement is necessary because for a fixed number of steps a worst-case objective can make the bound depend on $\delta_0$ (Section 2).
- The constant hidden in $O(\cdot)$ does not depend on $\delta_0$, so the initial bound affects the first steps and not the rate.
- The source writes the objective `f`, the minimizer `x_*` and the number of steps `n`; the wiki writes $\mathcal{L}$, $\theta^\star$ and $T$, because $n$ is the number of training examples.
- The theorem is about an abstract convex objective. It names no model system and no architecture, and the source's experiments with networks fall outside its assumptions (Section 4.2).
