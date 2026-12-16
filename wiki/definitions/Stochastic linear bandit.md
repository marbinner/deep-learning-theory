---
type: definition
kind: object
axis: [data, target]
summary: A finite-horizon bandit in which each action is a vector and the reward is the inner product of the action with an unknown vector plus zero-mean noise.
source: "[[lin2023transformers]]"
locator: "Section 4.1"
review: draft
---

A **stochastic linear bandit** is an environment $\mathsf{M} = (w^\star, \mathcal{E}, \mathbb{A}_1, \dots, \mathbb{A}_T)$. At time $t\in[T]$, the learner chooses an action $a_t$ from a set $\mathbb{A}_t = \{a_{t,1},\dots,a_{t,A}\}$ of $A$ vectors in $\mathbb{R}^d$ (the set may vary over time), receives the reward

$$r_t = \langle a_t, w^\star\rangle + \varepsilon_t,$$

and the context passes deterministically to $\mathbb{A}_{t+1}$ regardless of the action. The vector $w^\star\in\mathbb{R}^d$ is an unknown parameter and $\{\varepsilon_t\}$ are independent zero-mean noise variables drawn from $\mathcal{E}$. The definition fixes the data (the action sets) and the target (the reward as a linear function of the action with additive noise).

```quote
A stochastic linear bandit environment is defined by ${\mathsf{M}}=({{\mathbf{w}}^{*}},{\mathcal{E}},{{\mathbb{A}}}_{1},\ldots,{{\mathbb{A}}}_{T})$. For each time step $t\in[{T}]$, the learner chooses an action ${a}_{t}\in\mathbb{R}^{d}$ from a set of actions ${\mathbb{A}}_{t}=\{{\mathbf{a}}_{t,1},\ldots,{\mathbf{a}}_{t,{A}}\}$, which consists of ${A}$ actions and may vary over time. Upon this action selection, the learner receives a reward ${r}_{t}=\left\langle{a}_{t},{{\mathbf{w}}^{*}}\right\rangle+{\varepsilon}_{t}$. Here,$\{{\varepsilon}_{t}\}\sim_{iid}{\mathcal{E}}$ are zero-mean noise variables, and ${{\mathbf{w}}^{*}}\in\mathbb{R}^{d}$ represents an unknown parameter vector. Stochastic linear bandit can be cast into our general framework by setting $s_{t}={{\mathbb{A}}}_{t}$ and adopting a deterministic transition where $s_{t}$ transits to $s_{t+1}$ deterministically regardless of the chosen action.
```

> [!notation]
> - $\mathsf{M}$ — the bandit environment.
> - $w^\star$ — the unknown parameter vector of the reward function; the source writes it `\mathbf{w}^{*}`.
> - $\mathcal{E}$ — the distribution of the reward noise.
> - $\mathbb{A}_t$ — the set of $A$ actions available at step $t$.
> - $a_t$ — the action vector chosen at step $t$; the source writes it `\mathbf{a}_{t}` and the $k$-th action vector `\mathbf{a}_{t,k}`.
> - $r_t$ — the reward received at step $t$.
> - $\varepsilon_t$ — the zero-mean noise added to the reward at step $t$.
> - $A$ — the number of actions available at a step.
> - $T$ — the number of steps of the bandit.
> - $s_t$ — the state at step $t$, which is the action set $\mathbb{A}_t$.

## Remarks

- The source uses symbols $A$ for the number of actions, $T$ for the horizon and the wiki's input dimension $d$ for the dimension of the action vectors; this note keeps those symbols.
- The source identifies the state $s_t$ with the action set $\mathbb{A}_t$ in its general reinforcement learning framework, so the bandit is a deterministic-transition environment with state $s_t=\mathbb{A}_t$.
- Bounds on the norms of the action vectors, of $w^\star$ and of the noise are a separate condition; without them the confidence width in an algorithm such as LinUCB can fail to be finite.
