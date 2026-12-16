---
type: assumption
summary: "The teacher direction and all student weights are independent uniform draws on the unit sphere, independent of the Gaussian inputs."
axis: [target, initialization]
source: "[[waber2026symmetry]]"
locator: "Assumption 2"
review: draft
---

The teacher direction $w^\star$ is sampled uniformly on $\mathbb{S}^{d-1}$. For each procedure, every initial weight is an independent uniform draw on $\mathbb{S}^{d-1}$: one weight for the tied student and $s$ weights for each untied or augmented student. The teacher, all initial weights, and the sequence of Gaussian covariates are mutually independent.

```quote
#### Assumption 2 (Random teacher and initialization) .

The teacher direction is sampled according to $w^{\ast}\sim\operatorname{Unif}(\mathbb{S}^{d-1})$. For each learning procedure $\mathsf{k}\in\{\mathsf{T},\mathsf{U},\mathsf{A}\}$, initialize

$$w_{0}^{1,\mathsf{k}},\ldots,w_{0}^{s_{\mathsf{k}},\mathsf{k}}\stackrel{{\scriptstyle\mathrm{i.i.d.}}}{{\sim}}\operatorname{Unif}(\mathbb{S}^{d-1}),$$

where $s_{\mathsf{T}}=1$ and $s_{\mathsf{U}}=s_{\mathsf{A}}=s$. The teacher, all parameter initializations, and the Gaussian covariates $(x_{i})_{i\geq 1}$ are mutually independent.
```

> [!notation]
> - $w^\star$ — the teacher direction.
> - $s$ — the number of weights of an untied or augmented student.
> - $\mathsf{k}$ — a label of one of the three learning procedures.
> - $\mathsf{T}$, $\mathsf{U}$, $\mathsf{A}$ — labels of the tied, untied and augmented procedures.
> - $w_0$ — an initial weight of a procedure; $w_0^{j,\mathsf{k}}$ is the $j$-th initial weight of procedure $\mathsf{k}$.

## Remarks

- The source calls this Assumption 2; the same random teacher and initialization are used in Theorem 3.2 and Theorem 3.7.
