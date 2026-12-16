---
type: result
summary: On Besov balls, no in-context learning and prediction rule — whatever its architecture and pretraining — beats the minimax rate, so the transformer's rate is optimal up to logarithmic factors.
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

where the infimum is over every learning and prediction rule — every measurable map from the pretraining sample and the test prompt to a prediction, with no architectural restriction — and the supremum is over task distributions $\Pi$ supported on the Besov ball. The bound holds even when $\mathsf{p} \in [1,2)$: no rule, whatever its architecture and whatever its pretraining budget $T$, does better than $N^{-2s/(2s+1)}$ up to a constant. The rate the in-context transformer attains is the minimax rate up to the logarithmic factor under the pretraining budget of [[An in-context transformer empirical risk minimizer attains the minimax rate over Besov balls]] — $T \ge N^{5/2}(\log N)^{5}$ for the rate alone (Corollary 3.2); below it the transformer's guarantee carries the extra pretraining term. Proposition 3.3 states $p$, $q$ and $s$ and "the fixed positive radii, noise level, and design bounds above": the design condition is the Section 2.1 assumption of the source, repeated without its $C^2$ smoothness at the start of Appendix G.2 (the boundedness $0<\mu_{\min}\leq\mu_{X}\leq\mu_{\max}$), and the noise level is the standard deviation of the Gaussian noise, written `$\sigma_\xi$` in the source.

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

In the source, Appendix G.2: the proof takes as given a finitely supported task distribution $\Pi_N$ on sign patterns of scaled bumps in the Besov ball, shows that neighbouring sign patterns give test laws whose KL divergence is at most $1/8$, so by Pinsker's inequality no rule decodes the signs, and that the risk of every rule under $\Pi_N$ is then at least $c N^{-2s/(2s+1)}$ (Proposition G.2, equation (69)), uniformly in $T$ and in the rule.

This is the minimax-to-testing reduction in its finite form: the sign patterns are separated in the Besov class, their data laws are close in total variation, and a rule that decoded every sign would contradict the testing bound.

## Remarks

- The proposition is a minimax lower bound over all rules and every pretraining budget $T$: it says the upper rate of [[An in-context transformer empirical risk minimizer attains the minimax rate over Besov balls]] cannot be improved beyond the logarithmic factor, by any architecture, and even when the task distribution is known to the rule.
- The hard task distribution may depend on $N$: the bound is a worst-case benchmark over task distributions, not a lower bound for every fixed $\Pi$, and it says nothing about the pretraining budget — the source states both limits at the end of the proof of Proposition G.2 (Appendix G.2).
- The family at the heart of the proof is supported on the Besov ball for every $T$, and the lower bound holds uniformly in $T$ and in the estimator; the source states it as Proposition G.2 in the appendix (titled "Minimax benchmark over task distributions"), and says the bound establishes optimality in the context size but does not establish optimality of the sufficient pretraining budget.
- Proposition 3.3 states $p$, $q$ and $s$ and the fixed radii, noise level and design bounds; the design condition is the source's Section 2.1 assumption, $C^2$ density bounded above and below, and the proof of Appendix G.2 repeats only the bounds, without $C^2$ (line 3295).