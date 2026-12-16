---
type: assumption
summary: "Policy performance is the expected undiscounted total reward from the initial state distribution, rather than a discounted return or a state-wise value gap."
axis: objective
source: "[[alver2022constructing]]"
uses: ["[[Discounted Markov decision process]]"]
locator: "Section 3, Equation (6) and following paragraph"
review: draft
---

The performance of a policy $g$ on a task with reward $r_\zeta$ is measured by the expected undiscounted total reward from the initial distribution $\mu_0$,

$$J(g,\zeta)=\mathbb{E}_g\left[\sum_{t=0}^{\infty} r_\zeta(s_t,a_t,s_{t+1})\mid s_0\sim\mu_0\right],$$

called the **expected total reward criterion**.

```quote
We define the performance of an arbitrary policy $\pi$ on a task $r_{\mathbf{w}}$ as:

$$J_{r_{\mathbf{w}}}^{\pi}\equiv E_{\pi,P}\left[\sum_{t=0}^{\infty}r_{\mathbf{w}}(S_{t},A_{t},S_{t+1})\Big|S_{0}\sim d_{0}\right],$$

(6)

where $E_{\pi,P}[\cdot]$ denotes the expectation over trajectories induced by $\pi$ and $P$. Note that $J_{r_{\mathbf{w}}}^{\pi}$ is a scalar corresponding to the expected undiscounted return of policy $\pi$ under the initial state distribution $d_{0}$, which is the expected total reward obtained by $\pi$ when starting from $s_{0}\sim d_{0}$.
[...]
It should be noted that the performance measure provided in (6) only measures the expected total reward and thus cannot capture the optimality of the GPI policy.
```

> [!notation]
> - $\zeta$ — the task weight vector.
> - $J(g,\zeta)$ — the expected total reward of policy $g$ on the task with weight $\zeta$.

## Remarks

- The source writes the performance as `J_{r_w}^{\pi}`, the policy as `\pi`, the task weight as `w` and the initial distribution as `d_0`; this note writes $J(g,\zeta)$, $g$, $\zeta$ and $\mu_0$.
- The source says this scalar criterion does not distinguish policies that achieve the same expected total reward in different numbers of time steps.
