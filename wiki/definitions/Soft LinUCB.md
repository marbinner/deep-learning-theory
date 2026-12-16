---
type: definition
kind: procedure
axis: algorithm
summary: "A softmax version of LinUCB for a stochastic linear bandit: fit ridge regression to past rewards, form an upper confidence bound for each action, and sample an action from the softmax of the bounds."
source: "[[lin2023transformers]]"
locator: "Section 4.1"
review: draft
---

**Soft LinUCB** is the bandit algorithm that, at step $t$ of a [[Stochastic linear bandit|stochastic linear bandit]], fits the ridge regression estimate

$$w_{\mathrm{ridge},\lambda}^t = \arg\min_{w\in\mathbb{R}^d}\sum_{j=1}^{t-1}(r_j-\langle a_j,w\rangle)^2+\lambda\lVert w\rVert_2^2,$$

forms the upper confidence bound

$$v_{tk}^\star = \langle a_{t,k},w_{\mathrm{ridge},\lambda}^t\rangle + \alpha\left(a_{t,k}^\top\left(\lambda I_d+\sum_{j=1}^{t-1}a_j a_j^\top\right)^{-1}a_{t,k}\right)^{1/2}$$

for each action $k$, and samples action $k$ with probability proportional to $\exp(v_{tk}^\star/\tau)$ (the softmax of the bounds scaled by a temperature $\tau>0$). As $\tau\to 0$ it recovers LinUCB.

```quote
We assume the context algorithm ${\mathsf{Alg}}_{0}$ is the soft LinUCB (Chu et al., 2011). Specifically, for each time step $t\in[{T}]$, the learner estimates the parameter ${{\mathbf{w}}^{*}}$ using linear ridge regression ${\mathbf{w}}^{t}_{{\rm ridge},\lambda}:=\argmin_{{\mathbf{w}}\in\mathbb{R}^{d}}\sum_{j=1}^{t-1}({r}_{j}-\left\langle{a}_{j},{\mathbf{w}}\right\rangle)^{2}+\lambda\|{\mathbf{w}}\|_{2}^{2}$. Subsequently, the learner calculates the upper confidence bounds for the reward of each action as $v^{*}_{tk}:=\langle{\mathbf{a}}_{t,k},{\mathbf{w}}^{t}_{{\rm ridge},\lambda}\rangle+{\alpha}\cdot({\mathbf{a}}_{t,k}^{\top}(\lambda{\mathbf{I}}_{d}+\sum_{j=1}^{t-1}{a}_{j}{a}_{j}^{\top})^{-1}{\mathbf{a}}_{t,k})^{1/2}$. Finally, the learner selects an action ${a}_{t}$ according to probability $\{p^{*}_{t,j}\}_{j\in[{A}]}={\rm softmax}(\{v^{*}_{tj}/{\tau}\}_{j\in[{A}]})$ for some sufficiently small ${\tau}>0$. Note that the soft LinUCB ${\mathsf{Alg}}_{{\mathrm{sLinUCB}}({\tau})}$ recovers LinUCB as ${\tau}\to 0$.
```

> [!notation]
> - $v_{tk}^\star$ — the upper confidence bound of action $k$ at step $t$: the quantity the source writes `v^{*}_{tk}` and maximizes in its softmax over the bounds.
> - $\alpha$ — the confidence width; the source writes it `\alpha`.
> - $\tau$ — the temperature of the softmax; the source writes it `\tau`.
> - $p_{tj}^\star$ — the probability assigned to action $j$ at step $t$, as an abbreviation of `p^{*}_{t,j}`.
> - $a_t$ — the action vector selected at step $t$, and $a_{t,k}$ the $k$-th action vector at step $t$.
> - $r_j$ — the reward observed at step $j$.

## Remarks

- The source defines the confidence parameter $\alpha$ from the bounds on the noise, the action norms and the parameter norm of [[Bounded linear-bandit action vectors, parameter and noise]].
- The paper denotes soft LinUCB by `\mathsf{Alg}_{\mathrm{sLinUCB}(\tau)}` in its text.
- The source shows that a decoder-based transformer with masked ReLU attention can approximate this algorithm ([[Transformers with masked ReLU attention approximate soft LinUCB]]).
