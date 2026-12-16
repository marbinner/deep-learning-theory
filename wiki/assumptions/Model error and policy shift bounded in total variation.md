---
type: assumption
summary: "The learned model's transition distributions are within total variation ε_model of the true ones on average over the data-collecting policy's states, and the current policy is within total variation ε_shift of the data-collecting policy."
axis: target
source: "[[janner2019when]]"
locator: "Section 4.1"
uses: ["[[Discounted Markov decision process]]"]
review: draft
---

Let the environment be a [[Discounted Markov decision process]], $g_0$ the data-collecting policy whose transitions form the dataset on which a learned model $q_\theta$ is fitted, and $g$ the current policy. **The model error and the policy shift are bounded in total variation** when, with $\varepsilon_{\text{model}}$ and $\varepsilon_{\text{shift}}$ non-negative numbers,

$$\max_t\ \mathbb{E}_{s\sim\nu^t_{g_0}}\bigl[ \mathrm{TV}\bigl( P(\cdot\mid s,a) \,\lVert\, q_\theta(\cdot\mid s,a) \bigr) \bigr] \le \varepsilon_{\text{model}} \qquad\text{and}\qquad \sup_s\ \mathrm{TV}\bigl( g(\cdot\mid s) \,\lVert\, g_0(\cdot\mid s) \bigr) \le \varepsilon_{\text{shift}} ,$$

where $\nu^t_{g_0}$ is the distribution of states at step $t$ under the data-collecting policy and $\mathrm{TV}$ is the total-variation distance between two distributions. The first bound is the model error: the transitions the model predicts are within $\varepsilon_{\text{model}}$ of the true ones, on average over the states the data-collecting policy visits at each step. The source states this distance two ways that do not agree: the definition of Section 4.1 measures it over the joint of the next state and the reward, `D_TV(p(s',r|s,a)||p_θ(s',r|s,a))`, while the statement of Theorem A.1 measures it over the next state alone, `D_TV(p(s'|s,a)||p̂(s'|s,a))`. The formula above follows Theorem A.1, the statement the proofs use; the quote below is the definition of Section 4.1. The second bound is the policy shift: the current policy's actions are within $\varepsilon_{\text{shift}}$ of the data-collecting policy's, in every state.

```quote
We denote this generalization error by $\epsilon_{m}=\max_{t}E_{s\sim\pi_{D,t}}[D_{TV}(p(s^{\prime},r|s,a)||p_{\theta}(s^{\prime},r|s,a))]$, which can be estimated in practice by measuring the validation loss of the model on the time-dependent state distribution of the data-collecting policy $\pi_{D}$. For our analysis, we denote distribution shift by the maximum total-variation distance, $\max_{s}D_{TV}(\pi||{\pi_{D}})\leq\epsilon_{\pi}$, of the policy between iterations.
```

> [!notation]
> - $g_0$ — the data-collecting policy: the policy whose transitions form the dataset on which the model is fitted.
> - $q_\theta$ — the learned model: $q_\theta(\cdot\mid s,a)$ is the model's distribution over the next state after taking $a$ at $s$; the source's definition of the model error measures the distance over the next state and the reward jointly.
> - $P$ — the true transition kernel of the MDP.
> - $\nu^t_{g_0}$ — the distribution of states at step $t$ under the data-collecting policy $g_0$.
> - $\mathrm{TV}$ — the total-variation distance between two distributions, a number in $[0,1]$.
> - $\varepsilon_{\text{model}}$ — the model error: the bound on the expected total-variation distance between the true and the model's transition distributions, over the data-collecting policy's states at each timestep.
> - $\varepsilon_{\text{shift}}$ — the policy shift: the bound on the total-variation distance between the current policy and the data-collecting policy.

## Remarks

- The source writes the data-collecting policy as `π_D`, the current policy as `π`, the model as `p_θ`, the true transitions as `p` and the distances as `D_TV`; this note writes them $g_0$, $g$, $q_\theta$, $P$ and $\mathrm{TV}$.
- The two statements of the model error disagree: Section 4.1 defines `ϵ_m` over `p(s',r|s,a)` and `p_θ(s',r|s,a)` jointly, while Theorem A.1 bounds `D_TV(p(s'|s,a)||p̂(s'|s,a))` over the state alone. This note follows Theorem A.1, whose statement the proofs of Theorems A.1–A.3 use.
- The source bounds the model error on states of the data-collecting policy; [[The bound on a branched rollout is minimized at a positive rollout length when the model error under the current policy is low]] instead bounds it on the states of the current policy, which is a different condition.
- The source measures the policy shift in practice by the KL divergence between the policies, related to $\varepsilon_{\text{shift}}$ by Pinsker's inequality (Section 4.1).
- The model error $\varepsilon_{\text{model}}$ bounds how far the model's transitions are from the true ones on the dataset's own states; it says nothing about how the model behaves on states the current policy brings about, which is what the linear extrapolation of Section 4.3 of the source estimates.