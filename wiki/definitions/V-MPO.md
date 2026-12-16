---
type: definition
kind: procedure
family: rl-algorithm
aliases: [V-MPO]
summary: "An on-policy actor-critic variant of maximum a posteriori policy optimization that performs approximate policy iteration with a learned state-value function and constrained policy improvement."
axis: algorithm
source: "[[song2019vmpo]]"
locator: "Abstract; Section 1; Section 4"
approach: actor-critic
on-policy: yes
value-function: yes
world-model: no
trust-region: constraint
baseline: critic
action-space: [discrete, continuous]
variant-of: "[[Maximum a posteriori policy optimization]]"
review: draft
---

**V-MPO** is an on-policy adaptation of [[Maximum a posteriori policy optimization]] that performs approximate policy iteration with a learned state-value function ([[song2019vmpo]], Abstract; Section 1). Each iteration generates trajectories from a fixed target policy, evaluates that policy by learning a state-value function and estimating advantages, and updates the parametric policy by first constructing a nonparametric target distribution for the update under a sample-based KL constraint and then partially moving the parametric policy toward it under a KL constraint (Section 4). The total loss is the sum of a policy-evaluation loss on the value network and a policy-improvement loss on the policy network, optimized by gradient descent (Section 4, Equations 1–5).

```quote
As an alternative to policy gradient algorithms, we introduce V-MPO, an on-policy adaptation of Maximum a Posteriori Policy Optimization (MPO) that performs policy iteration based on a learned state-value function.
```

## Remarks

- The paper says V-MPO relies on a learned state-value function instead of the state-action value function used in MPO, and first constructs a target distribution for the policy update subject to a sample-based KL constraint before calculating the gradient that partially moves the parameters toward that target under another KL constraint (Section 1).
- The two policy-improvement stages are the E-step, which constructs a nonparametric state-action distribution weighted by exponentiated advantages and constrained by a KL divergence, and the M-step, which fits the parametric policy to it by constrained weighted maximum likelihood (Section 4.2).
- The catalogue's `on-policy` property is `yes` because the paper introduces V-MPO as an adaptation of MPO to the on-policy setting (Abstract; Section 1); it notes that its presented experiments were mostly on-policy and that importance weighting for off-policy data is possible but was not used (Section 4.1).
- The `trust-region` property is `constraint` because the policy update is constrained by sample-based KL constraints rather than a penalty (Section 4).
