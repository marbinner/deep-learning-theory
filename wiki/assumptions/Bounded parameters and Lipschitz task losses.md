---
type: assumption
summary: Every parameter in the class has norm at most a constant and every task loss is Lipschitz in the parameters.
axis: objective
source: "[[peng2023ideal]]"
locator: "Assumption 3, Eq. (14)"
review: draft
---

There are positive constants $\kappa$ and $\chi$ such that every parameter vector $w$ in the hypothesis space satisfies $\lVert w\rVert_2\le\kappa$, and every task loss $\ell_\tau(w;z)$ is $\chi$-Lipschitz in $w$ for every task index $\tau$ and example $z$. Under this condition, the empirical loss of each task converges uniformly to its population loss at rate

$$\zeta(N_\tau,\delta)=O\!\left(\frac{\chi\kappa\sqrt{P\log(N_\tau)\log(P/\delta)}}{\sqrt{N_\tau}}\right),$$

where $N_\tau$ is the number of samples for task $\tau$, $P$ is the parameter dimension, and the bound holds for all $w$ simultaneously with probability at least $1-\delta$.

```quote
#### Assumption 3 (Uniform Convergence) .

Let $B$ and $M$ be two positive constants. Assume $\|\bm{w}\|_{2}\leq B$ for every $\bm{w}\in\mathcal{W}$. Assume that $\ell_{t}(\bm{w};\bm{d})$ is $M$-Lipschitz in $\bm{w}$ for every sample $\bm{d}\sim\mathcal{D}_{t}$ and every $t=1,\dots,T$, i.e., [...] These assumptions suffice to ensure uniform convergence (Shalev-Shwartz et al., 2009, Thm 5): For fixed $t$ and $\delta\in(0,1)$, with probability at least $1-\delta$ we have ($\forall\bm{w}\in\mathcal{W}$)

$$|L_{t}(\bm{w};D_{t})-\mathbb{E}_{\bm{d}\sim\mathcal{D}_{t}}[\ell_{t}(\bm{w};\bm{d})]|\leq\zeta(m_{t},\delta),$$

(14)

where
$\displaystyle\zeta(m_{t},\delta):=O\bigg(\frac{MB\sqrt{n\log(m_{t})\log(n/\delta)}}{\sqrt{m_{t}}}\bigg)$

approaches zero as the sample size $m_{t}$ tends to infinity.
```

> [!notation]
> - $\tau$ — a task index; the source writes it `t`.
> - $z$ — one example; the source writes it `\bm{d}`.
> - $\kappa$ — a uniform bound on the Euclidean norm of every parameter vector in the hypothesis space; the source writes it `B`.
> - $\chi$ — the Lipschitz constant of every task loss in the parameter vector; the source writes it `M`.
> - $N_\tau$ — the number of samples from task $\tau$; the source writes it `m_t`.
> - $\zeta(N_\tau,\delta)$ — the uniform-convergence error bound at sample size $N_\tau$ and failure probability $\delta$.
> - $P$ — the dimension of the parameter vector; the source writes it `n`.
> - $\delta$ — the failure probability.

## Remarks

- The bound is $O(\sqrt{P\log P/N_\tau})$ in the parameter dimension once the constants and log factors are suppressed, so the source notes that the bound requires $N_\tau\gg P\log P$ to be small (Section 4).
- This condition is used to turn empirical all-task guarantees for the Ideal Continual Learner and for rehearsal into population guarantees.
