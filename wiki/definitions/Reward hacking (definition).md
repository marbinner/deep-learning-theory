---
type: definition
kind: property
summary: "A pair of reward functions is hackable on a policy set when two policies are ordered one way by the true reward and the other way by the proxy."
source: "[[skalse2022defining]]"
locator: "Definition 1"
review: draft
---

**Reward hacking** is the failure of a proxy reward function: optimizing the proxy leads to a policy that scores worse on the reward that says what the task wanted. Formally, a pair of reward functions is **hackable** relative to a set of policies $\Pi$ when there are two policies $\mu, \mu' \in \Pi$ such that $J_1(\mu) < J_1(\mu')$ and $J_2(\mu) > J_2(\mu')$, taking the first reward function as the true reward and the second as the proxy; the pair is **unhackable** when there is no such pair. The proxy is the reward that is optimized, and the true reward is the one that measures the task. A pair is **equivalent** on $\Pi$ when the two rewards order every pair of policies in $\Pi$ the same way, and a reward is **trivial** on $\Pi$ when every policy in $\Pi$ has the same expected return under it.

```quote
A pair of reward functions $\mathcal{R}_{1}$, $\mathcal{R}_{2}$ are hackable relative to policy set $\Pi$ and an environment $(S,A,T,I,\underline{\hskip 8.5359pt},\gamma)$ if
there exist $\pi,\pi^{\prime}\in\Pi$ such that

$$J_{1}(\pi)<J_{1}(\pi^{\prime})\And J_{2}(\pi)>J_{2}(\pi^{\prime}),$$

else they are unhackable.
```

> [!notation]
> - $\mu$ — a policy: a distribution over actions in each state.
> - $\Pi$ — a set of policies, the policies relative to which hackability is defined.
> - $J_1$ — the expected return of a policy under the first of the two reward functions, the true reward.
> - $J_2$ — the expected return of a policy under the second of the two reward functions, the proxy.

## Remarks

- The definition is symmetric: it does not say which reward is the proxy. The proxy is the one that is optimized, and the ordering of the two policies is the failure. Unhackability is symmetric and not transitive, and the constant reward function is unhackable with respect to every other one ([[skalse2022defining]], Section 4.2).
- The source writes a policy as `π` and a policy set as `\Pi`; this note writes a policy as $\mu$, because $\pi$ is the wiki's circle constant.
- The source's environment is a finite Markov decision process without a reward, written as `MDP\setminus\mathcal{R}`; the reward functions are then defined on state-action pairs, after marginalizing over the next state.
