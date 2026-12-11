---
type: result
summary: "Under the same bounded, smooth task losses, TR-MAML reaches an (epsilon, delta)-stationary point of the min-max objective after O(max{epsilon^-5, delta^-5}) stochastic gradient evaluations in the nonconvex setting."
rigor: proved
kind: theorem
provenance: published
source: "[[collins2020task]]"
locator: "Theorems 2 and 3"
assumes: ["[[Per-task losses bounded, Lipschitz and with Hessian bounded below]]", "[[Train-batch losses smooth and Hessian-Lipschitz]]"]
independent-of: [data, target, architecture, initialization, algorithm, regime]
about: ["[[Meta-learning theory]]"]
quantity: ["[[Duality gap]]"]
uses: ["[[Meta-objective]]", "[[Task]]"]
review: draft
---

Let the tasks be $\mathcal{T}_1, \dots, \mathcal{T}_{M}$, each with $m_i$ task instances, and let $\hat f_{i,j}$ be the loss of task $i$ on instance $j$ at the parameters $w$, with the inner loop one step of gradient descent of step size $\alpha$ on the train batch. Let the per-task meta-loss be $\hat F_i(w)$, the loss of the updated parameters on the test batch, and the min-max meta-objective $\Phi(w, p) = \sum_{i=1}^{M} p_i \hat F_i(w)$ over the parameters $w$ and the task weights $p$ in the probability simplex $\Delta_M$. Under [[Per-task losses bounded, Lipschitz and with Hessian bounded below]] and [[Train-batch losses smooth and Hessian-Lipschitz]], the source's Assumptions 1 and 2, with each $\hat F_i$ possibly nonconvex:

- if the parameters range over all of $\mathbb{R}^d$ (Theorem 2), with step sizes $\eta_w = T_{\mathrm{iter}}^{-\beta_{\mathrm{s}}}$ and $\eta_p = \sqrt{2}\,(T_{\mathrm{iter}}^{2\beta_{\mathrm{s}}}\hat G_p)^{-1}$ for any $\beta_{\mathrm{s}} \in (0, \tfrac{1}{2})$ and $T_{\mathrm{iter}}^{\beta_{\mathrm{s}}} > \tilde M/2$, the output of the algorithm reaches an $(\varepsilon, \delta)$-stationary point — the gradient of $\Phi$ with respect to $w$, the task-weighted average of the per-task meta-gradients, at most $\varepsilon$ in norm, and $\Phi$ at those parameters within $\delta$ of its maximum over the task weights — after $O(\max\{\varepsilon^{-2/\beta_{\mathrm{s}}}, \delta^{-1/\min\{2\beta_{\mathrm{s}}, 1-2\beta_{\mathrm{s}}\}}\})$ stochastic gradient evaluations, which at $\beta_{\mathrm{s}} = \tfrac{2}{5}$ is $O(\max\{\varepsilon^{-5}, \delta^{-5}\})$;
- if the parameters range over a compact convex set (Theorem 3), with the task batch size $C_{\mathrm{task}} = T_{\mathrm{iter}}^{\beta_{\mathrm{s}}}$ and the step sizes $\eta_w = 1/(2\tilde M)$ and $\eta_p = (T_{\mathrm{iter}}^{\beta_{\mathrm{s}}}\hat B\sqrt{M})^{-1}$, the projected gradient is bounded and the algorithm reaches an $(\varepsilon, \delta)$-stationary point after $O(\max\{\varepsilon^{-(2+2\beta_{\mathrm{s}})/\beta_{\mathrm{s}}}, \delta^{-(1+\beta_{\mathrm{s}})/\min\{\beta_{\mathrm{s}}, 1-\beta_{\mathrm{s}}\}}\})$ evaluations, which at $\beta_{\mathrm{s}} = \tfrac{2}{3}$ is again $O(\max\{\varepsilon^{-5}, \delta^{-5}\})$.

```quote
Theorem 2 shows that Algorithm 1 converges in expectation to an $(\epsilon,\delta)$-stationary point of $\phi$ in $\mathcal{O}(\max\{1/\epsilon^{2/\beta},1/\delta^{1/\min\{2\beta,1-2\beta\}}\})$ stochastic gradient evaluations in the unconstrained setting. [...] By setting $\beta=\tfrac{2}{3}$ we treat convergence with respect to $w$ and $p$ equally, yielding a complexity of $\mathcal{O}(\max\{1/\epsilon^{5},1/\delta^{5}\})$ evaluations.
```

> [!notation]
> - $\mathcal{T}_i$ — task $i$: one learning problem, drawn from a distribution over tasks.
> - $M$ — the number of meta-training tasks.
> - $\alpha$ — the step size of the inner loop, the gradient step on one task.
> - $C_{\mathrm{task}}$ — the size of the task batch the algorithm samples at each iteration.
> - $\hat F_i$ — the meta-loss of task $i$: the loss on its test batch after one inner-loop step on its train batch.
> - $\Phi$ — the min-max meta-objective: the task weights $p$ average the per-task meta-losses $\hat F_i$.
> - $\Delta_M$ — the probability simplex on the $M$ tasks: the set of task-weight vectors.
> - $\tilde M$ — the smoothness of each meta-loss $\hat F_i$, from Lemma 3 of the source: $\hat M(1+\alpha\hat M)^2 + \alpha\hat L\hat\rho$.
> - $\hat G_p$ — the bound on the second moment of the stochastic gradient with respect to the task weights, from Lemma 1 of the source.
> - $\varepsilon$ — the accuracy in the two bounds that define an $(\varepsilon, \delta)$-stationary point, and the accuracy of the duality gap in the convex bound.
> - $\delta$ — the accuracy on the objective that defines an $(\varepsilon, \delta)$-stationary point, and the confidence level of a bound that holds with probability at least $1 - \delta$.
> - $T_{\mathrm{iter}}$ — the number of iterations of the algorithm.
> - $\beta_{\mathrm{s}}$ — the exponent that sets the step sizes; the source tunes it to favor one side or the other.

## Proof

The source proves it in Appendices G and H, through propositions that bound the expected gradient norm and the objective using the smoothness of Lemma 3 and the variance of Lemma 4, with the step sizes set as the theorems state.

## Remarks

- An $(\varepsilon, \delta)$-stationary point is the right notion when $\hat F_i$ is nonconvex: the algorithm cannot drive the duality gap to zero, only the gradient of $\Phi$ in $w$ to $\varepsilon$ in norm and $\Phi$ to within $\delta$ of its maximum over the task weights at those parameters (the source's Equation 9).
- The theorem is for the TR-MAML algorithm on the min-max objective of [[collins2020task]], not for the average objective of MAML; it says nothing about what the solution does on tasks other than the $M$ meta-training ones.
- The source notes that $\beta_{\mathrm{s}}$ can be tuned to favor convergence on one side or the other; the $O(\max\{\varepsilon^{-5}, \delta^{-5}\})$ rate is the choice that treats the two equally.