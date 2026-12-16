---
type: assumption
summary: The kernel of the input representation depends only on the number of components two inputs have in common.
axis: architecture
source: "[[lippl2024when]]"
locator: "Section 3.1, Definition 3.1"
review: draft
---

An input representation of a tuple of components is **compositionally structured** when its linear kernel depends only on the number of components in which the underlying two component tuples agree. The condition restricts the representational geometry: any two pairs of inputs with the same number of overlapping components have the same similarity.

```quote
A representation $x$ is “compositionally structured” iff its kernel $K(x,x^{\prime})=x^{T}x^{\prime}$ only depends on the number of components that are identical between $z$ and $z^{\prime}$, where $z$ and $z^{\prime}$ are the components represented by $x$ and $x^{\prime}$ respectively.
```

## Remarks

- The condition fixes the representation's architecture, not the target: in [[lippl2024when]] the target is an arbitrary function of the components. The paper studies kernel models with a linear readout of a fixed feature map trained by gradient descent from zero weights.
- The theorem that uses this assumption, [[Compositionally structured kernel models are conjunction-wise additive]], concerns the test-time behavior of the learned readout; random-weight networks preserve compositional structure in the infinite-width limit (Proposition 4.1 of the source).
