---
type: definition
kind: procedure
family: rl-algorithm
summary: "A3C: advantage actor-critic run by several actor-learners in parallel on their own copies of the environment, each applying its accumulated updates to the shared policy and value function without locks."
axis: algorithm
variant-of: "[[Advantage actor-critic]]"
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

**Asynchronous advantage actor-critic** (A3C) is the [[Advantage actor-critic]] procedure run by several actor-learners in parallel, each on its own copy of the environment, in place of an experience replay memory. A thread copies the shared parameters, takes actions from its own policy for up to $t_{\max}$ steps, and accumulates the policy gradient and the squared-error value gradient over those steps, each scaled by the $k$-step advantage estimate

$$\hat A_i = \sum_{j=0}^{k-1} \gamma^j r_{i+j} + \gamma^k V(s_{i+k}; \theta) - V(s_i; \theta),$$

where $k \le t_{\max}$ is the number of steps left in the thread's rollout, and the value target at every step of the rollout is the same $k$-step return, bootstrapped from the value estimate at the last state unless the state is terminal. When the rollout ends, at $t_{\max}$ steps or at a terminal state, the thread applies its accumulated updates to the shared policy and value parameters asynchronously and without locks, and starts a new rollout from a copy of the shared parameters. To the policy update the source adds the entropy of the policy with weight $\beta$, to discourage premature convergence to suboptimal deterministic policies; on discrete actions the policy outputs a softmax over the actions, and on continuous actions a mean vector and a variance of a spherical normal from which the action is sampled.

> [!notation]
> - $s$ — a state of the environment.
> - $a$ — an action.
> - $r_t$ — the reward received at step $t$.
> - $\gamma$ — the discount factor of the return.
> - $V$ — the estimate of the value of a state: the expected return from it under the policy.
> - $t_{\max}$ — the largest number of steps of a thread's rollout between two updates.
> - $\beta$ — the weight of the entropy of the policy added to the objective.
> - $\hat A$ — an estimate of the advantage of an action in a state: its action value less the value of the state.

```quote
The algorithm, which we call asynchronous advantage actor-critic (A3C), maintains a policy $\pi(a_{t}|s_{t};\theta)$ and an estimate of the value function $V(s_{t};\theta_{v})$. Like our variant of n-step Q-learning, our variant of actor-critic also operates in the forward view and uses the same mix of n-step returns to update both the policy and the value-function. The policy and the value function are updated after every $t_{max}$ actions or when a terminal state is reached. The update performed by the algorithm can be seen as $\nabla_{\theta^{\prime}}\log\pi(a_{t}|s_{t};\theta^{\prime})A(s_{t},a_{t};\theta,\theta_{v})$ where $A(s_{t},a_{t};\theta,\theta_{v})$ is an estimate of the advantage function given by $\sum_{i=0}^{k-1}\gamma^{i}r_{t+i}+\gamma^{k}V(s_{t+k};\theta_{v})-V(s_{t};\theta_{v})$, where $k$ can vary from state to state and is upper-bounded by $t_{max}$.
```

## Remarks

- The source writes the policy as `π`, its probability of an action as `π(a_t|s_t;θ)`, the parameters of the policy and of the value function as `θ` and `θ_v`, and the copy a thread works on as `θ′` and `θ_v′`; this note writes the advantage estimate as $\hat A_i$ and the value estimate as $V(s; \theta)$ with the wiki's $\theta$, all trainable parameters, because the wiki writes $\pi$ for the circle constant and $A$ for the advantage, and it keeps `k` for the length of the return because it is the wiki's index.
- The source writes that in practice the policy and the value function always share some of the parameters, and that it typically uses one convolutional network with a softmax output for the policy and one linear output for the value, with all non-output layers shared (Section 4). In the continuous-control experiments the two networks share no parameters (Supplementary Section 9).
- Each actor-learner acts on its own copy of the environment and synchronizes with the shared parameters only at the start of a rollout and at its end; the updates are applied asynchronously, without locks, in the manner of Hogwild! (Section 4).
- In the Atari and TORCS experiments the updates are applied after every 5 actions ($t_{\max} = 5$), with shared RMSProp, a discount of $\gamma = 0.99$ and an entropy weight of $\beta = 0.01$ (Supplementary Section 8); the continuous-control experiments did not use any bootstrapping in the policy or value function updates and batched each episode into a single update (Supplementary Section 9).
- The source states no convergence guarantee for the algorithm; its results on Atari, TORCS, MuJoCo and randomly generated 3D mazes are experiments (Sections 5.1 to 5.4).
