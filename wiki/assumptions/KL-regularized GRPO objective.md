---
type: assumption
summary: "ProRL maximizes the clipped GRPO objective minus a KL divergence penalty between the current policy and a reference policy."
axis: objective
source: "[[liu2025prolonged]]"
locator: "Sections 2.1 and 2.3.1"
review: draft
---

ProRL uses Group Relative Policy Optimization (GRPO) as the core RL algorithm, with baseline estimates based on group scores instead of a value model, and adds a KL divergence penalty between the current policy and a reference policy to the GRPO objective.

```quote
We adopt Group Relative Policy Optimization (GRPO) [16] as the core RL algorithm. Compared with Proximal Policy Optimization (PPO) [17], it removes the value model and instead use baseline estimates based on group scores. Formally the GRPO maximizes the following objective: $$\mathcal{L}_{\text{GRPO}}(\theta)=\mathbb{E}_{\tau\sim\pi_{\theta}}\Bigg[\min\Big(r_{\theta}(\tau)A(\tau),\\ \quad\text{clip}(r_{\theta}(\tau),1-\epsilon,1+\epsilon)A(\tau)\Big)\Bigg],$$ [...] Specifically, we incorporate a KL penalty between the current policy $\pi_{\theta}$ and a reference policy $\pi_{ref}$: $$L_{KL-RL}(\theta)=L_{GRPO}(\theta)-\beta D_{KL}(\pi_{\theta}||\pi_{ref}).$$
```

## Remarks

- The paper says the KL penalty serves as a regularizer to prevent the online policy from drifting too far from a stable reference, and periodically resets the reference policy to a recent snapshot ([[liu2025prolonged]], Section 2.3.1).
