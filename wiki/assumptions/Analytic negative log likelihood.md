---
type: assumption
aliases: [Analytic loss surface]
summary: The negative log likelihood of the model is an analytic function of the parameters in an open set that contains a compact parameter space with nonempty interior.
axis: objective
source: "[[watanabe2022recent]]"
locator: "Section 3"
review: draft
---

The parameter space is a compact subset of $\mathbb{R}^p$ whose interior is not empty, and the negative log likelihood of the model, the loss that the model assigns to an example at the parameter $\theta$, is an analytic function of $\theta$ in some open set that contains the parameter space. Analyticity is what lets the singularities of the set of parameters at which the loss is smallest be resolved, and compactness is what keeps the number of local coordinates in that resolution finite ([[watanabe2022recent]], Sections 3 and 4.2).

```quote
For simplicity, we assume $\Theta\subset\mathbb{R}^{d}$ is a compact set whose
open kernel is not empty and $L(\theta)$ is an analytic function of $\theta$ in some open set
which contains $\Theta$.
```

## Remarks

- The source writes the parameter space as `\Theta` and the loss as `L(\theta)`; here the space is the set of $\theta \in \mathbb{R}^p$ that the model uses, and the loss is named in words, because $L$ is the depth in this wiki's notation.
- The source states this once, at the start of its account of the algebraic foundation, and the results that follow do not repeat it. That is why this note exists: a statement about the free energy of a singular model that left it out would claim more than the source.
- Analyticity fails for a rectified network as a function of its parameters in general: the source of the lemma that rectified networks are strictly singular gives a minimal example in which the divergence from the truth is twice differentiable but not three times differentiable ([[murfet2023deep]], Appendix A.1, Example 4). It reports that the theory is used for such networks nonetheless, and that the estimates for a rectified network agree with those for a smooth activation that approaches it ([[murfet2023deep]], Section 6).
