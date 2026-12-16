---
type: assumption
summary: "The learned model's transition distributions are within total variation ε_model' of the true ones on average over the states the current policy visits at each step."
axis: target
source: "[[janner2019when]]"
locator: "Theorem 4.3; Theorem A.2"
uses: ["[[Discounted Markov decision process]]"]
review: draft
---

Let the environment be a [[Discounted Markov decision process]], $g_0$ the data-collecting policy whose transitions form the dataset on which a learned model $q_\theta$ is fitted, and $g$ the current policy. **The model error under the current policy is bounded in total variation** when, with $\varepsilon_{\text{model}}^{\prime}$ a non-negative number,

$$\max_t\ \mathbb{E}_{s\sim\nu^t_{g}}\bigl[ \mathrm{TV}\bigl( P(\cdot\mid s,a) \,\lVert\, q_\theta(\cdot\mid s,a) \bigr) \bigr] \le \varepsilon_{\text{model}}^{\prime} ,$$

where $\nu^t_{g}$ is the distribution of states at step $t$ under the current policy and $\mathrm{TV}$ is the total-variation distance between two distributions. The condition is [[Model error and policy shift bounded in total variation|the bound on the model error]] with the states of the current policy in place of those of the data-collecting policy: it says how far the model's transitions are from the true ones on the states the policy being evaluated brings about, which supervised learning on the data-collecting policy's data does not control directly.

```quote
Let the expected total variation between two the learned model is bounded at each timestep under the expectation of $\pi$ by $\max_{t}E_{s\sim{\pi_{t}}}[D_{TV}(p(s^{\prime}|s,a)||\hat{p}(s^{\prime}|s,a))]\leq\epsilon_{m^{\prime}}$, and the policy divergences are bounded as $\max_{s}D_{TV}({\pi_{D}}(a|s)||\pi(a|s))\leq\epsilon_{\pi}$.
```

> [!notation]
> - $g_0$ — the data-collecting policy: the policy whose transitions form the dataset on which the model is fitted.
> - $q_\theta$ — the learned model: $q_\theta(\cdot\mid s,a)$ is the model's distribution over the next state and the reward after taking $a$ at $s$.
> - $P$ — the true transition kernel of the MDP.
> - $\nu^t_{g}$ — the distribution of states at step $t$ under the current policy $g$.
> - $\mathrm{TV}$ — the total-variation distance between two distributions, a number in $[0,1]$.
> - $\varepsilon_{\text{model}}^{\prime}$ — the model error under the current policy: the bound on the expected total-variation distance between the true and the model's transition distributions, over the current policy's states at each timestep.

## Remarks

- The source writes the current policy as `π`, the data-collecting policy as `π_D`, the model as `p_θ`, the true transitions as `p` and the distance as `D_TV`; this note writes them $g$, $g_0$, $q_\theta$, $P$ and $\mathrm{TV}$.
- The statement of Theorem 4.3 in the main text writes the same quantity with the expectation over the states of the data-collecting policy, `π_D`; the statement of Theorem A.2 in the appendix, which is the one the proof proves, has it over the states of the current policy, `π_t`. [[The bound on a branched rollout is minimized at a positive rollout length when the model error under the current policy is low]] says which reading it uses and why.
- The source estimates $\varepsilon_{\text{model}}^{\prime}$ in practice by measuring the model's loss on the intermediate policies during policy optimization and extrapolating it linearly in the policy divergence (Section 4.3, Figure 1); the estimate is empirical, and this condition assumes only that the true error is bounded.
- The condition restricts the target — how the labels of the model's training data arise, relative to the policy being evaluated — and not the data: the dataset is still the data-collecting policy's.