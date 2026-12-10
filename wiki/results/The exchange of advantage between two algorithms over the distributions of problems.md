---
type: result
summary: Let the distribution over objective functions vary over all of them. Then an algorithm that performs better than another over a set of distributions performs correspondingly worse over the rest.
rigor: proved
kind: theorem
provenance: published
source: "[[wolpert2020nfl]]"
locator: "Appendix A.2, equations (11) and (12)"
independent-of: [data, target, architecture, initialization, objective, algorithm, regime]
about: ["[[No free lunch theorems]]"]
uses: ["[[Black-box search algorithm]]", "[[Performance measure (search)]]"]
review: draft
---

Let $\mathcal{P}$ be the set of all probability distributions on the objective functions, and let $\mathbb{E}_{\rho}(\Phi \mid m, A)$ denote the expected performance of a [[Black-box search algorithm|search algorithm]] $A$ after $m$ evaluations under the distribution $\rho \in \mathcal{P}$, for a [[Performance measure (search)|performance measure]] $\Phi$. Then averaging over all distributions gives the same expected performance for every algorithm,

$$\int_{\mathcal{P}}\mathrm{d}\rho\; \mathbb{E}_{\rho}(\Phi \mid m, A) = \int_{\mathcal{P}}\mathrm{d}\rho\; \mathbb{E}_{\rho}(\Phi \mid m, B_1),$$

and for any subset $\mathcal{R}$ of $\mathcal{P}$,

$$\int_{\rho\in\mathcal{R}}\mathrm{d}\rho\; \mathbb{E}_{\rho}(\Phi \mid m, A) = \mathrm{const} - \int_{\rho\in\mathcal{P}\setminus\mathcal{R}}\mathrm{d}\rho\; \mathbb{E}_{\rho}(\Phi \mid m, A),$$

where the constant depends on $\Phi$ but not on the algorithms or on $\mathcal{R}$. So if one algorithm performs particularly well over a set $\mathcal{R}$ of distributions, it performs correspondingly poorly over the remaining distributions.

> [!notation]
> - $\mathcal{P}$ — the set of all probability distributions on the objective functions.
> - $\rho$ — a distribution over the objective functions; the source writes `$\pi$` for it and `$\pi(f)$` for the probability it gives to the function $f$.
> - $\Phi$ — the performance measure, a function of the algorithm's run; the source writes `$\Phi$` and `$\mathbb{E}(\Phi\mid f,m,A)$`.
> - $\mathcal{R}$ — a subset of the set of distributions; the source writes `$\Pi$` for it.
> - $\mathrm{const}$ — the constant of the exchange: it depends on the performance measure alone.

```quote
i.e.,
$$\int_{\Omega}d\pi\;{\mathbb{E}}_{\pi}(\Phi\mid m,{\mathscr{A}}) = \int_{\Omega}d\pi\;{\mathbb{E}}_{\pi}(\Phi\mid m,{\mathscr{B}}).$$
[...]
Next, let $\Pi$ be any subset of $\Omega$. Then our result that $\int_{\Omega}d\pi\;{\mathbb{E}}_{\pi}(\Phi\mid m,{\mathscr{A}})$ is independent of ${\mathscr{A}}$ implies
$$\int_{\pi\in\Pi}d\pi\;{\mathbb{E}}_{\pi}(\Phi\mid m,{\mathscr{A}}) = constant-\int_{\pi\in\Omega\setminus\Pi}d\pi\;{\mathbb{E}}_{\pi}(\Phi\mid m,{\mathscr{A}})$$
[...]
where the constant depends on $\Phi$, but is independent of both ${\mathscr{A}}$ and $\Pi$. So if any search algorithm performs particularly well for one set of $P(f)$’s, $\Pi$, it must perform correspondingly poorly on all other $P(f)$’s. This is the NFL theorem for search when $P(f)$’s vary.
```

## Remarks

- The two algorithms are written $A$ and $B_1$; the source writes them `$\mathscr{A}$` and `$\mathscr{B}$`, and $B_1$ stands for its script `B` because $B$ is the batch size in this wiki.
- The derivation rests on two facts: the core identity of the search theorem, that $\sum_f \mathbb{E}(\Phi \mid f, m, A)$ does not depend on $A$, and the symmetry of the average over $\mathcal{P}$, which gives a constant for every $f$. The theorem is the statement that this average identity survives on every subset $\mathcal{R}$ of the distributions, with a constant that does not depend on the algorithm.
- The theorem is the version of the exchange over distributions, which [[wolpert2020nfl]] calls a new NFL theorem: rather than compare the performance of two search algorithms over all functions, it compares them over all distributions, and an algorithm that performs better than another over a given set of distributions must perform correspondingly worse on all the others (lines 201-205). The paper's "primary significance of the NFL theorem for search" is a different statement, the exchange over sets of objective functions: an algorithm that performs particularly well on one set of objective functions must perform correspondingly poorly on all others (lines 164-168).
- The statement is for distributions on the objective functions of a finite search space, the setting of [[Uniform distribution over all functions of a finite search space]]; the chapter does not state it for the continuum.