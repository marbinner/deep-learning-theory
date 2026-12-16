---
type: result
summary: For a branched rollout of k model steps, the true return minus the branched return is bounded by a policy-shift term that decays in k plus a model-error term linear in k over the effective horizon, with no factor squared in the horizon.
rigor: proved
kind: theorem
provenance: published
source: "[[janner2019when]]"
locator: "Theorem 4.2, Section 4.2, proved as Theorem A.3"
assumes: ["[[Discounted Markov decision process]]", "[[Model error and policy shift bounded in total variation]]", "[[Branched rollout]]"]
independent-of: [architecture, initialization, objective, algorithm, regime]
review: draft
---

Let the environment be a [[Discounted Markov decision process]] with discount factor $\gamma\in(0,1)$ and reward bounded by $r_{\max}$, let $g_0$ be the data-collecting policy, $g$ the current policy and $q_\theta$ a learned model, and suppose [[Model error and policy shift bounded in total variation|the model error and the policy shift are bounded in total variation]]. Let $J_{\mathrm{branch}}(g)$ be the [[Branched rollout|branched return]] of length $k$: the return of the rollout that begins at a state under $g_0$'s state distribution, the branch point chosen with probability proportional to $\gamma^t$, and then runs $k$ steps under $q_\theta$ and $g$. Then

$$J(g) \;\ge\; J_{\mathrm{branch}}(g) - 2\, r_{\max} \left[ \frac{\gamma^{k+1}\, \varepsilon_{\text{shift}}}{(1-\gamma)^2} + \frac{\gamma^{k}+2}{1-\gamma}\, \varepsilon_{\text{shift}} + \frac{k}{1-\gamma}\, \bigl( \varepsilon_{\text{model}} + 2\, \varepsilon_{\text{shift}} \bigr) \right].$$

The model error now enters only through the term $\frac{k}{1-\gamma}\bigl( \varepsilon_{\text{model}} + 2\, \varepsilon_{\text{shift}} \bigr)$, linear in the rollout length $k$ over the effective horizon $1/(1-\gamma)$; the $1/(1-\gamma)^2$ terms that remain multiply the policy shift. The bound holds for every policy, model and data-collecting policy that meet the two total-variation bounds.

```quote
Given returns ${\eta^{\mathrm{branch}}}[\pi]$ from the $k$-branched rollout method, [...] Under such a scheme, the returns can be bounded as follows: Theorem 4.2 . $$\eta[\pi]\geq{\eta^{\mathrm{branch}}}[\pi]-2r_{\mathrm{max}}\left[\frac{\gamma^{k+1}\epsilon_{\pi}}{(1-\gamma)^{2}}+\frac{\gamma^{k}+2}{(1-\gamma)}\epsilon_{\pi}+\frac{k}{1-\gamma}(\epsilon_{m}+2\epsilon_{\pi})\right].$$
```

> [!notation]
> - $J(g)$ — the expected discounted return of policy `g` under the true dynamics.
> - $J_{\mathrm{branch}}(g)$ — the expected discounted return of the branched rollout of length $k$ of policy `g`.
> - $\gamma$ — the discount factor.
> - $r_{\max}$ — the upper bound on the reward function.
> - $\varepsilon_{\text{model}}$ — the model error: the bound on the expected total-variation distance between the true and the model's transition distributions, over the data-collecting policy's states at each timestep.
> - $\varepsilon_{\text{shift}}$ — the policy shift: the bound on the total-variation distance between the current policy and the data-collecting policy.

## Proof

The source proves it in Appendix A as Theorem A.3: it compares the branched return with a reference rollout that runs the data-collecting policy under the model for the $k$ steps after the branch, splits the difference into two terms, and bounds each with its Lemma B.4, the returns bound for a branched rollout, with the model and policy errors set to the bounds before and after the branch.

## Remarks

- The source writes the branched return as `η^branch[π]` and the rollout length as `k`; this note writes them $J_{\mathrm{branch}}(g)$ and $k$, for the reasons given in [[A full model rollout under an imperfect model costs at most the model error over the squared effective horizon]].
- The bound contains two factors that compete in $k$: one exponentially decreasing in $k$ and one scaling linearly with $k$. The source says that the values of the associated constants prevent an actual tradeoff — taken literally, the bound is maximized at $k=0$, corresponding to not using the model at all (Section 4.3).
- [[The bound on a branched rollout is minimized at a positive rollout length when the model error under the current policy is low]] replaces the model error $\varepsilon_{\text{model}}$, measured under the data-collecting policy, with the model error under the current policy, and this change is what makes the optimal $k$ positive.
- The bound bounds the return of the policy in the true environment; it does not measure the error in the first action the branched rollout's policy chooses at the branch state, which is the quantity the page [[Horizon for planning with an imperfect model]] asks about.