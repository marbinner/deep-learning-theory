---
type: definition
kind: quantity
summary: "The intrinsic number of degrees of freedom of a neuromanifold, the dimension of its generic tangent space as an algebraic variety."
source: "[[marchetti2025algebra]]"
locator: "Section 4.1"
review: draft
---

The **dimension of a neuromanifold** $\mathcal{M}$ is the dimension of $\mathcal{M}$ as an algebraic variety: the linear dimension of its generic local linearization, that is, the maximum number of independent vectors in the tangent space at a generic point of $\mathcal{M}$. It measures the intrinsic degrees of freedom of the model and is a more precise measure of expressivity than the number of parameters.

```quote
The notion of dimension is, perhaps, the most natural numerical invariant of a space.
The dimension of an algebraic variety can be defined as the linear dimension of its generic local linearization, i.e., the maximum number of independent vectors in the tangent space at a generic point. For neuromanifolds, the dimension reflects the intrinsic degrees of freedom of the model and is a simple measure of expressivity that is more precise than the parameter count.
In an algebraic setting, the dimension of a neuromanifold can be computed exactly using symbolic methods.
```

> [!notation]
> - $\mathcal{M}$ — the neuromanifold whose dimension is measured.

## Remarks

- The dimension of the neuromanifold is at most the number of parameters, and can be strictly smaller when the parametrization has positive-dimensional generic fibers; the fiber-dimension theorem relates the two (Section 4.3 of the source).
- Dimension and degree together bound the covering number of a compact neuromanifold, which in turn controls its approximate expressivity and the sample complexity of learning (Section 4.1 of the source and [[Covering number of a regular set grows with its dimension and complexity]]).
