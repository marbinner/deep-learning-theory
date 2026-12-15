---
type: assumption
summary: Off-diagonal input correlations are a common average plus a small matrix perturbation, and off-diagonal target correlations are all one common value.
axis: [data, target]
source: "[[li2025optimal]]"
locator: "Section 4.1, Eq. (10)"
review: draft
---

The input correlation matrix $C$ has ones on the diagonal and off-diagonal entries $\bar\rho + \Delta_{\mu\nu}$, where $\bar\rho$ is the same for every pair and $|\Delta_{\mu\nu}| < \delta_m$ for a fixed positive constant $\delta_m$. The target correlation matrix has ones on the diagonal and the same value $\rho_0$ at every off-diagonal entry.

```quote
We parameterize the input correlation matrix by a combination of a constant factor and a small perturbation. [...] Here, we set the constant factor $m$ to be the same across all tasks for the analytical tractability of the matrix inversion, and perturbation $\delta M$ is constrained to the ones that keep $C^{in}$ to a correlation matrix. Similarly, we restricted the target output correlation matrix to be $C^{out}_{\mu\nu}=\rho_{o}$ for all non-diagonal components.
```

> [!notation]
> - $C$ — a matrix of correlations between tasks.
> - $\bar\rho$ — the common off-diagonal task correlation around which the input correlation matrix is perturbed; the source writes it `m`.
> - $\Delta_{\mu\nu}$ — the perturbation of the input correlation between tasks $\mu$ and $\nu$; the source writes it `\delta M_{\mu\nu}`.
> - $\delta_m$ — a positive constant bounding the absolute value of every entry of the perturbation.
> - $\rho_0$ — the common off-diagonal correlation of the target outputs; the source writes it `\rho_o`.
> - $\mu$ — the index of a task.
> - $\nu$ — the index of a second task.

## Remarks

- The source writes the common off-diagonal input correlation as `m` and the perturbation as `\delta M`; this note writes them $\bar\rho$ and $\Delta$, because the wiki's $m$ is a width.
- The perturbation is constrained to keep the matrix a correlation matrix (positive semidefinite with unit diagonal).
