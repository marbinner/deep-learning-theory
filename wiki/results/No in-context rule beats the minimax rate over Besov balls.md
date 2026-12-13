---
type: result
summary: In in-context nonparametric regression on Besov balls, no learning and prediction rule — whatever its architecture and pretraining — beats the minimax rate, so the transformer's rate is optimal up to logarithmic factors.
rigor: proved
kind: theorem
provenance: published
source: "[[anato2026softmax]]"
locator: "Proposition 3.3"
assumes: ["[[Target in a Besov ball on the unit interval]]", "[[Inputs on the unit interval with a smooth design density]]", "[[Gaussian label noise]]", "[[Tasks drawn independently from a task distribution with one prompt at test time]]"]
independent-of: [architecture, initialization, objective, algorithm]
uses: []
about: ["[[In-context learning of function classes]]"]
review: draft
---

Let the setting of [[An in-context transformer empirical risk minimizer attains the minimax rate over Besov balls]] hold: the target of each task lies in the Besov ball [[Target in a Besov ball on the unit interval]] with $s > (1/\mathsf{p} - 1/2)_{+}$, the inputs come from a design on $[0,1]$ whose density is twice continuously differentiable and bounded above and below ([[Inputs on the unit interval with a smooth design density]]), the noise is Gaussian with positive standard deviation, and the radii, noise level and design bounds are fixed. Then there are a constant $c > 0$ and $N_0$ such that, for all context lengths $N \ge N_0$ and all numbers $T \ge 0$ of pretraining tasks,

$$\inf_{\hat f} \sup_{\Pi} \overline{R}_{\Pi}(\hat f) \ge c N^{-\frac{2s}{2s+1}},$$

where the infimum is over every learning and prediction rule — every measurable map from the pretraining sample and the test prompt to a prediction, with no architectural restriction — and the supremum is over task distributions $\Pi$ supported on the Besov ball. The bound holds even when $\mathsf{p} \in [1,2)$, so no rule does better than $N^{-2s/(2s+1)}$ up to a constant, and the rate that the in-context transformer attains up to a logarithmic factor is the minimax rate up to that factor, for every context length $N \ge N_0$ and every pretraining budget, including no pretraining at all.

> [!notation]
> - $\Pi$ — the task distribution: the distribution each task's regression function is drawn from; the supremum runs over the task distributions supported on the Besov ball.
> - $\overline{R}_{\Pi}(\hat f)$ — the risk of the rule $\hat f$ under the task distribution $\Pi$: the expected squared error at a fresh query point, over the pretraining sample, the test function and the prompt.
> - $c$ — a positive constant independent of $N$ and $T$; it depends on the Besov indices, the radii, the noise level and the design bounds.

```quote
#### Proposition 3.3 .

Suppose $1\leq p,q\leq\infty$ and $s>(1/p-1/2)_{+}$.
For the fixed positive radii, noise level, and design bounds above, there exist $c>0$ and $N_{0}$ such that, for all $N\geq N_{0}$ and all $T\geq 0$,

$$\inf_{\hat{f}}\sup_{\Pi}\overline{R}_{\Pi}(\hat{f})\geq cN^{-2s/(2s+1)}.$$

(12)
```

## Proof

In the source, Appendix G: a finite family of functions in the Besov ball indexed by sign patterns of scaled bumps, and a two-point argument — neighbouring sign patterns give test laws whose KL divergence is at most $1/8$, so by Pinsker's inequality no rule decodes the signs, and averaging over the coordinates gives the bound — together construct a finitely supported task distribution $\Pi_N$ (Proposition G.2) on which every rule has risk at least $c N^{-2s/(2s+1)}$.

## Remarks

- The proposition is a minimax lower bound over all rules: it says the upper rate of [[An in-context transformer empirical risk minimizer attains the minimax rate over Besov balls]] cannot be improved beyond the logarithmic factor, by any architecture, with or without pretraining, and even when the task distribution is known to the rule.
- The hard task distribution may depend on $N$: the bound is a worst-case benchmark over task distributions, not a lower bound for every fixed $\Pi$, and it says nothing about the pretraining budget — the source states both limits at the end of the proof of Proposition G.2 (Appendix G.2).
- The family at the heart of the proof is supported on the Besov ball for every $T$, so the bound does not weaken with the pretraining budget; the source states it as Proposition G.2 in the appendix.