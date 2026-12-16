---
type: assumption
summary: "The number of prompts tends to infinity while the largest sampling budget stays fixed."
axis: regime
source: "[[yang2026when]]"
locator: "Section 2, Theorem 1"
review: draft
---

The prompts are independent and identically distributed, the variance of the paired pass@k difference is positive for every $k\leq J$, the number of prompts $M$ tends to infinity, and the largest sampling budget $J$ stays fixed.

```quote
Let prompts $i=1,\dots,m$ be i.i.d. with $s(k)^{2}=\mathrm{Var}\{\psi_{i}(k)\}>0$ for every $k\leq K$ ($K$ fixed), and define the studentized minimum statistic $$\mathcal{T}_{m}=\min_{1\leq k\leq K}\frac{\hat{D}(k)}{\hat{\sigma}(k)}=\min_{1\leq k\leq K}\frac{\sqrt{m}\,\hat{D}(k)}{\hat{s}(k)}.$$ [...] Then the test that rejects the dominance null $H_{0}:D(k)\geq 0\ \text{for all }k\leq K$ when $\mathcal{T}_{m}<\hat{q}_{\alpha}$ satisfies $$\limsup_{m\to\infty}\Pr_{P}\big(\mathcal{T}_{m}<\hat{q}_{\alpha}\big)\leq\alpha$$ for every data-generating law $P$ satisfying $H_{0}$, with asymptotic equality at the all-binding boundary $D(k)=0\ \text{for all }k\leq K$.
```

> [!notation]
> - $M$ — the number of prompts drawn from the population.
> - $J$ — the largest fixed sampling budget.

## Remarks

- The regime is asymptotic in the number of prompts, not in the number of generations per prompt; the source reports that adding prompts raises statistical power more effectively than deeper per-prompt sampling (Section 1 and Section 3).
