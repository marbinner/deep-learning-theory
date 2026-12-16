---
type: result
summary: With the model error measured under the current policy and estimated by linear extrapolation in the policy shift, the bound on a branched rollout is minimized at a rollout length k* greater than zero whenever that error is low enough.
rigor: proved
kind: theorem
provenance: published
source: "[[janner2019when]]"
locator: "Theorem 4.3, Section 4.3, proved as Theorem A.2"
assumes: ["[[Discounted Markov decision process]]", "[[Branched rollout]]", "[[Model error under the current policy bounded in total variation]]"]
independent-of: [architecture, initialization, objective, algorithm, regime]
review: draft
---

Let the environment be a [[Discounted Markov decision process]] with discount factor $\gamma\in(0,1)$ and reward bounded by $r_{\max}$, let $g$ be the current policy, $g_0$ the data-collecting policy and $q_\theta$ a learned model, and suppose [[Model error under the current policy bounded in total variation|the model error under the current policy is bounded in total variation]] by $\varepsilon_{\text{model}}^{\prime}$. Let $J_{\mathrm{branch}}(g)$ be the [[Branched rollout|branched return]] of length $k$. Then

$$J(g) \;\ge\; J_{\mathrm{branch}}(g) - 2\, r_{\max} \left[ \frac{\gamma^{k+1}\, \varepsilon_{\text{shift}}}{(1-\gamma)^2} + \frac{\gamma^{k}\, \varepsilon_{\text{shift}}}{1-\gamma} + \frac{k}{1-\gamma}\, \varepsilon_{\text{model}}^{\prime} \right].$$

The bracket is a function of the rollout length $k$ alone once the two errors are fixed — this note's reading of the arithmetic of equation (3), which the source does not decompose: the first two terms decrease in $k$ and the last grows with it. The source states that its minimizer satisfies

$$k^\star = \arg\min_{k \in \mathbb{N}} \left[ \frac{\gamma^{k+1}\, \varepsilon_{\text{shift}}}{(1-\gamma)^2} + \frac{\gamma^{k}\, \varepsilon_{\text{shift}}}{1-\gamma} + \frac{k}{1-\gamma}\, \varepsilon_{\text{model}}^{\prime} \right] > 0$$

for sufficiently low $\varepsilon_{\text{model}}^{\prime}$: with the model error measured under the current policy, the bound is minimized at a rollout length that uses the model, where [[A branched rollout keeps the model error out of the compounding term of the return bound]] — with the model error measured under the data-collecting policy — is minimized at $k = 0$. The source's own bound on $\varepsilon_{\text{model}}^{\prime}$ is the one it prints with the theorem, on the states of the data-collecting policy; the reading that makes the argument work replaces it with the error under the current policy, which the source estimates by a linear extrapolation in $\varepsilon_{\text{shift}}$ whose slope is measured empirically (Section 4.3, Figure 1).

```quote
Under the $k$-branched rollout method, using model error under the updated policy $\epsilon_{m^{\prime}}\geq\max_{t}E_{s\sim\pi_{D,t}}[D_{TV}(p(s^{\prime}|s,a)||\hat{p}(s^{\prime}|s,a))]$, we have $$\eta[\pi]\geq{\eta^{\mathrm{branch}}}[\pi]-2r_{\mathrm{max}}\left[\frac{\gamma^{k+1}\epsilon_{\pi}}{(1-\gamma)^{2}}+\frac{\gamma^{k}\epsilon_{\pi}}{(1-\gamma)}+\frac{k}{1-\gamma}(\epsilon_{m^{\prime}})\right].$$ [...] While this bound appears similar to Theorem 4.2, the important difference is that this version actually motivates model usage. More specifically, $k^{*}=\underset{k}{\textrm{argmin}}\left[\frac{\gamma^{k+1}\epsilon_{\pi}}{(1-\gamma)^{2}}+\frac{\gamma^{k}\epsilon_{\pi}}{(1-\gamma)}+\frac{k}{1-\gamma}(\epsilon_{m^{\prime}})\right]>0$ for sufficiently low $\epsilon_{m^{\prime}}$.
```

> [!notation]
> - $J(g)$ — the expected discounted return of policy `g` under the true dynamics.
> - $J_{\mathrm{branch}}(g)$ — the expected discounted return of the branched rollout of length $k$ of policy `g`.
> - $\gamma$ — the discount factor.
> - $r_{\max}$ — the upper bound on the reward function.
> - $\varepsilon_{\text{shift}}$ — the policy shift: the bound on the total-variation distance between the current policy and the data-collecting policy.
> - $\varepsilon_{\text{model}}^{\prime}$ — the model error under the current policy: the bound on the expected total-variation distance between the true and the model's transition distributions, over the states the current policy visits; the source writes it `ϵ_m'`.
> - $k^\star$ — the rollout length that minimizes the bracket of the bound.

## Proof

The source proves it in Appendix A as Theorem A.2: it compares the branched return with a reference rollout that runs the data-collecting policy under the true dynamics until the branch and the current policy under the true dynamics for the $k$ steps after it, splits the difference into a term for the policy shift before the branch and a term for the model error after it, and bounds each with its Lemma B.4.

## Remarks

- The source writes the model error under the updated policy as `ϵ_m'` and bounds it, in the statement of Theorem 4.3, by an expectation over the states of the data-collecting policy `π_D`; the bound of Theorem A.2 in the appendix bounds it over the states of the current policy `π`. The text between the two theorems says that supervised learning controls the error under the dataset of the previous policy and that the error under the current policy is what the linear extrapolation estimates (Section 4.3), so the statement above reads the condition as the appendix proves it and says so.
- The positivity of $k^\star$ is a statement about the bound, not about the algorithm: the source says the insight "does not immediately suggest an algorithm design by itself" (Section 4.3). The algorithm it builds on it, [[Model-based policy optimization]], fixes the rollout length by hand rather than minimizing the bound.
- The linear extrapolation $\hat\varepsilon_{\text{model}}^{\prime}(\varepsilon_{\text{shift}}) \approx \varepsilon_{\text{model}} + \varepsilon_{\text{shift}}\, \mathrm{d}\varepsilon_{\text{model}}^{\prime}/\mathrm{d}\varepsilon_{\text{shift}}$ is measured, not proved: Figure 1 of the source plots the local change of the model error in the policy divergence for models trained on different amounts of data, and the slope it reads off is a number fitted to those experiments.
- The bound bounds the return of the policy; the rollout length it minimizes is the length that minimizes the bound on the return, not the length that minimizes the error in the first action chosen, which is the quantity the page [[Horizon for planning with an imperfect model]] asks about.