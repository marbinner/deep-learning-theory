---
type: definition
kind: procedure
family: rl-algorithm
summary: "Samples transitions from a replay memory with a probability that rises with the magnitude of their temporal-difference error, and corrects the resulting bias by importance sampling."
axis: algorithm
source: "[[schaul2016prioritized]]"
locator: "Section 3.2–3.4, Algorithm 1 and Appendix B.1"
approach: value-based
on-policy: false
value-function: true
world-model: false
trust-region: none
baseline: none
action-space: discrete
review: draft
---

**Prioritized experience replay** is a rule for drawing transitions from the replay memory of an off-policy, value-based algorithm such as the [[Deep Q-network]], which gives each stored transition $i$ a priority $u_i$ and samples it with probability

$$P(i)=\frac{u_i^{\alpha}}{\sum_k u_k^{\alpha}},$$

where $\alpha$ sets how far the sampling departs from uniform sampling, which is the case $\alpha = 0$. In the proportional variant the priority is $u_i = |\delta_i| + c$, the magnitude of the last-seen temporal-difference error $\delta_i$ plus a small positive constant $c$ that keeps a transition whose error has fallen to zero from being dropped; in the rank-based variant it is the reciprocal of the position of the transition in the memory sorted by $|\delta_i|$, which makes $P$ a power law. A transition that enters the memory is given the largest priority seen so far, $\max_{i<t} u_i$, so that it is replayed at least once. Because sampling by priority changes the distribution that the updates are drawn from, each update is weighted by the importance-sampling weight

$$\omega_i = \left(N \cdot P(i)\right)^{-\beta},$$

scaled so that the largest weight is $1$, and the weight multiplies the temporal-difference error in the update; the exponent $\beta$ is annealed linearly from an initial value to $1$ over training. With

$$\delta_i = r_i + \gamma_i \max_{a'} Q(s'_i, a') - Q(s_i, a_i),$$

where $s_i$ is the state of transition $i$, $a_i$ its action, $r_i$ its reward, $s'_i$ its next state and $\gamma_i$ its discount, the absolute temporal-difference error measures how far the action-value estimate $Q$ is from its bootstrap target.

> [!notation]
> - $u_i$ — the priority of transition $i$.
> - $P(i)$ — the probability that transition $i$ is sampled.
> - $\alpha$ — the prioritization exponent: how far the sampling departs from uniform.
> - $\delta_i$ — the temporal-difference error of transition $i$: how far its action value is from its bootstrap target.
> - $c$ — the small positive constant added to the absolute temporal-difference error.
> - $\omega_i$ — the importance-sampling weight of transition $i$.
> - $\beta$ — the exponent of the importance-sampling correction, annealed to $1$ over training.

```quote
To overcome these issues, we introduce a stochastic sampling method that
interpolates between pure greedy prioritization and uniform random sampling. We ensure that the probability of being sampled is monotonic in a transition’s priority,
while guaranteeing a non-zero probability even for the lowest-priority transition.
Concretely, we define the probability of sampling transition $i$ as

$$P(i)=\frac{p_{i}^{\alpha}}{\sum_{k}p_{k}^{\alpha}}$$

[...]

where $p_{i}>0$ is the priority of transition $i$.
The exponent $\alpha$ determines how much prioritization is used, with $\alpha=0$ corresponding to the uniform case.

The first variant we consider is the direct, proportional prioritization where $p_{i}=|\delta_{i}|+\epsilon$,
where $\epsilon$ is a small positive constant that prevents the edge-case of transitions not being revisited once their
error is zero.
```

## Remarks

- The source writes the priority as `p_i` and the importance-sampling weight as `w_i`; this note writes them $u_i$ and $\omega_i$, because $p$ is the number of parameters and $w$ the weight vector of a unit in the wiki's notation.
- The algorithm is Algorithm 1 of the source, which replaces the uniform sampling of the replay memory in [[Double DQN]] by the rule above; the paper calls the two variants rank-based and proportional prioritization, and chooses $\alpha$ and the initial $\beta$ for each by a grid search on a subset of games (Section 4).
- The entry records `trust-region: none` and `baseline: none` because the algorithm has neither: Algorithm 1 constrains no update to stay close to a previous policy and subtracts no baseline, as it updates action values rather than a policy gradient.
