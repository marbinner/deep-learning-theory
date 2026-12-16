---
type: result
summary: In nonnegative L1 dictionary learning, a missing feature's direction must lie in a penalty-scaled range of its activation pattern over the datapoints where an atom is inactive to remain stably in the residual.
rigor: proved
kind: proposition
provenance: published
source: "[[dorrell2026optimality]]"
locator: "Section 5, equations (7)-(8)"
assumes: ["[[Nonnegative sparse dictionary learning with an L1 penalty]]"]
independent-of: [data, target, architecture, initialization, algorithm, regime]
review: draft
---

Consider [[Nonnegative sparse dictionary learning with an L1 penalty|nonnegative L1-penalized dictionary learning]] with unit-norm atoms and a bias. The source derives a necessary condition on the reconstruction residual for a dictionary to be locally optimal. Decomposing the residual into singular vectors, for a missing feature with singular direction $u$ and demeaned activation pattern $s$, stability at atom $j$ requires the negative cosine similarity between $u$ and atom $j$ to lie in the convex hull of the pattern values $s^{(i)}/\tau_s$ over the datapoints $i$ on which atom $j$ is inactive, multiplied by the penalty strength $\lambda$, where $\tau_s$ is the mean square of $s$. Consequently, a feature whose pattern varies widely while each dictionary atom is inactive can be stably left in the residual, whereas a range-dependent feature, such as a hierarchical sub-feature that is inactive whenever its parent is inactive, is destabilized and can be forced into its parent's atom regardless of orthogonality.

```quote
Thus, to be stable, the cosine similarity between the missing concept’s direction and ${\bm{w}}_{d}$ must be within the range $\bar{\bm{s}}$ takes while the neuron is inactive scaled by $\frac{\lambda}{\sigma_{s}^{2}}$.
```

> [!notation]
> - $u$ — the unit direction of a missing feature in a singular vector of the reconstruction residual.
> - $s^{(i)}$ — the demeaned activation pattern of the missing feature in datapoint $i$.
> - $\tau_s$ — the mean square of the pattern $s$, $\frac{1}{n}\sum_i s^{(i)2}$.

## Proof

The source derives the residual condition in its Section 5 ("Error Residuals") by applying the general first-order perturbation condition to a perturbation of the codes along a singular vector of the residual, and then specializing the code perturbation to that singular vector; the algebra is in Appendix B.

## Remarks

The source states three consequences: a feature that varies widely while the dictionary is inactive can be stably left in the residual; range-dependence destabilizes the solution; and a softer hierarchy, where a sub-feature activates weakly outside its parent, destabilizes the parent atom only when the two anti-align. The source tests the residual condition on the OpenWebText-trained sparse autoencoder applied to other datasets and finds the clearest violations on code datasets.
