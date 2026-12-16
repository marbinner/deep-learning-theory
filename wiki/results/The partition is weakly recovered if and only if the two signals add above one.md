---
type: result
summary: "The planted partition of the contextual stochastic block model can be weakly recovered if and only if the two signals add up above one: the degree separation squared plus the covariate strength squared over the limit of n/p."
rigor: heuristic
provenance: published
source: "[[deshpande2018contextual]]"
locator: "Claim 3"
models: ["[[Contextual stochastic block model]]"]
assumes: ["[[A two-cluster contextual block model with known strengths]]", "[[Proportional asymptotics]]"]
independent-of: [target, architecture, initialization, objective, algorithm]
shows: ["[[Weak recovery of a signal]]"]
review: draft
---

In the [[Contextual stochastic block model (definition)|contextual stochastic block model]], with the [[A two-cluster contextual block model with known strengths|two-cluster model]] and $n, p \to \infty$ with $p/n \to 1/\gamma \in (0, \infty)$, there is an estimator $\widehat{v} \in \{\pm 1\}^n$ whose correlation with the planted partition stays bounded away from zero if and only if

$$\psi^2 + \frac{\zeta^2}{\gamma} > 1.$$

The source derives this by the cavity method of the statistical physics of mean-field models, a non-rigorous derivation; it is a prediction of the threshold, confirmed rigorously only for large average degree ([[The partition is weakly recovered above the threshold up to a vanishing term at large degree]]) and for the Gaussian observation model ([[The Gaussian observation model has the threshold at the sum of the two signals]]). The source writes the degree separation as `$\lambda$`, the covariate strength as `$\mu$` and the limit of $n/p$ as `$\gamma$`; this wiki writes them $\psi$, $\zeta$, $\gamma$ ([[Contextual stochastic block model (definition)]]).

```quote
Given $A^{G},B$ as in Eqs.(1), (2), and assume that $n,p\to\infty$ with $p/n\to 1/\gamma\in(0,\infty)$. Then there exists an estimator $\widehat{v}=\widehat{v}(A^{G},B)\in\{\pm 1\}^{n}$ so that $\liminf|\langle\widehat{v},v\rangle|/n$ is bounded away from $0$ if and only if

$\displaystyle\lambda^{2}+\frac{\mu^{2}}{\gamma}>1\,.$ (5)
```

> [!notation]
> - $\psi$ — the normalized degree separation, the planted signal in the graph; the source writes it `$\lambda$`, which this wiki uses for the strength of a penalty.
> - $\gamma$ — the limit of $n/p$: the ratio of the graph's vertices to the covariate dimension; the sources write $p/n \to 1/\gamma$ (deshpande2018contextual) and $n/p \to \gamma$ (lu2020contextual), the same limit.

## Derivation

The source derives the threshold by the cavity method, a powerful technique from the statistical physics of mean-field models, and outlines the derivation in Section 4; the linearized belief-propagation equations (Eqs. (13)-(16)) have a density evolution whose fixed point is unstable exactly when $\psi^2 + \zeta^2/\gamma > 1$ (Lemma 8), and the source's numerical experiments follow the predicted threshold. The derivation is not a proof: the source itself presents the claim as a prediction and confirms it rigorously in the two corner cases $\psi = 0$ and $\zeta = 0$, which are the thresholds of the stochastic block model and of the spiked covariance model.

## Remarks

- The claim is the interpolation between the two known thresholds: the sparse stochastic block model, distinguishable from an Erdős-Rényi graph of the same average degree if and only if $\psi \ge 1$, with weak recovery if and only if $\psi > 1$ for fixed $\nu > 1$ (Theorem 1 of the source, from prior work), and the spiked covariance threshold $\zeta > \sqrt{\gamma}$ (Theorem 2 of the source, from prior work).
- The claim is an information-theoretic statement: it says when an estimator exists, not which estimator achieves it. The source's linearized belief-propagation algorithm is its candidate, analyzed only through its density evolution.
- The source states the corner cases as prior results and does not prove them here; the rigorous statements of this page for the two signals together are [[The partition is weakly recovered above the threshold up to a vanishing term at large degree]] (large degree) and [[The threshold of the contextual model is sharp above average degree one]] (every $\nu > 1$).
