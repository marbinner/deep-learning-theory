---
type: result
summary: "With an invariance test of asymptotic level and power, the estimated union of minimally invariant sets lies among the causal ancestors with probability at least one minus alpha asymptotically."
rigor: proved
kind: theorem
provenance: published
source: "[[mogensen2022ancestry]]"
locator: "Theorem 5.2"
assumes: ["[[Exogenous environments in a faithful acyclic causal model]]", "[[The invariance test has asymptotic level and power for minimally invariant sets]]"]
uses: ["[[Minimally invariant set of predictors]]", "[[Invariant predictor set under environments]]"]
about: ["[[Environments needed to identify an invariant rule]]", "[[Out-of-distribution generalization]]"]
models: []
independent-of: [target, architecture, initialization, objective]
review: draft
---

Under [[Exogenous environments in a faithful acyclic causal model]], let $C = 2^d$, let $\widehat{\mathcal{I}}$ be the collection of predictor subsets whose invariance is not rejected at level $\alpha C^{-1}$, let $\widehat{\mathcal{MI}}$ be the minimally invariant sets among $\widehat{\mathcal{I}}$, and let $\hat S_{\mathrm{AS}}$ be the union of the sets in $\widehat{\mathcal{MI}}$. If the invariance test satisfies [[The invariance test has asymptotic level and power for minimally invariant sets]], then

$$\lim_{n \to \infty} \mathbb{P}\bigl(\hat S_{\mathrm{AS}} \subseteq \mathrm{AN}_y\bigr) \ge \lim_{n \to \infty} \mathbb{P}\bigl(\hat S_{\mathrm{AS}} = S_{\mathrm{AS}}\bigr) \ge 1 - \alpha.$$

```quote
Assume that the decision rule $\phi_{n}$ has pointwise asymptotic level for all minimally invariant sets and pointwise asymptotic power for all $S\subseteq[d]$ such that $S$ is not a superset of a minimally invariant set. Define $C:=2^{d}$ and let $\widehat{\mathcal{I}}\coloneqq\left\{S\subseteq[d]\mid\phi_{n}(S,\alpha C^{-1})=0)\right\}$ be the set of all sets for which the hypothesis of invariance is not rejected and define $\widehat{\mathcal{MI}}\coloneqq\left\{S\in\widehat{\mathcal{I}}\mid\forall S^{\prime}\subsetneq S:S^{\prime}\not\in\widehat{\mathcal{I}}\right\}$ and $\hat{S}_{\AS}\coloneqq\bigcup_{S\in\widehat{\mathcal{MI}}}S.$ It then holds that

$\displaystyle\lim\limits_{n\to\infty}\mathbb{P}(\hat{S}_{\AS}\subseteq\AN_{Y})$ $\displaystyle\geq\lim\limits_{n\to\infty}\mathbb{P}(\hat{S}_{\AS}=S_{\AS})$

$\displaystyle\geq 1-\alpha.$
```

> [!notation]
> - $\alpha$ — the nominal significance level.
> - $C$ — the multiple-testing correction factor, $2^d$.
> - $\mathrm{AN}$ — the causal ancestors of the response $y$; $\mathrm{AN}_y$ is its set of ancestors.
> - $\widehat{\mathcal{I}}$ — the collection of predictor subsets whose invariance hypothesis is not rejected at level $\alpha C^{-1}$.
> - $\widehat{\mathcal{MI}}$ — the minimally invariant sets among $\widehat{\mathcal{I}}$.
> - $\hat S_{\mathrm{AS}}$ — the estimated union of minimally invariant sets.

## Proof

The source proves the statement in Section 5.2. With the multiple-testing correction, the probability that all minimally invariant sets are accepted and all sets that are not supersets of a minimally invariant set are rejected tends to at least $1-\alpha$; on that event the estimated union equals the oracle union, which is contained in the ancestors of the response by Proposition 3.3.

## Remarks

- The result is asymptotic: the sample size tends to infinity and the invariance test must have both asymptotic level and power; the source leaves finite-sample guarantees and convergence rates open (Section 8).
- The guarantee is about being a subset of the causal ancestors, not about recovering a nonlinear predictor or about how many environments suffice.
