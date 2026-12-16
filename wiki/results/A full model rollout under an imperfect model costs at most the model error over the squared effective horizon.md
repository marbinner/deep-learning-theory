---
type: result
summary: In a discounted MDP, the true return of a policy minus its return under a learned model is at most a multiple of the model error plus twice the policy shift, over the squared effective horizon.
rigor: proved
kind: theorem
provenance: published
source: "[[janner2019when]]"
locator: "Theorem 4.1, Section 4.1, proved as Theorem A.1"
assumes: ["[[Discounted Markov decision process]]", "[[Model error and policy shift bounded in total variation]]"]
independent-of: [architecture, initialization, objective, algorithm, regime]
review: draft
---

Let the environment be a [[Discounted Markov decision process]] with discount factor $\gamma\in(0,1)$, let $g$ be a policy, $q_\theta$ a learned model of the transition distribution fitted on data collected under a data-collecting policy $g_0$, and suppose [[Model error and policy shift bounded in total variation|the model error and the policy shift are bounded in total variation]]: the expected total-variation distance between the true and the model's transition distributions, averaged over the data-collecting policy's states at each step, is at most $\varepsilon_{\mathrm{m}}$, and the total-variation distance between the current policy and the data-collecting policy is at most $\varepsilon_{\mathrm{shift}}$. Write $J(g)$ for the return of $g$ under the true dynamics and $\hat J(g)$ for its return under $q_\theta$, both as the expected discounted sum of rewards. Then

$$J(g) \;\ge\; \hat J(g) - \left[ \frac{2\gamma\, r_{\max}\,(\varepsilon_{\mathrm{m}} + 2\varepsilon_{\mathrm{shift}})}{(1-\gamma)^2} + \frac{4\, r_{\max}\,\varepsilon_{\mathrm{shift}}}{1-\gamma} \right].$$

The gap between the true and the model return grows at least as the square of the effective horizon $1/(1-\gamma)$: full rollouts under the model let the model errors compound, which is what the $1/(1-\gamma)^2$ term records. The bound holds for every policy, every learned model and every data-collecting policy that meet the two total-variation bounds; it says nothing about how the model was fitted, so it is independent of the architecture, the initialization and the objective.

```quote
Let the expected TV-distance between two transition distributions be bounded at each timestep by $\epsilon_{m}$ and the policy divergence be bounded by $\epsilon_{\pi}$. Then the true returns and model returns of the policy are bounded as: $$\eta[\pi]\geq\hat{\eta}[\pi]-\underbrace{\left[\frac{2\gamma r_{\mathrm{max}}(\epsilon_{m}+2\epsilon_{\pi})}{(1-\gamma)^{2}}+\frac{4r_{\mathrm{max}}\epsilon_{\pi}}{(1-\gamma)}\right]}_{C(\epsilon_{m},\epsilon_{\pi})}$$
```

> [!notation]
> - $g_0$ — the data-collecting policy: the policy whose transitions form the dataset on which the model is fitted.
> - $J(g)$ — the expected discounted return of policy `g` from the initial state distribution, under the true dynamics.
> - $\hat J(g)$ — the expected discounted return of policy `g` from the initial state distribution, under the learned model $q_\theta$.
> - $\gamma$ — the discount factor of the MDP.
> - $r_{\max}$ — the bound the source's proofs apply to the reward; the source uses $r_{\max}$ in the statement of every theorem but never states a boundedness assumption on the reward function.
> - $\varepsilon_{\mathrm{m}}$ — the model error: the bound on the expected total-variation distance between the true and the model's transition distributions, over the data-collecting policy's states at each timestep.
> - $\varepsilon_{\mathrm{shift}}$ — the policy shift: the bound on the total-variation distance between the current policy and the data-collecting policy.

## Proof

The source proves it in Appendix A as Theorem A.1: it adds and subtracts the return of the data-collecting policy under the true dynamics, and bounds each of the two resulting terms by its Lemma B.3, a bound on the total-variation distance of the joint distributions of the two rollouts propagated through a Markov chain.

## Remarks

- The source writes the policy as `π`, the model as `p_θ`, the returns as `η[π]` and `η̂[π]`, the model error as `ϵ_m` and the policy divergence as `ϵ_π`; this note writes the policy $g$ and the returns $J(g)$ and $\hat J(g)$, because $\pi$ is the wiki's circle constant and $\eta$ the wiki's learning rate.
- The source uses $r_{\max}$ in the statement of every theorem and in its proofs but never states a boundedness assumption on the reward function; the note carries $r_{\max}$ as the source does, without claiming a premise it does not state.
- The bound is a lower bound on the true return, so as long as policy optimization under the model improves $\hat J(g)$ by more than the bracketed term, improvement in the true return is guaranteed; the source reads it this way at the end of Section 4.1.
- The term in $\varepsilon_{\mathrm{m}}$ scales as $1/(1-\gamma)^2$, which the source says reflects that the analysis relies on running full rollouts through the model, allowing model errors to compound (Section 4.2); the branched rollout of [[A branched rollout keeps the model error out of the compounding term of the return bound]] removes this term.
- The bound bounds the return; it does not bound the error in the first action the policy chooses, and it gives no choice of rollout length.