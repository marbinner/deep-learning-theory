---
type: result
summary: "A simultaneous confidence band from the prompt-level multiplier bootstrap certifies a pass at k crossover when it excludes zero with opposite signs at an early and a later budget, and bounds the first-loss budget."
rigor: proved
kind: proposition
provenance: published
source: "[[yang2026when]]"
locator: "Section 2, Proposition 1"
assumes: ["[[Paired independent generations on independently drawn prompts]]", "[[Asymptotically many prompts at fixed sampling budgets]]", "[[Pass-fail problems]]"]
uses: ["[[Prompt-level multiplier bootstrap tests a pass at k dominance loss]]"]
independent-of: [architecture, initialization, objective, algorithm]
about: ["[[Discovery versus reweighting of solutions]]"]
review: draft
---

In the setting of [[Prompt-level multiplier bootstrap tests a pass at k dominance loss]], let $\hat c_{1-\alpha}$ be the conditional $(1-\alpha)$ quantile of $\max_{1\leq k\leq J}|Z_M^{\mathrm b}(k)|/\hat s(k)$, and form the level-$(1-\alpha)$ simultaneous confidence band

$$\bigl[\xi(k),\omega(k)\bigr]=\bigl[\hat D(k)-\hat c_{1-\alpha}\hat\sigma(k),\;\hat D(k)+\hat c_{1-\alpha}\hat\sigma(k)\bigr],\qquad k=1,\dots,J.$$

On the coverage event $\{\xi(k)\leq D(k)\leq \omega(k)\text{ for all }k\leq J\}$, which holds with asymptotic probability at least $1-\alpha$ as the number of prompts grows: (i) if there are budgets $j<\ell$ with $\xi(j)>0$ and $\omega(\ell)<0$, then $D(k)$ has at least one positive-to-negative sign change in $[j,\ell]$; and (ii) the first sampling budget $\kappa=\inf\{k\geq 1:D(k)<0\}$ (with $\inf\varnothing=\infty$) at which the RL model falls behind the base model satisfies $\kappa\in[\underline{\kappa},\overline{\kappa}]$, where $\underline{\kappa}=1+\max\{j\geq 0:\xi(r)>0\text{ for all }1\leq r\leq j\}$ (with $\underline{\kappa}=1$ if $\xi(1)\leq 0$) and $\overline{\kappa}=\min\{j\geq 1:\omega(j)<0\}$ (with $\overline{\kappa}=\infty$ if $\omega(j)\geq 0$ for all $j\leq J$).

```quote
Let $\hat{c}_{1-\alpha}$ be the conditional $(1-\alpha)$-quantile of $\max_{1\leq k\leq K}|Z_{m}^{*}(k)|/\hat{s}(k)$, and form the level-$(1-\alpha)$ simultaneous confidence band $$\big[L(k),\,U(k)\big]=\big[\hat{D}(k)-\hat{c}_{1-\alpha}\hat{\sigma}(k),\;\hat{D}(k)+\hat{c}_{1-\alpha}\hat{\sigma}(k)\big],\qquad k=1,\dots,K.$$ On the coverage event $\{L(k)\leq D(k)\leq U(k)\ \text{for all }k\leq K\}$, which holds with asymptotic probability at least $1-\alpha$ as $m\to\infty$: [...] Crossing certification: If there exist budgets $j<\ell$ such that $L(j)>0$ and $U(\ell)<0$, then the population curve $D(k)$ has at least one positive-to-negative sign change in $[j,\ell]$. [...] First-loss budget interval: The first sampling budget at which the RL model falls behind the base model, $\kappa=\inf\{k\geq 1:D(k)<0\}$ (with $\inf\varnothing=\infty$), is bounded by $\kappa\in[\underline{\kappa},\overline{\kappa}]$, where $$\underline{\kappa}=1+\max\big\{j\geq 0:L(r)>0\ \text{for all }1\leq r\leq j\big\},\qquad\overline{\kappa}=\min\big\{j\geq 1:U(j)<0\big\},$$ under the boundary conventions that $\underline{\kappa}=1$ whenever $L(1)\leq 0$ (the condition at $j=0$ being vacuous) and $\overline{\kappa}=\infty$ whenever $U(j)\geq 0$ for all $j\leq K$.
```

> [!notation]
> - $\hat c_{1-\alpha}$ — the conditional $(1-\alpha)$ quantile of the maximum absolute studentized bootstrap process.
> - $\xi(k)$ — the lower end of the simultaneous confidence band for $D(k)$.
> - $\omega(k)$ — the upper end of the simultaneous confidence band for $D(k)$.
> - $r$ — an index of a sampling budget.
> - $\kappa$ — the first sampling budget at which $D(k)<0$, with interval bounds $\underline{\kappa}$ and $\overline{\kappa}$.

## Proof

In the source, Appendix A proves the simultaneous coverage and the two consequences of Proposition 1.

## Remarks

- Certifying a crossover requires both an early gain and a later loss in the simultaneous band, which is stronger than a pointwise visual crossing or the one-sided dominance rejection (Section 2).
- The source reports that the interval is about the population curve within the measured window $k\leq J$; it does not establish behavior at budgets beyond $J$ (Section 2).
