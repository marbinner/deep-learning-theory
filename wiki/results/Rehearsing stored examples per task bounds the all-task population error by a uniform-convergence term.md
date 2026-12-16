---
type: result
summary: Storing s_tau examples from each earlier task and retraining with the current task bounds the sum of all-task population losses by the task optima plus uniform-convergence error terms.
rigor: proved
kind: theorem
provenance: published
source: "[[peng2023ideal]]"
locator: "Section 4.4, Theorem 3, Eq. (19)"
assumes: ["[[Tasks have a shared population minimizer]]", "[[Bounded parameters and Lipschitz task losses]]"]
independent-of: [initialization]
about: ["[[Memory needed for continual learning]]"]
review: draft
---

There are $T$ tasks with population distributions $\mathcal{D}_\tau$ and losses $\ell_\tau$, and task $\tau$ has $N_\tau$ i.i.d. samples in its empirical risk $\hat R_\tau$. Suppose that [[Tasks have a shared population minimizer|the tasks have a common population minimizer]] and that [[Bounded parameters and Lipschitz task losses|the parameters are bounded and the losses are Lipschitz]], so each empirical task loss satisfies the uniform-convergence bound $\zeta(N_\tau,\delta)$ with probability at least $1-\delta$. Store $s_\tau$ examples from each earlier task $\tau=1,\dots,T-1$ and, on the last task, choose a global minimizer $\bar w$ of

$$\hat R_T(w)+\sum_{\tau=1,\ldots,T-1}\frac{1}{s_\tau}\sum_{z\in\mathcal{M}_\tau}\ell_\tau(w;z),$$

where $\mathcal{M}_\tau$ is the stored set of $s_\tau$ examples from task $\tau$. Then, with probability at least $1-\delta$,

$$\sum_{\tau=1,\ldots,T}\mathbb{E}_{z\sim\mathcal{D}_\tau}\bigl[\ell_\tau(\bar w;z)\bigr]\;\le\;\sum_{\tau=1,\ldots,T}c_\tau^\star+\zeta\!\left(N_T,\frac{\delta}{T}\right)+\sum_{\tau=1,\ldots,T-1}\zeta\!\left(s_\tau,\frac{\delta}{T}\right),$$

where $c_\tau^\star$ is the minimum population loss of task $\tau$. The bound is on the sum of population losses over all tasks, not on each task separately, and it depends on the number of stored examples $s_\tau$ from each task but not on which examples are stored.

```quote
#### Theorem 3 (Rehearsal $\approx$ $\ICL$) .

Under Assumptions 2 and 3, with probability at least $1-\delta$, every global minimizer $\overline{\bm{w}}$ of the rehearsal objective (18) satisfies

$$\begin{split}\sum_{t=1}^{T}c^{*}_{t}\leq\sum_{t=1}^{T}\mathbb{E}_{\bm{d}\sim\mathcal{D}_{t}}[\ell_{t}(\overline{\bm{w}};\bm{d})]\leq\sum_{t=1}^{T}c^{*}_{t}+\textnormal{ERROR}\\
\textnormal{where\ }\textnormal{ERROR}:=\zeta(m_{T},\delta/T)+\sum_{t=1}^{T-1}\zeta(s_{t},\delta/T).\end{split}$$

(19)

Note how (19) reveals the way rehearsal affects generalization: A larger memory buffer ($s_{t}$) means a smaller $\zeta(s_{t},\delta/T)$, implying better generalization. Crucially, this bound remains the same as long as we store the same number of samples for each task (say $s_{t}$) regardless of which samples we store (a natural consequence of the i.i.d. assumption).
```

> [!notation]
> - $T$ — the number of tasks in the sequence.
> - $\tau$ — a task index from $1$ to $T$; the source writes it `t`.
> - $N_\tau$ — the number of examples available for task $\tau$; the source writes it `m_t`.
> - $s_\tau$ — the number of examples stored from earlier task $\tau$.
> - $\mathcal{M}_\tau$ — the set of $s_\tau$ stored examples from task $\tau$.
> - $z$ — one example; the source writes it `\bm{d}`.
> - $c_\tau^\star$ — the minimum population loss of task $\tau$.
> - $\bar w$ — a global minimizer of the rehearsal objective.
> - $\zeta(N,\delta)$ — the uniform-convergence error bound at sample size $N$ and failure probability $\delta$.
> - $\delta$ — the failure probability.

## Proof

The proof is in the source's Appendix (Theorem 3). It combines the uniform convergence of each stored set's empirical loss to its task population loss, with failure probability split as $\delta/T$ by a union bound, and the optimality of the rehearsal minimizer for the empirical rehearsal objective. The upper bound is the empirical optimum of the current task plus the convergence terms of all stored sets.

## Remarks

- The theorem requires the shared population minimizer and uniform-convergence assumptions; it does not hold for tasks whose optimal predictors conflict, as happens when a shared latent subspace rotates ([[Tasks have a shared population minimizer]]).
- The source states explicitly that the bound is on the multitask error and not on the error of each task separately (Section 4.4).
- Because the error term $\zeta(s_\tau,\delta/T)$ shrinks only as $O(1/\sqrt{s_\tau})$, the bound shows that a larger stored set improves the guarantee but does not state the smallest $s_\tau$ that makes the error fall below a target threshold.
