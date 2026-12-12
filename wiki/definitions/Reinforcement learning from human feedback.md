---
type: definition
kind: procedure
family: rl-algorithm
summary: "Trains a policy from human comparisons: a reward model is fitted to preferences between trajectory segments, and the policy is optimized against the reward it predicts."
aliases: [RLHF]
axis: algorithm
source: "[[christiano2017deep]]"
locator: "Section 2.2"
approach: preference-optimization
on-policy: true
value-function: true
world-model: false
trust-region:
baseline: critic
action-space: [discrete, continuous]
review: draft
---

**Reinforcement learning from human feedback** (RLHF) is a procedure that trains a policy from human preferences instead of from a reward function supplied by the environment: a reward model $\hat r$ is fitted to comparisons between pairs of trajectory segments, and a policy with parameters $\theta$ is trained by reinforcement learning to maximize the reward that the model predicts. A trajectory segment $\tau$ is a sequence of observations and actions $(s_t,a_t)$. The reward model is fitted to the comparisons by cross-entropy, with the probability of a preference between two segments modelled as

$$\hat{\mathbb{P}}[\tau^1 \succ \tau^2] = \frac{\exp\bigl(\sum_t \hat r(s^1_t,a^1_t)\bigr)}{\exp\bigl(\sum_t \hat r(s^1_t,a^1_t)\bigr) + \exp\bigl(\sum_t \hat r(s^2_t,a^2_t)\bigr)}.$$

The parameters of the policy are updated by a reinforcement learning algorithm to maximize $\sum_t \hat r(s_t,a_t)$. The source runs the three processes asynchronously: the policy interacts with the environment, pairs of segments are sent to a human, and the reward model is fitted to the comparisons collected so far.

> [!notation]
> - $s_t$ — the observation at step $t$: what the policy acts on.
> - $a_t$ — the action at step $t$.
> - $\tau$ — a trajectory segment: a sequence of observations and actions.
> - $\hat r$ — the reward model: the reward it predicts for an observation and an action.

```quote
At each point in time our method maintains a policy $\pi:\mathcal{O}\rightarrow\mathcal{A}$ and a reward function estimate $\hat{r}:\mathcal{O}\times\mathcal{A}\rightarrow\mathbb{R}$, each parametrized by deep neural networks. [...] The policy $\pi$ interacts with the environment to produce a set of trajectories $\{\tau^{1},\ldots,\tau^{i}\}$. The parameters of $\pi$ are updated by a traditional reinforcement learning algorithm, in order to maximize the sum of the predicted rewards $r_{t}=\hat{r}\left(o_{t},a_{t}\right)$. [...] We select pairs of segments $\left(\sigma^{1},\sigma^{2}\right)$ from the trajectories $\{\tau^{1},\ldots,\tau^{i}\}$ produced in step 1, and send them to a human for comparison. [...] The parameters of the mapping $\hat{r}$ are optimized via supervised learning to fit the comparisons collected from the human so far.
```

## Remarks

- The source writes the policy as `π`, a trajectory segment as `σ`, the observation and action spaces as `O` and `A`, the observation at step $t$ as `o_t`, and the estimate of the reward as `\hat{r}`; this note writes a segment as $\tau$ and the estimate as $\hat r$, because $\pi$ is the wiki's circle constant and $\sigma$ a standard deviation.
- The source does not fix the policy optimizer: it uses advantage actor-critic (A2C) for the Atari games, which has no trust region, and trust region policy optimization (TRPO) for the simulated robotics tasks, which constrains each step by a trust region. The entry therefore leaves `trust-region` empty.
- The source fits an ensemble of reward predictors, holds out a fraction of the comparisons for validation, and allows a 10% chance that a human answers uniformly at random, to account for human error (Section 2.2.3).
