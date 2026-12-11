---
type: definition
kind: procedure
family: rl-algorithm
aliases: [A2C, A3C]
summary: "An actor-critic policy gradient that scales the update by an estimate of the advantage, the return less a learned estimate of the value of the state; its source runs it asynchronously (A3C)."
axis: algorithm
source: "[[mnih2016asynchronous]]"
locator: "Section 4"
approach: actor-critic
on-policy: true
value-function: true
world-model: false
trust-region: none
baseline: critic
action-space: [discrete, continuous]
review: draft
---

**Advantage actor-critic** is a policy-gradient method that learns a policy together with an estimate of the value of a state, and uses that estimate as the baseline of the policy gradient, so that the step is scaled by an estimate of the advantage of the action that was taken. With $\mathbb{P}_\theta(a \mid s)$ the probability that the policy takes action $a$ in state $s$, $V(s;\theta)$ the estimate of the value of a state, $r_t$ the reward at step $t$ and $\gamma$ the discount factor, the estimate of the advantage from the return over the next $k$ steps is

$$\hat A_t = \sum_{i=0}^{k-1} \gamma^i r_{t+i} + \gamma^k V(s_{t+k};\theta) - V(s_t;\theta),$$

and the parameters follow

$$\theta \leftarrow \theta + \eta \, \nabla_\theta \log \mathbb{P}_\theta(a_t \mid s_t) \, \hat A_t ,$$

while the value function is fitted to the same $k$-step return by squared error. The source runs several actor-learners in parallel, each on its own copy of the environment, and applies their updates to a shared model without locks, and calls this asynchronous variant A3C.

> [!notation]
> - $s$ — a state of the environment.
> - $a$ — an action.
> - $r_t$ — the reward received at step $t$.
> - $\gamma$ — the discount factor of the return.
> - $V$ — the estimate of the value of a state: the expected return from it under the policy.
> - $A$ — the advantage of an action in a state: its action value less the value of the state.

```quote
The algorithm, which we call asynchronous advantage actor-critic (A3C), maintains a policy $\pi(a_{t}|s_{t};\theta)$ and an estimate of the value function $V(s_{t};\theta_{v})$. Like our variant of n-step Q-learning, our variant of actor-critic also operates in the forward view and uses the same mix of n-step returns to update both the policy and the value-function. The policy and the value function are updated after every $t_{max}$ actions or when a terminal state is reached. The update performed by the algorithm can be seen as $\nabla_{\theta^{\prime}}\log\pi(a_{t}|s_{t};\theta^{\prime})A(s_{t},a_{t};\theta,\theta_{v})$ where $A(s_{t},a_{t};\theta,\theta_{v})$ is an estimate of the advantage function given by $\sum_{i=0}^{k-1}\gamma^{i}r_{t+i}+\gamma^{k}V(s_{t+k};\theta_{v})-V(s_{t};\theta_{v})$, where $k$ can vary from state to state and is upper-bounded by $t_{max}$.
```

## Remarks

- The source writes the policy as `π`, the parameters of the policy as `θ` and `θ′` and those of the value function as `θ_v`; this note writes the probability of an action under the policy as $\mathbb{P}_\theta(a \mid s)$, because $\pi$ is the wiki's circle constant.
- The source says that the parameters of the policy and of the value function are shown as separate for generality but that some of them are shared in practice: the network has one softmax output for the policy and one linear output for the value, with all non-output layers shared. This note writes $\theta$ for all of them.
- The source adds the entropy of the policy to the objective, with a weight of 0.01 in its Atari and TORCS experiments, to discourage premature convergence to suboptimal deterministic policies.
- The estimate of the advantage uses the return over at most a fixed number of steps, in the forward view, rather than a backward view through eligibility traces; the policy and the value function are updated after every fixed number of actions or at a terminal state, with the gradients of those steps accumulated and applied in one update.
