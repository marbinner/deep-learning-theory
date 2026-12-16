---
type: result
summary: "With paired base and post-RL generations on independently drawn prompts, a prompt-level multiplier bootstrap tests whether an RLVR model is worse than its base model at some sampling budget."
rigor: proved
kind: theorem
provenance: published
source: "[[yang2026when]]"
locator: "Section 2, Theorem 1"
assumes: ["[[Paired independent generations on independently drawn prompts]]", "[[Asymptotically many prompts at fixed sampling budgets]]", "[[Pass-fail problems]]"]
independent-of: [architecture, initialization, objective, algorithm]
about: ["[[Discovery versus reweighting of solutions]]"]
review: draft
---

Under [[paired independent generations on independently drawn prompts]] and [[asymptotically many prompts at fixed sampling budgets]], let $M$ prompts have latent base and post-RL success probabilities $u_i$ and $v_i$, and let $\psi_i(k)$ be the paired unbiased difference of the two models' [[coverage of repeated sampling|pass@k]] estimates on prompt $i$, with population mean $D(k)=\mathbb{E}[\psi_i(k)]$. Assume moreover that the variance of $\psi_i(k)$ is positive for every $k\leq J$. Define

$$\hat D(k)=\frac{1}{M}\sum_{i=1}^M\psi_i(k),\qquad \hat s(k)^2=\frac{1}{M-1}\sum_{i=1}^M\bigl(\psi_i(k)-\hat D(k)\bigr)^2,\qquad \hat\sigma(k)=\frac{\hat s(k)}{\sqrt M},$$

and the studentized minimum statistic $\mathcal{T}_M=\min_{1\leq k\leq J}\hat D(k)/\hat\sigma(k)=\min_{1\leq k\leq J}\sqrt M\,\hat D(k)/\hat s(k)$. Let $g_1,\dots,g_M$ be independent standard normal multipliers independent of the data, define $Z_M^{\mathrm b}(k)=\frac{1}{\sqrt M}\sum_{i=1}^M g_i\{\psi_i(k)-\hat D(k)\}$ with one multiplier per prompt shared across all budgets, and let $\mathcal{T}_M^{\mathrm b}=\min_{1\leq k\leq J}Z_M^{\mathrm b}(k)/\hat s(k)$ with conditional lower-$\alpha$ quantile $\hat q_\alpha$ given the data. Rejecting the dominance null $H_0: D(k)\geq 0$ for all $k\leq J$ when $\mathcal{T}_M<\hat q_\alpha$ has asymptotic size at most $\alpha$ for every data-generating law satisfying $H_0$, with asymptotic equality at $D(k)=0$ for all $k\leq J$, and is consistent against every fixed alternative with $\min_{1\leq k\leq J}D(k)<0$.

```quote
Let prompts $i=1,\dots,m$ be i.i.d. with $s(k)^{2}=\mathrm{Var}\{\psi_{i}(k)\}>0$ for every $k\leq K$ ($K$ fixed), and define the studentized minimum statistic $$\mathcal{T}_{m}=\min_{1\leq k\leq K}\frac{\hat{D}(k)}{\hat{\sigma}(k)}=\min_{1\leq k\leq K}\frac{\sqrt{m}\,\hat{D}(k)}{\hat{s}(k)}.$$ For i.i.d. standard normal multipliers $g_{1},\dots,g_{m}$ independent of the data, define the bootstrap process $$Z_{m}^{*}(k)=\frac{1}{\sqrt{m}}\sum_{i=1}^{m}g_{i}\big\{\psi_{i}(k)-\hat{D}(k)\big\}$$ —drawing one multiplier per prompt, shared across all budgets $k=1,\dots,K$—and let $\mathcal{T}_{m}^{*}=\min_{1\leq k\leq K}Z_{m}^{*}(k)/\hat{s}(k)$, with $\hat{q}_{\alpha}$ denoting its conditional lower-$\alpha$ quantile given the data. Then the test that rejects the dominance null $H_{0}:D(k)\geq 0\ \text{for all }k\leq K$ when $\mathcal{T}_{m}<\hat{q}_{\alpha}$ satisfies $$\limsup_{m\to\infty}\Pr_{P}\big(\mathcal{T}_{m}<\hat{q}_{\alpha}\big)\leq\alpha$$ for every data-generating law $P$ satisfying $H_{0}$, with asymptotic equality at the all-binding boundary $D(k)=0\ \text{for all }k\leq K$. Moreover, the test is consistent against any fixed alternative $P$ for which $\min_{1\leq k\leq K}D(k)<0$.
```

> [!notation]
> - $\psi_i(k)$ — the paired unbiased difference between the post-RL and base pass@k estimates on prompt $i$, $\psi_i(k)=\bigl(1-\binom{N_i'-\delta_i}{k}/\binom{N_i'}{k}\bigr)-\bigl(1-\binom{N_i-\gamma_i}{k}/\binom{N_i}{k}\bigr)$.
> - $D(k)$ — the population paired difference curve, $\mathbb{E}[\psi_i(k)]$.
> - $\hat D(k)$ — the sample mean of $\psi_i(k)$ over the $M$ prompts.
> - $\hat s(k)$ — the sample standard deviation of $\psi_i(k)$ over the $M$ prompts.
> - $\hat\sigma(k)$ — the prompt-level standard error of $\hat D(k)$, $\hat s(k)/\sqrt M$.
> - $J$ — the largest fixed sampling budget.
> - $\mathcal{T}$ — the studentized minimum statistic $\mathcal{T}_M$ of the dominance test and its bootstrap counterpart $\mathcal{T}_M^{\mathrm b}$.
> - $g_i$ — the standard normal multiplier drawn for prompt $i$.
> - $Z_M^{\mathrm b}(k)$ — the multiplier bootstrap process of the paired difference curve.
> - $\alpha$ — the nominal level of the one-sided test.
> - $\hat q_\alpha$ — the conditional lower $\alpha$ quantile of $\mathcal{T}_M^{\mathrm b}$ given the data.

## Proof

In the source, Appendix A proves the asymptotic size and consistency of the prompt-level multiplier bootstrap.

## Remarks

- The null $H_0$ says the RL model is not worse anywhere in $k\leq J$; rejecting it establishes a loss at some budget, not by itself a crossover, because a model worse everywhere also rejects it (Section 2).
- The source reports adjacent budgets $k$ and $k+1$ reuse the same generations and are nearly collinear, so one multiplier per prompt shared across budgets preserves the across-$k$ covariance structure (Section 2).
- The source writes the number of prompts as `m` and the base and post-RL success probabilities as `p_i` and `q_i`; this note uses $M$, $u_i$ and $v_i$ because $m$ is the wiki's width, $n$ is the training sample size, $p$ is the parameter count and $q$ is a reference distribution in this wiki's reach.
