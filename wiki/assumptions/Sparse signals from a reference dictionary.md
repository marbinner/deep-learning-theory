---
type: assumption
summary: "Each training signal is a reference dictionary times a sparse coefficient vector, plus a noise term; the coefficients have at most k non-zeros, drawn on a support chosen uniformly at random."
axis: data
source: "[[gribonval2015sparse]]"
locator: "Section II-B, II-C 1"
review: draft
---

The training signals are drawn independently from a reference dictionary $\mathbf{D}^{o}$, a matrix in $\mathbb{R}^{m \times p}$ whose $p$ columns are the atoms and whose entries have unit $\ell_2$ norm. Each signal $\mathbf{x} \in \mathbb{R}^m$ is built in three steps: draw a support $\mathrm{J} \subset \{1, \dots, p\}$ of size $k$ uniformly at random among all $k$-subsets; draw a coefficient vector $\boldsymbol{\alpha}^{o} \in \mathbb{R}^p$ supported on $\mathrm{J}$, so that at most $k \ll p$ atoms are used; and generate the signal

$$\mathbf{x} = \mathbf{D}^{o}\boldsymbol{\alpha}^{o} + \boldsymbol{\varepsilon},$$

where $\boldsymbol{\varepsilon}$ is a noise term the source adds "eventually", that it may be zero. The training set may also contain outliers, vectors unrelated to $\mathbf{D}^{o}$; the results control the outliers through the ratio of their total energy to the number of inliers (condition (29) of Theorem 2 of the source).

```quote
The signals are typically drawn as ${\mathbf{x}}^{i}\triangleq\mathbf{D}^{o}{\boldsymbol{\alpha}}^{i}+{\boldsymbol{\varepsilon}}^{i}$ where $\mathbf{D}^{o}$ is a fixed reference dictionary, ${\boldsymbol{\alpha}}^{i}$ is a sparse coefficient vector, and ${\boldsymbol{\varepsilon}}^{i}$ is a noise term. [...] Support generation: Draw uniformly without replacement $k$ atoms out of the $p$ available in $\mathbf{D}^{o}$. [...] Coefficient vector: Draw a sparse vector ${\boldsymbol{\alpha}}^{o}\in{\mathbb{R}}^{p}$ supported on ${\mathrm{J}}$ [...] Noise: Eventually generate the signal ${\mathbf{x}}=\mathbf{D}^{o}{\boldsymbol{\alpha}}^{o}+{\boldsymbol{\varepsilon}}$.
```

> [!notation]
> - $\mathbf{x}$ — a signal: a vector in $\mathbb{R}^m$.
> - $\mathbf{D}^{o}$ — a dictionary: a matrix whose columns are the atoms.
> - $\boldsymbol{\alpha}^{o}$ — the coefficient vector of one signal, the weights of the atoms in its combination.
> - $\boldsymbol{\varepsilon}$ — the noise added to a signal.
> - $\mathrm{J}$ — the support of a coefficient vector: a set of atom indices.

## Remarks

- The coefficients' distribution beyond sparsity is left open here; [[Bounded sparse signal model]] adds the moment and boundedness conditions that [[gribonval2015sparse]] state as Assumptions A and B, and [[wu2016local]] states two concrete models in its own Assumption II.
- The assumption says nothing about the relation between signals across the training set beyond independence.