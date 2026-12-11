---
type: definition
kind: quantity
summary: "The largest ℓ1 mass that a dictionary atom outside a set of at most k atoms puts on those k atoms; it measures how much any one atom overlaps a group of k others."
source: "[[gribonval2015sparse]]"
locator: "Section II-D, equation (15)"
review: draft
---

For a dictionary $\mathbf{D} \in \mathbb{R}^{m \times p}$ with unit-norm columns, its **cumulative coherence** of order $k$ is

$$\mu_k(\mathbf{D}) := \sup_{|\mathrm{J}| \le k} \; \sup_{j \notin \mathrm{J}} \, \lVert \mathbf{D}_{\mathrm{J}}^{\top}\mathbf{d}^{j} \rVert_{1},$$

where $\mathbf{D}_{\mathrm{J}}$ holds the columns of $\mathbf{D}$ indexed by $\mathrm{J}$ and $\mathbf{d}^{j}$ is the $j$-th column. It measures the correlation between columns: for an instance, it is equal to zero for an orthogonal dictionary, and it exceeds one if the dictionary contains two collinear columns. Cumulative coherence increases with $k$ and satisfies $\mu_k(\mathbf{D}) \le k\,\mu_1(\mathbf{D})$, where $\mu_1(\mathbf{D}) = \max_{i \ne j} |\langle \mathbf{d}^{i}, \mathbf{d}^{j}\rangle|$ is the plain coherence.

```quote
This quantity is defined (see, e.g., [16, 13]) for unit-norm columns (i.e., on the oblique manifold $\mathcal{D}$) as $$\mu_{k}(\mathbf{D})\triangleq\sup_{|{\mathrm{J}}|\leqslant k}\sup_{j\notin{\mathrm{J}}}\|\mathbf{D}_{{\mathrm{J}}}^{\top}\mathbf{d}^{j}\|_{1}.$$ (15) The term $\mu_{k}(\mathbf{D})$ gives a measure of the level of correlation between columns of $\mathbf{D}$. [...] $\mu_{k}(\mathbf{D})\leqslant k\mu_{1}(\mathbf{D})$ where $\mu_{1}(\mathbf{D})=\max_{i\neq j}|\langle\mathbf{d}^{i},\mathbf{d}^{j}\rangle|$ is the plain coherence of $\mathbf{D}$.
```

> [!notation]
> - $\mu_k(\mathbf{D})$ — the cumulative coherence of order $k$ of a dictionary.
> - $\mu_1(\mathbf{D})$ — the plain coherence: the largest absolute inner product between two distinct atoms.
> - $\mathbf{D}$ — a dictionary: a matrix whose columns are the atoms.
> - $\mathbf{D}_{\mathrm{J}}$ — the columns of $\mathbf{D}$ indexed by the set $\mathrm{J}$.
> - $\mathbf{d}^{j}$ — the $j$-th column (atom) of $\mathbf{D}$.
> - $\mathrm{J}$ — the support of a coefficient vector: a set of atom indices.

## Remarks

- The source notes that a sufficient support-recovery condition called the exact recovery condition in signal processing or the irrepresentability condition in statistics is implied by a bound on cumulative coherence, and that imposing it through cumulative coherence is "a stronger requirement" than imposing the restricted isometry property directly.
- The source's definition takes the supremum over supports of size at most $k$; some papers use exactly $k$ or a related quantity, so the convention should be checked when comparing bounds.