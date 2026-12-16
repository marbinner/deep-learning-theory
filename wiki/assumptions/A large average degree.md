---
type: assumption
summary: "The average degree of the graph tends to infinity, the regime in which the Gaussian observation model of the contextual stochastic block model describes it."
axis: regime
source: "[[deshpande2018contextual]]"
locator: "Theorem 4 and its statement of $o_d(1)$"
models: ["[[Contextual stochastic block model]]"]
assumes: ["[[A two-cluster contextual block model with known strengths]]"]
implies: ["[[An average degree above one]]"]
review: draft
---

The average degree $\nu$ of the graph of the [[A two-cluster contextual block model with known strengths|two-cluster contextual block model]] tends to infinity, together with the number of nodes and the covariate dimension, in the limit $p, n \to \infty$ with $p/n \to 1/\gamma$. A quantity that tends to zero as $\nu \to \infty$, written $o_\nu(1)$ by the source, is small in this regime; the source writes it `$o_{d}(1)$`, with its `d` for the average degree.

```quote
Here the limits hold in probability, the supremum is over estimators $\widehat{v}:(A^{G},B)\mapsto\widehat{v}(A^{G},B)\in\mathbb{R}^{n}$, with $\|\widehat{v}(A^{G},B)\|_{2}=\sqrt{n}$. Here $o_{d}(1)$ indicates a term independent of n which tends to zero as $d\to\infty$.
```

> [!notation]
> - $\nu$ — the average degree of the graph; the source writes it `d`, which this wiki uses for the input dimension.
> - $\psi$ — the normalized degree separation, the planted signal in the graph; the source writes it `$\lambda$`, which this wiki uses for the strength of a penalty.
> - $\zeta$ — the covariate signal strength, the planted signal in the covariates; the source writes it `$\mu$`.
> - $A^G$ — the adjacency matrix of the observed graph.
> - $C$ — the $p \times n$ matrix of the covariates, one column per node; the source writes it `B`, which this wiki uses for the batch size.
> - $c_i$ — the covariate vector of node $i$; the source writes it `b_i`.
> - $v$ — the planted two-cluster assignment, a vector in $\{\pm 1\}^n$.
> - $u$ — the latent direction shared by the covariates of a cluster.
> - $Z_i$ — the covariate noise of node $i$, with independent standard normal entries.
> - $\gamma$ — the limit of $n/p$: the ratio of the graph's vertices to the covariate dimension; the sources write $p/n \to 1/\gamma$ (deshpande2018contextual) and $n/p \to \gamma$ (lu2020contextual), the same limit.
> - $G$ — the graph on the $n$ nodes.

## Remarks

- The condition restricts the regime: which sizes are large and in what proportion. It says nothing about the data beyond the model it is stated for, which is why it names the two-cluster assumption in `assumes`.
- The source's Theorem 4 is stated at a fixed $\gamma$ and a fixed $\psi$, $\zeta$ pair, with the error term vanishing only as the average degree tends to infinity; the threshold is confirmed up to that term, not exactly.
- The sparse regime $\nu$ of order one is outside this condition; the sharp threshold there is proved in [[lu2020contextual]] for $\nu > 1$, the condition [[An average degree above one]], which this condition implies: every large degree is above one, but not every degree above one is large.
