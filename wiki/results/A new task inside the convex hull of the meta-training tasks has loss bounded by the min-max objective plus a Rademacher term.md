---
type: result
summary: "A new task whose distribution is a mixture of the meta-training task distributions has expected loss at the min-max solution at most the min-max objective plus a Rademacher term."
rigor: proved
kind: theorem
provenance: published
source: "[[collins2020task]]"
locator: "Theorem 4"
assumes: ["[[Per-task losses bounded, Lipschitz and with Hessian bounded below]]"]
independent-of: [target, architecture, initialization, algorithm, regime]
about: ["[[Meta-learning theory]]"]
quantity: []
uses: ["[[Meta-objective]]", "[[Task]]"]
review: draft
---

Let the tasks be $\mathcal{T}_1, \dots, \mathcal{T}_{M}$, each with $m_i$ task instances drawn i.i.d. from its own distribution over task instances, and let $\hat F_i$ be the empirical meta-loss of task $i$ at the parameters $w$ after one inner-loop step. Let $w^{\star}$ be the optimal solution of the min-max meta-training objective, and let a new task be drawn with distribution $\mathcal{P}_{M+1}$ that is a mixture of the meta-training task distributions, $\mathcal{P}_{M+1} = \sum_{i=1}^{M} a_i \mathcal{P}_i$ for weights $a$ in the probability simplex $\Delta_M$. Then, under [[Per-task losses bounded, Lipschitz and with Hessian bounded below]], with probability at least $1 - \delta$ over the draw of the task instances,

$$F_{M+1}(w^{\star}) \le \min_{w\in\mathcal{W}}\max_{p\in\Delta_M}\sum_{i=1}^{M} p_i \hat F_i(w) + 2 a_i \mathfrak{R}^{i}_{m_i}(\mathcal{G}) + a_i \hat B \sqrt{\frac{\log(M/\delta)}{2 m_i}},$$

where $F_{M+1}$ is the expected meta-loss of the new task, $\mathfrak{R}^{i}_{m_i}(\mathcal{G})$ is the Rademacher complexity of the family of updated-loss functions on the $m_i$ instances of task $i$, and $\hat B$ bounds the per-task losses. The bound is at the min-max solution $w^{\star}$ and for one new task whose distribution is the mixture, at a time; the source's own reading of the theorem is that the min-max meta-training solution "leverages the diversity of the meta-training tasks to generalize across their full convex hull, not just a local neighborhood of the solution".

```quote
For a new task with distribution $\mathcal{D}_{n+1}$, if $\mathcal{D}_{n+1}=\sum_{i=1}^{n}a_{i}\mathcal{D}_{i}$ for $a\in\Delta_{n}$, then [...] Theorem 4 shows that the min-max meta-training solution leverages the diversity of the meta-training tasks to generalize across their full convex hull, not just a local neighborhood of the solution.
```

> [!notation]
> - $\mathcal{T}_i$ — task $i$: one learning problem, drawn from a distribution over tasks.
> - $M$ — the number of meta-training tasks.
> - $\hat F_i$ — the meta-loss of task $i$: the loss on its test batch after one inner-loop step on its train batch.
> - $F_{M+1}$ — the expected meta-loss of the new task: the expectation of the same quantity over its task instances.
> - $\mathcal{P}_{M+1}$ — the distribution over the task instances of the new task.
> - $a_i$ — the weight of meta-training task $i$ in the mixture that gives the new task's distribution.
> - $\mathfrak{R}^{i}_{m_i}(\mathcal{G})$ — the Rademacher complexity of the family $\mathcal{G}$ of updated-loss functions on the $m_i$ instances of task $i$.
> - $\mathcal{G}$ — the family of functions $w \mapsto \hat f(w - \alpha \nabla \hat f(w, D^{\mathrm{train}}), D^{\mathrm{test}})$ over the parameters $w$ in $\mathcal{W}$.
> - $\alpha$ — the step size of the inner loop, the gradient step on one task.
> - $\varepsilon$ — the accuracy in the two bounds that define an $(\varepsilon, \delta)$-stationary point, and the accuracy of the duality gap in the convex bound.
> - $\delta$ — the accuracy on the objective that defines an $(\varepsilon, \delta)$-stationary point, and the confidence level of a bound that holds with probability at least $1 - \delta$.
> - $\Delta_M$ — the probability simplex on the $M$ tasks: the set of task-weight vectors.
> - $w^{\star}$ — the optimal solution of the min-max meta-training objective.

## Proof

The source proves it in Appendix I.2: Proposition 1 bounds the expected loss of one task by its empirical loss plus twice its Rademacher complexity plus a deviation term, by a standard Rademacher bound under Assumption 1; the new task's loss is the mixture of the tasks' losses, and the bound follows by applying Proposition 1 to each task with a union bound over the $M$ tasks and optimizing over the task weights.

## Remarks

- The mixture condition is the whole content of the theorem: a new task whose distribution is not a mixture of the meta-training task distributions — one with a task instance outside their convex hull — is not covered.
- The bound is on the expected loss of the new task at the min-max solution, not on the loss of the MAML solution of the average objective; the source contrasts the two in its introduction, where the average solution "may perform arbitrarily poorly on tasks that differ significantly from the average task instance".
- The Rademacher terms are over the pooled task instances and do not shrink with the number of new tasks; the theorem bounds one new task at a time.