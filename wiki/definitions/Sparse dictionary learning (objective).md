---
type: definition
kind: quantity
summary: "The training objective of sparse dictionary learning: the average over signals of the least-squares error of the best sparse combination, plus an ℓ1 penalty on the coefficients, minimized over dictionaries with unit-norm atoms."
source: "[[gribonval2015sparse]]"
locator: "Section II-A, Definition 1 and equations (1)-(5)"
review: draft
---

Let $\mathbf{X} = [\mathbf{x}^{1}, \dots, \mathbf{x}^{n}]$ be $n$ training signals in $\mathbb{R}^m$, and let $g$ be a penalty that promotes sparsity. For a dictionary $\mathbf{D} \in \mathbb{R}^{m \times p}$ and one signal $\mathbf{x} \in \mathbb{R}^m$, the **sparse coding objective** is

$$\psi_{\mathbf{x}}(\mathbf{D}) := \inf_{\boldsymbol{\alpha} \in \mathbb{R}^p} \; \tfrac{1}{2} \lVert \mathbf{x} - \mathbf{D}\boldsymbol{\alpha} \rVert_2^2 + g(\boldsymbol{\alpha}),$$

the least-squares error of the best coefficients for that signal, coefficients and dictionary varying together, and the **sparse dictionary learning objective** is its average over the training set,

$$F_{\mathbf{X}}(\mathbf{D}) := \frac{1}{n} \sum_{i=1}^{n} \psi_{\mathbf{x}^i}(\mathbf{D}).$$

With the $\ell_1$ penalty $g(\boldsymbol{\alpha}) = \lambda \lVert \boldsymbol{\alpha} \rVert_1$, called Lasso in statistics and basis pursuit in signal processing, learning the dictionary means solving

$$\min_{\mathbf{D} \in \mathcal{D}} F_{\mathbf{X}}(\mathbf{D}),$$

where $\lambda$ controls the tradeoff between sparsity and approximation quality and $\mathcal{D}$ is a compact constraint set on the dictionary; the source takes $\mathcal{D}$ to be the set of dictionaries with unit $\ell_2$-norm atoms, and notes that other constraint sets may be relevant depending on the application. The hardness result for this problem constrains only the coefficients, not the dictionary. Two symbols here follow the source rather than the wiki's registry: $\lambda$ is the strength of the $\ell_1$ penalty, which is the wiki's meaning of $\lambda$ (the strength of a penalty), and $\mathcal{D}$ is the dictionary constraint set of the source, not a data distribution; no statement on this page uses both at once.

```quote
For any dictionary $\mathbf{D}\in{\mathbb{R}}^{m\times p}$ and signal ${\mathbf{x}}\in{\mathbb{R}}^{m}$, we define $$\mathcal{L}_{{\mathbf{x}}}(\mathbf{D},{\boldsymbol{\alpha}}) \triangleq \tfrac{1}{2}\|{\mathbf{x}}-\mathbf{D}{\boldsymbol{\alpha}}\|_{2}^{2}+g({\boldsymbol{\alpha}})$$ (1) $$f_{\mathbf{x}}(\mathbf{D}) \triangleq\inf_{{\boldsymbol{\alpha}}\in{\mathbb{R}}^{p}}\mathcal{L}_{{\mathbf{x}}}(\mathbf{D},{\boldsymbol{\alpha}}).$$ (2) Similarly for any set of $n$ signals [...] we introduce $$F_{\mathbf{X}}(\mathbf{D})\triangleq\tfrac{1}{n}\sum_{i=1}^{n}f_{{\mathbf{x}}^{i}}(\mathbf{D}).$$ (3) Based on problem (2) with the $\ell^{1}$ penalty, $$g({\boldsymbol{\alpha}})\triangleq\lambda\|{\boldsymbol{\alpha}}\|_{1},$$ (4) [...] the standard approach to perform sparse coding [...] solves the minimization problem $$\min_{\mathbf{D}\in\mathcal{D}}F_{\mathbf{X}}(\mathbf{D}),$$ (5) where the regularization parameter $\lambda$ in (4) controls the tradeoff between sparsity and approximation quality, while $\mathcal{D}\subseteq{\mathbb{R}}^{m\times p}$ is a compact constraint set; in this paper, $\mathcal{D}$ denotes the set of dictionaries with unit $\ell_{2}$-norm atoms
```

> [!notation]
> - $\psi_{\mathbf{x}}(\mathbf{D})$ — the objective for one signal $\mathbf{x}$: the best least-squares error plus penalty over its coefficients; the source writes it $f_{\mathbf{x}}(\mathbf{D})$.
> - $F_{\mathbf{X}}(\mathbf{D})$ — the sparse dictionary learning objective: the average of $\psi_{\mathbf{x}}(\mathbf{D})$ over the training signals.
> - $\mathbf{D}$ — a dictionary: a matrix whose columns are the atoms.
> - $\boldsymbol{\alpha}$ — the coefficient vector of one signal, the weights of the atoms in its combination.
> - $g(\boldsymbol{\alpha})$ — the penalty on the coefficients, which promotes sparsity.
> - $\mathbf{x}$ — a signal: a vector in $\mathbb{R}^m$.
> - $\mathbf{X}$ — the matrix of the training signals, the signals as columns, $\mathbf{X} = [\mathbf{x}^{1}, \dots, \mathbf{x}^{n}]$.

## Remarks

- The objective is invariant to sign flips and permutations of the atoms, so no dictionary can be identified beyond the equivalence class of the reference one; see [[Local identifiability]].
- The infimum over $\boldsymbol{\alpha}$ makes the objective a function of the dictionary alone, and non-convex in it; this is what makes local minima the object of study.
- A noiseless variant replaces the squared error by a hard constraint that the coefficients reproduce the signal exactly, minimizing the $\ell_1$ norm of the coefficient matrix; in Section III-A 2 the source deduces from Theorem 1 that the reference dictionary is then an exact local minimum of that objective.