---
type: result
summary: For a small perturbation of a constant task correlation matrix, the final error of the linear teacher-student model is a position-weighted sum over pairwise task correlations plus a quadratic remainder.
rigor: proved
kind: theorem
provenance: published
source: "[[li2025optimal]]"
locator: "Theorem 4.1, Section 4.1"
about: ["[[Dependence on task order]]"]
assumes: ["[[Correlated Gaussian latent-factor tasks]]", "[[Small perturbation of a constant task correlation matrix]]", "[[Linear network from inputs to outputs]]", "[[Expected squared error on each task]]", "[[Each task is learned sequentially by gradient descent to convergence]]", "[[Zero initialization]]", "[[Latent dimension much smaller than input dimension]]"]
review: draft
---

Under the [[Small perturbation of a constant task correlation matrix|small-perturbation condition]] on the task correlation matrices of the [[Correlated Gaussian latent-factor tasks|latent-factor task model]], with a [[Linear network from inputs to outputs|linear network]] trained by [[Each task is learned sequentially by gradient descent to convergence|gradient descent to convergence]] from [[Zero initialization|zero initialization]] under [[Expected squared error on each task|expected squared error]] in the [[Latent dimension much smaller than input dimension|limit where the latent dimension is much smaller than the input dimension]], the final error is

$$\bar\varepsilon_f = \bar\varepsilon_f(\bar\rho, \rho_0) + \sum_{\mu < \nu} G_{\mu\nu} \Delta_{\mu\nu} + O(\delta_m^2),$$

where $\bar\varepsilon_f(\bar\rho, \rho_0)$ is the error without perturbation, $\Delta_{\mu\nu}$ is the perturbation of the correlation between tasks $\mu$ and $\nu$, and each coefficient $G_{\mu\nu}$ depends on the common correlations $\bar\rho$ and $\rho_0$, on the number of tasks, and on the positions $\mu$ and $\nu$ of the two tasks in the sequence. To first order the order dependence is therefore a sum over task pairs; the statement does not say how large the remainder is beyond its order in $\delta_m$.

```quote
Let us suppose that all elements of matrix $\delta M$ satisfies, $|\delta M_{\mu\nu}|<\delta_{m}$, where $\delta_{m}$ is a positive constant.
Then, the final error is written as below: [...] where $\bar{\epsilon}_{f}[m,\rho_{o}]$ is the error in the absence of perturbation, and $G_{\mu\nu}$ is a function of $m$, $\rho_{o}$, and $P$ (see Eqs. 57 in Appendix). [...] Note that, $P\times P$ matrix $G$ specifies the contribution of $(\mu,\nu)$-th task similarity to the final error. [...] Fig. 3a describes an example of $G_{\mu\nu}$ (here $P=7$ and $m=0.3$). In this case, $G_{12}$ is positive while $G_{17}$ is negative, meaning that if you increase the similarity between the first and the second tasks while keeping the rest the same, the total error $\bar{\epsilon}_{f}$ goes up, but if you increase the similarity between the first and the last tasks, the error instead decreases.
```

> [!notation]
> - $G_{\mu\nu}$ — the coefficient of the pairwise contribution of tasks $\mu$ and $\nu$ to the perturbed final error.

## Proof

The proof is in Appendix B.2 of the source. It expands the inverse of the correlation matrix in the nonlinear triangle of the perturbation to first order, substitutes the resulting terms into the squared Frobenius norm of Theorem 3.1, and collects the coefficient of each $\Delta_{\mu\nu}$.

## Remarks

- The source writes the perturbation as `\delta M_{\mu\nu}`, the common input correlation as `m`, the common target correlation as `\rho_o`, and the task count as `P`; this note writes them $\Delta_{\mu\nu}$, $\bar\rho$, $\rho_0$ and $P$.
- The positive coefficient of an early adjacent pair and the negative coefficient of an early-late pair are the source's example for $P=7$ and $\bar\rho=0.3$ with all off-diagonal target correlations equal to one (Section 4.1, Figure 3a).
- The decomposition is exact only to the stated order; the source does not bound the quadratic term beyond $O(\delta_m^2)$.
