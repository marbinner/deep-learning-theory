---
type: definition
kind: procedure
aliases: [branched rollout, k-branched rollout]
summary: "A rollout of a learned model that begins at a state under the data-collecting policy's state distribution and runs k steps under the current policy and the model, keeping the model off the earlier states."
axis: trajectory
source: "[[janner2019when]]"
locator: "Section 4.2"
review: draft
---

A **branched rollout** of length $k$ is a way of generating transitions with a learned model: a rollout begins at a state drawn under the state distribution of the data-collecting policy $g_0$ in the true environment — formally, the branch point is chosen with probability proportional to $\gamma^t$, the geometric weight of the discount — and then runs $k$ steps under the current policy $g$ and the learned model $q_\theta$, the next state of each step drawn from $q_\theta$ and the action from $g$. The states before the branch come from the true dynamics; only the $k$ steps after it come from the model. The source does not state what the return of the branched rollout, $J_{\mathrm{branch}}(g)$, includes after the $k$ model steps; it uses the quantity in the bounds of Theorems 4.2 and 4.3 and proves the bounds from it without defining it. The reading this note takes, consistent with the proofs of Theorems A.2 and A.3 — which compare it with returns of rollouts that run past the branch — is that it is the expected discounted sum of rewards of the $k$ model steps together with the discounted continuation of the true return from the state where they end.

```quote
In order to allow for dynamic adjustment between model-based and model-free rollouts, we introduce the notion of a branched rollout, in which we begin a rollout from a state under the previous policy's state distribution $d_{\pi_{D}}(s)$ and run $k$ steps according to $\pi$ under the learned model $p_{\theta}$. [...] Formally, we can view this as executing a nonstationary policy which begins a rollout by sampling actions from the previous policy ${\pi_{D}}$. Then, at some specified time, we switch to unrolling the trajectory under the model $p$ and current policy $\pi$ for $k$ steps.
```

> [!notation]
> - $g_0$ — the data-collecting policy: the policy whose transitions form the dataset on which the model is fitted.
> - $g$ — a policy of the MDP.
> - $q_\theta$ — the learned model: $q_\theta(\cdot\mid s,a)$ is the model's distribution over the next state and the reward after taking $a$ at $s$.
> - $s$ — a state of the environment.
> - $a$ — an action available at a state.
> - $\gamma$ — the discount factor.
> - $J_{\mathrm{branch}}(g)$ — the expected discounted return of the branched rollout of policy `g`.

## Remarks

- The source writes the previous policy as `π_D`, its state distribution as `d_π_D(s)`, the current policy as `π`, the model as `p_θ` and the rollout length as `k`; this note writes them $g_0$, $g$, $q_\theta$ and $k$.
- The source says the scheme resembles the one in the original Dyna algorithm (Sutton, 1990), which can be viewed as a special case of a length-1 branched rollout (Section 4.2).
- In the practical algorithm [[Model-based policy optimization]], branching replaces few long rollouts from the initial state distribution with many short rollouts starting from states of the replay buffer, sampled uniformly rather than from $g_0$'s state distribution (Section 5, "Model usage").
- The definition is a procedure for generating transitions; [[A branched rollout keeps the model error out of the compounding term of the return bound]] bounds the true return from below by the branched return.