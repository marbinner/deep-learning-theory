---
type: assumption
summary: The hypothesis class of representations from augmented inputs to R^r contains at least one global minimizer of the population spectral contrastive loss.
axis: architecture
source: "[[haochen2021provable]]"
locator: "Assumption 3.7"
review: draft
---

Let $\mathcal{F}$ be a hypothesis class of functions from augmented views to $\mathbb{R}^r$, and let $\mathcal{S}$ be the [[Population spectral contrastive loss]]. Then $\mathcal{F}$ contains at least one global minimizer of $\mathcal{S}$:

$$\min_{f\in\mathcal{F}}\mathcal{S}(f)=\inf_{f}\mathcal{S}(f).$$

```quote
Let $\mathcal{F}$ be a hypothesis class containing functions from $\mathcal{X}$ to $\mathbb{R}^{k}$. We assume that at least one of the global minima of $\mathcal{L}({f})$ belongs to $\mathcal{F}$.
```

> [!notation]
> - $r$ — the output dimension of a representation; the source writes `k`.
> - $\mathcal{S}$ — the population spectral contrastive loss.

## Remarks

- The assumption is a realizability condition: the source's main population theorem analyses a minimizer that belongs to the class, so the guarantee is about the best representation in the class rather than about an optimization algorithm (Section 3.3 of [[haochen2021provable]]).
- The source relaxes this assumption to approximate realizability in the finite-sample theorem, paying an additional error term (Section 4.1 of the same paper).
