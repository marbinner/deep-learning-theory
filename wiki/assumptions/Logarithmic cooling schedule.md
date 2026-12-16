---
type: assumption
summary: The temperature of the mean-field Langevin dynamics is a positive, smooth, decreasing function of time that decays as alpha over log t for large time.
axis: algorithm
source: "[[chizat2022mean]]"
locator: "Section 1.1, second contribution; Section 4, Theorem 4.1"
review: draft
---

The temperature of the mean-field Langevin dynamics is a function $\tau>0$ of time which is smooth, decreasing, and for all sufficiently large $t$ equals

$$\tau=\frac{\alpha}{\log t}$$

with time subscript, for some constant $\alpha>0$. The annealed theorem also requires $\alpha$ to exceed the parameter $\alpha^\star$ in [[Exponential lower bound on the log-Sobolev constant]].

> [!notation]
> - $\tau$ — the temperature of the dynamics; a subscript t denotes its value at time t.
> - $\alpha$ — the numerator of the logarithmic cooling schedule, a positive constant.

```quote
We study the annealed dynamics where the noise $\tau=\tau_{t}$ is time-dependent and decays as $\alpha/\log(t)$ and prove that for $\alpha>0$ large enough, $G(\mu_{t})$ converges towards the minimum of the unregularized functional $F_{0}=G$ (Theorem 4.1).
```

## Remarks

- The source writes the distribution as `\mu_t` and the temperature as `\tau_t`; the schedule is given in the paper's Section 1.1 as `\alpha/\log(t)` and in Theorem 4.1 as a smooth decreasing schedule that equals this for large $t$.
- The source stresses that this logarithmic decay cannot be improved in general: in the linear case `G(\mu)=\int V\,\mathrm{d}\mu`, convergence is lost if `\tau_t` decays faster, and even `\tau_t=\alpha/\log t` fails for `\alpha` too small (Section 4, citing Holley et al.).
