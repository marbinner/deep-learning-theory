---
type: assumption
summary: The target depends on a number of latent coordinates that stays bounded as the input dimension grows.
axis: regime
source: "[[abbe2023leap]]"
locator: "Section 1, Eq. (2)"
review: draft
---

The target depends on a number of latent coordinates that does not grow with the input dimension: the target is a function of a fixed set of linear combinations of the input coordinates, and that number stays bounded as the input dimension grows. The source writes the number of latent coordinates as `P` and assumes `P = O_d(1)`, so the ambient dimension is large while the target depends on a finite number of coordinates.

```quote
with the assumption that $P=O_{d}(1)$. In other words, the target function has a large ambient dimension but depends only on a finite number of latent coordinates.
```

## Remarks

- The source also fixes the distribution of the latent coordinates: the projection matrix has orthonormal rows, $\{0,1\}$-valued in the Boolean case and real-valued in the Gaussian case (Eq. (2)).
- This is the regime in which the time complexity is a function of the leap alone: the source says any linear method needs a number of samples that grows as a power of the dimension equal to the degree of the target (Section 2).
