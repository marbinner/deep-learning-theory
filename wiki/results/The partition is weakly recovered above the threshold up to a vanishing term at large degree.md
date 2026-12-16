---
type: result
summary: "The partition of the contextual stochastic block model is weakly recovered above the threshold and not below it, up to a term that vanishes as the average degree tends to infinity."
rigor: proved
kind: theorem
provenance: published
source: "[[deshpande2018contextual]]"
locator: "Theorem 4"
models: ["[[Contextual stochastic block model]]"]
assumes: ["[[A two-cluster contextual block model with known strengths]]", "[[A large average degree]]"]
independent-of: [target, architecture, initialization, objective, algorithm]
shows: ["[[Weak recovery of a signal]]"]
review: draft
---

In the [[Contextual stochastic block model (definition)|contextual stochastic block model]] with the [[A two-cluster contextual block model with known strengths|two-cluster model]] and the [[A large average degree|large average degree]], $v$ drawn uniformly from $\{\pm 1\}^n$ and $p, n \to \infty$ with $p/n \to 1/\gamma$, there is a constant $\varepsilon(\psi, \zeta) > 0$ independent of the average degree $\nu$ such that the best estimator $\widehat{v}$ of norm $\sqrt{n}$ satisfies, in probability,

$$\liminf_{n\to\infty} \sup_{\widehat{v}} \frac{|\langle \widehat{v}(A^G, C), v \rangle|}{n} \ge \varepsilon(\psi, \zeta) - o_\nu(1) \qquad \text{if } \psi^2 + \zeta^2/\gamma > 1,$$

$$\limsup_{n\to\infty} \sup_{\widehat{v}} \frac{|\langle \widehat{v}(A^G, C), v \rangle|}{n} = o_\nu(1) \qquad \text{if } \psi^2 + \zeta^2/\gamma < 1,$$

where $o_\nu(1)$ tends to zero as $\nu \to \infty$. The source writes the degree separation as `$\lambda$`, the covariate strength as `$\mu$`, the average degree as `d` and the covariate matrix as `B`; this wiki writes them $\psi$, $\zeta$, $\nu$, $C$ ([[Contextual stochastic block model (definition)]]).

> [!notation]
> - $\varepsilon$ — the correlation with the planted partition that weak recovery guarantees, independent of the average degree.
> - $A^G$ — the adjacency matrix of the observed graph, as in [[A large average degree]].
> - $\psi$ — the normalized degree separation, the planted signal in the graph; the source writes it `$\lambda$`, which this wiki uses for the strength of a penalty.
> - $\gamma$ — the limit of $n/p$: the ratio of the graph's vertices to the covariate dimension; the sources write $p/n \to 1/\gamma$ (deshpande2018contextual) and $n/p \to \gamma$ (lu2020contextual), the same limit.

```quote
Suppose $v$ is uniformly distributed in $\{\pm 1\}^{n}$ and we observe $A^{G},B$ as in (1), (2). Consider the limit $p,n\to\infty$ with $p/n\to 1/\gamma$. Then we have, for some ${\varepsilon}(\lambda,\mu)>0$ independent of $d$,

$\displaystyle\liminf_{n\to\infty}\sup_{\widehat{v}(\,\cdot\,)}\frac{|\langle\widehat{v}(A^{G},B),v\rangle|}{n}$ $\displaystyle\geq{\varepsilon}(\lambda,\mu)-o_{d}(1)$ if $\lambda^{2}+\mu^{2}/\gamma>1$, (6)

$\displaystyle\limsup_{n\to\infty}\sup_{\widehat{v}(\,\cdot\,)}\frac{|\langle\widehat{v}(A^{G},B),v\rangle|}{n}$ $\displaystyle=o_{d}(1)$ if $\lambda^{2}+\mu^{2}/\gamma<1$. (7)

Here the limits hold in probability, the supremum is over estimators $\widehat{v}:(A^{G},B)\mapsto\widehat{v}(A^{G},B)\in\mathbb{R}^{n}$, with $\|\widehat{v}(A^{G},B)\|_{2}=\sqrt{n}$. Here $o_{d}(1)$ indicates a term independent of $n$ which tends to zero as $d\to\infty$.
```

## Proof

In the source, Appendix C. The proof applies the exact threshold of the [[The Gaussian observation model]] ([[The Gaussian observation model has the threshold at the sum of the two signals]], its Theorem 6) to the graph model through the universality Theorem 5: the mutual information of the latent partition and the observable data, and its derivative in the degree separation, converge to those of the Gaussian observation model as $\nu \to \infty$, so the threshold of the graph model follows up to $o_\nu(1)$.

## Remarks

- The threshold is confirmed up to a term that vanishes as the average degree grows; it is not exact at a fixed finite degree. The exact threshold for every fixed $\nu > 1$ is [[The threshold of the contextual model is sharp above average degree one]], from [[lu2020contextual]].
- The theorem is about the existence of an estimator, in the limit of large $n$; it does not say which estimator achieves it or in what time. The source's linearized belief-propagation algorithm (Section 4) is a candidate whose analysis is a prediction.
- The source states the two corner cases, $\psi = 0$ and $\zeta = 0$, as prior results of the stochastic block model and the spiked covariance model and cites them, not as its own (Theorems 1 and 2 of the source).
