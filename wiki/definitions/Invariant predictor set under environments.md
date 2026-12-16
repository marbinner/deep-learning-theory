---
type: definition
kind: property
summary: "A subset of predictors is invariant when the label is independent of the environment given that subset; its intersection over all invariant subsets is the oracle output of invariant causal prediction."
source: "[[mogensen2022ancestry]]"
locator: "Section 2.2"
review: draft
---

For predictors $z = (z_1, \dots, z_d)$ and an environment variable $E$, a subset $A \subseteq \{1, \dots, d\}$ is **invariant** when the label $y$ is conditionally independent of $E$ given the predictors $z_A$:

$$y \perp E \mid z_A.$$

The collection of all invariant subsets is written $\mathcal{I}$. The oracle output of invariant causal prediction is

$$S_{\mathrm{ICP}} = \bigcap_{A \in \mathcal{I}} A,$$

with $S_{\mathrm{ICP}} = \emptyset$ when no subset is invariant.

```quote
A subset of predictors $S\subseteq[d]$ is invariant if $Y\mbox{\({}\perp\mkern-11.0mu\perp{}\)}E\mid S$, and we define $\mathcal{I}\coloneqq\{S\subseteq[d]\mid S\text{ invariant}\}$ to be the set of all invariant sets.
[...]
Peters et al. (2016) define the oracle output

$$S_{\ICP}\coloneqq\bigcap_{S:H_{0,S}^{\mathcal{I}}\,\text{true}}S$$

(1)

(with $S_{\ICP}=\emptyset$ if no sets are invariant)
and prove $S_{\ICP}\subseteq\PA_{Y}$.
```

> [!notation]
> - $z$ — the vector of predictors, with coordinates $z_1, \dots, z_d$; $z_A$ is the subvector indexed by $A$.
> - $A$ — a subset of predictor indices.
> - $E$ — the environment variable.
> - $\mathcal{I}$ — the set of all invariant predictor subsets.
> - $S_{\mathrm{ICP}}$ — the oracle output of invariant causal prediction.

## Remarks

- The source writes the predictors as `X` and the label as `Y`; this note writes $z$ and $y$.
- The source notes that $S_{\mathrm{ICP}}$ is always contained in the causal parents of the label, but may be a strict subset or empty when the environments affect too few variables (Section 2.2).
- This definition is used by the coverage result of [[heinzedeml2018invariant]] and by the ancestry results of [[mogensen2022ancestry]].
