---
type: result
summary: In a linear teacher-student model with latent-factor tasks, the final error depends on the task order through the strictly upper-triangular part of the input correlation matrix.
rigor: proved
kind: theorem
provenance: published
source: "[[li2025optimal]]"
locator: "Theorem 3.1, Section 3.2"
about: ["[[Dependence on task order]]"]
assumes: ["[[Correlated Gaussian latent-factor tasks]]", "[[Linear network from inputs to outputs]]", "[[Expected squared error on each task]]", "[[Each task is learned sequentially by gradient descent to convergence]]", "[[Zero initialization]]", "[[Latent dimension much smaller than input dimension]]"]
review: draft
---

In the [[Correlated Gaussian latent-factor tasks|latent-factor task model]], with a [[Linear network from inputs to outputs|linear network]] trained on each task in turn by gradient descent to its least-squares solution from [[Zero initialization|zero initialization]], with the loss of [[Expected squared error on each task|expected squared error]] and in the [[Latent dimension much smaller than input dimension|limit where the latent dimension is much smaller than the input dimension]], the average final error is

$$\bar\varepsilon_f = \left\lVert (C')^{1/2}\left(I - (I+T)^{-1} C\right) \right\rVert_{\mathrm{F}}^2 ,$$

where $C$ is the input correlation matrix, $C'$ is the target correlation matrix, and $T$ is the strictly upper-triangular part of $C$. Because the expression uses $T$ rather than the whole matrix in a permutation-invariant way, permuting the order of the tasks changes $\bar\varepsilon_f$.

> [!notation]
> - $T$ — the strictly upper-triangular part of the input correlation matrix $C$.
> - $\mathrm{F}$ — the label of the Frobenius norm in $\lVert \cdot \rVert_{\mathrm{F}}$.

```quote
At $\tfrac{N_s}{N_x}\to 0$ limit, the final error asymptotically satisfies [...] where $C^{in,U}$ is the strictly upper-triangle matrix generated from the input correlation matrix $C^{in}$ (see eq. 34).

Importantly, the dependence on the upper-triangular components in Eq. 3.1 implies that $\bar{\epsilon}_{f}$ is not permutation-invariance, and thus depends on the task-order.
```

## Proof

The proof is in Appendix A.3 of the source. The source obtains the weight after the last task by iterating the per-task least-squares update, then takes the expectation over the random correlated mixing matrices and the limit in which the latent dimension is much smaller than the input dimension; the resulting expression involves the inverse of an upper-triangular matrix and hence the upper-triangular part of the input correlation matrix.

## Remarks

- The source writes the input and target correlations as `C^{in}` and `C^{out}`, the upper-triangular part as `C^{in,U}`, and the final error as `\bar{\epsilon}_f`; this note uses $C$, $C'$, $T$ and $\bar\varepsilon_f$.
- The statement is an equality for the average over random mixing matrices, not for a single draw of the tasks.
- The source notes in Appendix B.1 that the unperturbed error at the constant off-diagonal correlations is permutation invariant by construction, so the task-order dependence stems from the perturbation-dependent terms.
