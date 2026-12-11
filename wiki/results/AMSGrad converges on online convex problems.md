---
type: result
summary: On online convex problems with a feasible set of bounded diameter and bounded gradients, AMSGrad with a step size decaying as the inverse square root of the step has a regret bound of order the square root of the number of steps.
rigor: proved
kind: theorem
provenance: published
source: "[[reddi2018convergence]]"
locator: "Theorem 4, Corollary 1"
assumes: ["[[AMSGrad]]", "[[Convex loss in the parameters]]"]
independent-of: [data, target, architecture, initialization, regime]
uses: ["[[Online convex optimization]]", "[[Regret of an online optimizer]]"]
about: ["[[Convergence of adaptive methods]]"]
review: draft
---

Run [[AMSGrad]] on an [[Online convex optimization]] problem whose losses are convex, whose feasible set has bounded diameter $D$ in the maximum norm and whose gradients are bounded in the maximum norm by $G_\infty$ at every step, with a step size $\eta_t = \alpha/\sqrt{t}$, a first-moment decay rate bounded by a constant, $\beta_{1t} \le \beta_1$ for every $t$, and $\gamma = \beta_1/\sqrt{\beta_2} < 1$. Then the [[Regret of an online optimizer|regret]] $\mathcal{R}_T$ after $T$ steps obeys

$$\mathcal{R}_T \le \frac{D^2 \sqrt{T}}{\alpha (1 - \beta_1)} \sum_{1 \le i \le p} \sqrt{\hat{\nu}_{T,i}} + \frac{D^2}{(1 - \beta_1)^2} \sum_{1 \le t \le T} \sum_{1 \le i \le p} \frac{\beta_{1t} \sqrt{\hat{\nu}_{t,i}}}{\eta_t} + \frac{\alpha \sqrt{1 + \log T}}{(1 - \beta_1)^2 (1 - \gamma) \sqrt{1 - \beta_2}} \sum_{1 \le i \le p} \lVert g_{1:T,i} \rVert_2 ,$$

where $\hat{\nu}_{t,i}$ is the $i$-th coordinate of the largest second-moment estimate seen by step $t$, $g_{1:T,i}$ is the column of the gradients of coordinate $i$ over the run, and $\beta_{1t}$ is the first-moment decay rate at step $t$. With the first-moment rate decaying geometrically, $\beta_{1t} = \beta_1 \lambda^{t-1}$, the middle term becomes a constant, and the worst-case dependence on $T$ is $O(\sqrt{T})$ — the source bounds the regret by the minimum of $O(G_\infty \sqrt{T})$ and the bound of the theorem. The bound is data-dependent: it can be considerably better than the $O(\sqrt{dT})$ regret of stochastic gradient descent when $\sum_{1 \le i \le p} \sqrt{\hat{\nu}_{T,i}} \ll \sqrt{p}$ and $\sum_{1 \le i \le p} \lVert g_{1:T,i} \rVert_2 \ll \sqrt{pT}$.

```quote
Theorem 4. Let $\{x_{t}\}$ and $\{v_{t}\}$ be the sequences obtained from Algorithm 2, $\alpha_{t}=\alpha/\sqrt{t}$, $\beta_{1}=\beta_{11}$, $\beta_{1t}\leq\beta_{1}$ for all $t\in[T]$ and $\gamma=\beta_{1}/\sqrt{\beta_{2}}<1$. Assume that $\mathcal{F}$ has bounded diameter $D_{\infty}$ and $\|\nabla f_{t}(x)\|_{\infty}\leq G_{\infty}$ for all $t\in[T]$ and $x\in\mathcal{F}$. For $x_{t}$ generated using the AMSGrad (Algorithm 2), we have the following bound on the regret
```

> [!notation]
> - $D$ — the diameter of the feasible set in the maximum norm.
> - $G_\infty$ — the bound on the maximum norm of the gradient of every loss at every step.
> - $\alpha$ — the constant of the step size $\alpha/\sqrt{t}$.
> - $\beta_{1t}$ — the first-moment decay rate at step $t$, at most $\beta_1$.
> - $\gamma$ — the ratio $\beta_1/\sqrt{\beta_2}$, kept below one.
> - $g_{1:T,i}$ — the column of the $i$-th coordinate of the gradients over the whole run.

## Proof

The source proves it in its Appendix D, along the lines of the analysis of Kingma and Ba but with the two flaws of that proof fixed: the change of the inverse learning rate is kept non-negative by the maximum in AMSGrad, which is what makes the telescoping sum work, and the lemmas that fail in the original analysis are replaced.

## Remarks

- The bound needs the first-moment decay rate to decrease over time in the proof, although the algorithm is run with it constant in practice; with the geometric decay of Corollary 1 the middle term is a constant and the bound is $O(\sqrt{T})$ in the worst case.
- The theorem is for convex losses on the online problem; the source's experiments with neural networks are empirical and carry no theorem.
- The failure mode it rules out is the one of [[Adam does not converge on an online convex problem]]: AMSGrad's per-coordinate learning rate never increases, so the argument of the counterexample does not apply to it. The source runs a synthetic experiment on a one-dimensional convex problem inspired by the non-convergence example (its Figure 1), where Adam's average regret does not fall to zero and its iterate converges to $+1$ while AMSGrad's average regret converges to zero and its iterate converges to the optimal solution.
- The source notes that taking a simple average of the past second moments instead of their maximum gives an algorithm similar to AdaGrad, with similar convergence.