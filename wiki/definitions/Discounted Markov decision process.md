---
type: definition
kind: object
summary: "A finite-state, finite-action Markov decision process with bounded reward, discounted returns and an initial state distribution."
axis: target
source: "[[chen2019information]]"
locator: "Section 2.1"
review: draft
---

A **discounted Markov decision process** is a tuple $M=(\mathcal{S},\mathcal{A},P,r,\gamma,\mu_0)$ with finite state space $\mathcal{S}$, finite action space $\mathcal{A}$, transition kernel $P(s'\mid s,a)$, reward function $r(s,a)\in[0,r_{\max}]$, discount factor $\gamma\in[0,1)$ and initial state distribution $\mu_0$ over $\mathcal{S}$. A policy $g$ maps each state to a distribution over actions; its value function $V^g(s)$ is the expected discounted return from $s$ following $g$, and its action-value function $Q^g(s,a)$ is the expected discounted return from taking $a$ at $s$ and following $g$ afterwards. A deterministic stationary policy $g^\star$ maximizes $V^g(s)$ at every state, and $V^\star=V^{g^\star}$, $Q^\star=Q^{g^\star}$.

```quote
Let $M=(\mathcal{S},\mathcal{A},P,R,\gamma,\eta_{1})$ be an MDP, where $\mathcal{S}$ is the finite (but can be arbitrarily large) state space, $\mathcal{A}$ is the finite action space, $P:\mathcal{S}\times\mathcal{A}\to\Delta(\mathcal{S})$ is the transition function ($\Delta(\cdot)$ is the probability simplex), $R:\mathcal{S}\times\mathcal{A}\to[0,R_{\max}]$ is the reward function, $\gamma\in[0,1)$ is the discount factor, and $\eta_{1}$ is the initial distribution over states.
```

> [!notation]
> - $M$ — the Markov decision process tuple.
> - $\mathcal{S}$ — the finite state space.
> - $\mathcal{A}$ — the finite action space.
> - $s$ — a state of the MDP.
> - $a$ — an action available at a state.
> - $P$ — the transition kernel: `P(s'\mid s,a)` is the probability of moving to `s'` from `(s,a)`.
> - $r$ — the reward function: `r(s,a)` is the reward of taking `a` at `s`.
> - $r_{\max}$ — the upper bound on the reward function.
> - $\gamma$ — the discount factor.
> - $\mu_0$ — the initial state distribution.
> - $g$ — a policy of the MDP.
> - $V^g$ — the value function of `g`: the expected discounted return from a state under `g`.
> - $Q^g$ — the action-value function of `g`: the expected discounted return from a state and action under `g` afterwards.
> - $g^\star$ — an optimal deterministic stationary policy: one that maximizes `V^g(s)` at every state.
> - $V^\star$ — the optimal value function `V^{g^\star}`.
> - $Q^\star$ — the optimal action-value function `Q^{g^\star}`.
> - $V_{\max}$ — the bound `r_{\max}/(1-\gamma)` on the value functions.
## Remarks

- The source writes the reward function as `R`, the initial distribution as `\eta_{1}` and the policy as `\pi`; this note writes them $r$, $\mu_0$ and $g$, because $R$ is the wiki's risk, $\eta$ its learning rate and $\pi$ the circle constant. It writes the reward function `R(s,a)` as $r(s,a)$.
- The source states the result for finite state and action spaces, bounded reward in $[0,r_{\max}]$ and discount below one; the initial state distribution enters the occupancy measures used in the coverage conditions.