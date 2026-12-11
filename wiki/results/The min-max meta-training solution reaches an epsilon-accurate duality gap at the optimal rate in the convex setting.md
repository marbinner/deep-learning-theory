---
type: result
summary: TR-MAML reaches a duality gap of at most epsilon after O(epsilon^-2) stochastic gradient evaluations, the optimal rate for a convex-concave stochastic min-max problem.
rigor: proved
kind: theorem
provenance: published
source: "[[collins2020task]]"
locator: "Theorem 1"
assumes: ["[[Per-task losses bounded, Lipschitz and with Hessian bounded below]]"]
independent-of: [data, target, architecture, initialization, algorithm, regime]
about: ["[[Meta-learning theory]]"]
quantity: ["[[Duality gap]]"]
uses: ["[[Meta-objective]]", "[[Task]]"]
review: draft
---

Let the tasks be $\mathcal{T}_1, \dots, \mathcal{T}_{M}$, each with $m_i$ task instances, and let $\hat f_{i,j}$ be the loss of task $i$ on instance $j$ at the parameters $w$, with the inner loop one step of gradient descent of step size $\alpha$ on the train batch. Let the per-task meta-loss be the loss of the updated parameters on the test batch,

$$\hat F_i(w) := \frac{1}{m_i} \sum_{j=1}^{m_i} \hat f_{i,j}\bigl(w - \alpha \nabla \hat f_{i,j}(w, D^{\mathrm{train}}_{i,j}),\, D^{\mathrm{test}}_{i,j}\bigr),$$

and the min-max meta-objective $\Phi(w, p) = \sum_{i=1}^{M} p_i \hat F_i(w)$ over the parameters $w$ in a ball of radius $R_{\mathcal{W}}$ and the task weights $p$ in the probability simplex $\Delta_M$. Under [[Per-task losses bounded, Lipschitz and with Hessian bounded below]], the source's Assumption 1, with each $\hat F_i$ convex and the step sizes $\eta_w = 2R_{\mathcal{W}} / ((1+\alpha\hat H)\hat L \sqrt{M\, T_{\mathrm{iter}}})$ and $\eta_p = 2/(\hat G_p \sqrt{T_{\mathrm{iter}}})$, the output of the TR-MAML algorithm satisfies

$$\mathbb{E}\left[\max_{p\in\Delta_M}\Phi(w_{T_{\mathrm{iter}}},p)-\min_{w\in\mathcal{W}}\Phi(w,p_{T_{\mathrm{iter}}})\right]\leq\frac{3\sqrt{M}R_{\mathcal{W}}(1+\alpha\hat{H})\hat{L}+3\hat{G}_{p}}{\sqrt{T_{\mathrm{iter}}}},$$

so TR-MAML reaches an expected duality gap of at most $\varepsilon$ after $T_{\mathrm{iter}} = O(\varepsilon^{-2})$ iterations, the optimal rate for a convex-concave stochastic min-max problem, with a constant number of stochastic oracle evaluations per iteration.

```quote
Theorem 1. (Adapted from (Mohri et al., 2019), Theorem 2) Consider problem (3) when each $\hat{F}_{i}$ is convex and Assumption 1 holds. Suppose there exists a ball of radius $R_{\mathcal{W}}$ that contains $\mathcal{W}$. With step sizes $\eta_{w}={2R_{\mathcal{W}}}/({(1+\alpha\hat{H})\hat{L}\sqrt{nT}})$ and $\eta_{p}={2}/(\hat{G}_{p}\sqrt{T_{\mathrm{iter}}})$, the output of TR-MAML satisfies: [...] Thus, TR-MAML requires $T=\mathcal{O}(1/\epsilon^{2})$ iterations to reach an expected duality gap of at most $\epsilon$. Since it computes a constant number of stochastic oracle evaluations per iteration, its convergence rate is the optimal $\mathcal{O}(1/\epsilon^{2})$ stochastic oracle calls to reach an $\epsilon$-accurate solution.
```

> [!notation]
> - $\alpha$ — the step size of the inner loop, the gradient step on one task.
> - $\hat F_i$ — the meta-loss of task $i$: the loss on its test batch after one inner-loop step on its train batch.
> - $\mathcal{T}_i$ — task $i$: one learning problem, drawn from a distribution over tasks.
> - $M$ — the number of meta-training tasks.
> - $\Phi$ — the min-max meta-objective: the task weights $p$ average the per-task meta-losses $\hat F_i$.
> - $\Delta_M$ — the probability simplex on the $M$ tasks: the set of task-weight vectors.
> - $\hat G_p$ — the bound on the second moment of the stochastic gradient with respect to the task weights, from Lemma 1 of the source.
> - $\varepsilon$ — the accuracy in the two bounds that define an $(\varepsilon, \delta)$-stationary point, and the accuracy of the duality gap in the convex bound.
> - $\delta$ — the accuracy on the objective that defines an $(\varepsilon, \delta)$-stationary point, and the confidence level of a bound that holds with probability at least $1 - \delta$.
> - $T_{\mathrm{iter}}$ — the number of iterations of the algorithm.

## Proof

The source proves it in Appendix C, by adapting Theorem 2 of Mohri et al. (2019), a simplified version of Theorem 1 of Juditsky et al. (2011), to the TR-MAML iterates; the assumptions it uses are stated in its Appendix A.

## Remarks

- The convexity is of each $\hat F_i$, the nested loss of one task; the source notes that convexity of each $\hat f_{i,j}$ does not imply it. The theorem itself assumes Assumption 1 only; the source's Lemma 2, which transfers strong convexity of the test losses to $\hat F_i$, needs the smoothness assumption [[Train-batch losses smooth and Hessian-Lipschitz]] on the train losses, but Lemma 2 is not a hypothesis of Theorem 1.
- The theorem is for the TR-MAML algorithm on the min-max objective of [[collins2020task]], not for the average objective of MAML; it says nothing about what the solution does on tasks other than the $M$ meta-training ones.
- The bound is on the duality gap, the quantity the algorithm drives to zero; the parameters and the task weights are both random, and the expectation is over both.
- The inner-loop step size $\alpha$ enters the bound through the factor $1 + \alpha\hat H$; the theorem states no restriction on it beyond what makes the step sizes well defined.