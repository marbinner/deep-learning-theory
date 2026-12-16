---
type: definition
kind: object
axis: [data, target]
summary: A finite-state Markov reward process with a fixed policy, transition probabilities, rewards, discount factor and value function, together with linear value approximation by a feature map.
source: "[[wang2025towards]]"
locator: "Section 3.1"
review: draft
---

A **discounted Markov reward process** is obtained from an infinite-horizon Markov decision process with finite state space $\mathcal{S}$ by fixing a policy $g$. It is specified by the tuple $(\mathcal{S}, \mathsf{P}, \mathsf{P}_0, r, \gamma)$: a state-transition probability $\mathsf{P}(s'\mid s)$ of moving from $s$ to $s'$, an initial state distribution $\mathsf{P}_0$, a bounded reward function $r(s)$, and a discount factor $\gamma\in[0,1)$. The goal of policy evaluation is to estimate the value function

$$v(s) \doteq \mathbb{E}\!\left[\sum_{t=0}^{\infty}\gamma^t r(s_t) \mid s_0 = s\right].$$

With a feature map $\psi:\mathcal{S}\to\mathbb{R}^d$ and a weight vector $w$, the linear approximation of the value function is $\hat v_w(s)\doteq \psi(s)^\top w$. The definition fixes the data (the state space, transition probabilities and feature map) and the target (the reward function and discounted value it defines).

```quote
When the policy $\pi$ is fixed, the MDP reduces to a Markov reward process (MRP), characterized by the tuple $\langle\mathcal{S},p,p_{0},r,\gamma\rangle$, where $p(s^{\prime}\mid s)\doteq\sum_{a\in\mathcal{A}}\pi(a\mid s)p(s^{\prime}\mid s,a)$ and $r(s)\doteq\sum_{a\in\mathcal{A}}\pi(a|s)r(s,a)$.
The goal of policy evaluation is estimating the value function $v:\mathcal{S}\to\mathbb{R}$, defined as
$v(s)\doteq\mathbb{E}\quantity[\sum_{t = 0}^\infty\gamma^t R_{t+1} \Big| S_0 = s].$
Since we will only consider policy evaluation tasks in this work, we will work with MRPs for simplicity.
It is common to approximate $v$ with some parametric model $\hat{v}_{w}$ where $w\in\mathbb{R}^{d}$ is the weight.
One of the simplest function approximators is arguably the linear model.
Suppose there exists some feature mapping $\phi:\mathcal{S}\to\mathbb{R}^{d}$, a linear function approximation of $v$ is then $\hat{v}_{w}(s)\doteq\phi(s)^{\top}w\approx v(s)$.
```

> [!notation]
> - $\mathcal{S}$ — the finite state space.
> - $s$ — a state of the Markov reward process.
> - $g$ — the fixed policy of the underlying Markov decision process; the source writes it `\pi`.
> - $\mathsf{P}$ — the transition probability: $\mathsf{P}(s'\mid s)$ is the probability of moving from $s$ to $s'$ under the fixed policy; the source writes it `p`.
> - $\mathsf{P}_0$ — the initial state distribution; the source writes it `p_{0}`.
> - $r$ — the reward function: $r(s)$ is the expected reward at state $s$.
> - $\gamma$ — the discount factor.
> - $v$ — the value function of the fixed policy: $v(s)$ is the expected discounted return from state $s$.
> - $\psi$ — the feature map from states to $\mathbb{R}^d$; the source writes it `\phi`.
> - $\hat v_w$ — the linear approximation of the value function with weight vector $w$; the source writes it `\hat{v}_{w}`.

## Remarks

- The source reduces an infinite-horizon Markov decision process with finite state space $\mathcal S$ and action space to an MRP by fixing the policy, so the transition probability and reward are those of the fixed policy.
- The source discusses the mean square value error under the stationary distribution of the chain and linear approximation of the value function; the ergodicity condition is stated separately as [[Ergodic transition dynamics]].
- The source writes the reward function of the fixed policy as `r(s)`, the feature map as `\phi` and the transition probability as `p`; this note writes the transition probability $\mathsf{P}$ and the feature map $\psi$ because the wiki's $p$ is the number of trainable parameters and its spelling rule writes $\psi$.
- The wiki's $\theta$ is the transformer's trainable parameters, not the value weight, so the value weight is the wiki's linear-predictor weight $w$.
