---
type: definition
kind: object
summary: The equivariant network that applies a shared perceptron to each element of a set and mixes no elements.
axis: architecture
architectures: ["[[Equivariant networks]]"]
source: "[[segol2020universal]]"
locator: "Section 4"
review: draft
---

**PointNet** is the network on sets that applies one shared multilayer perceptron to every element on its own: the output at an element depends on that element and on the shared weights alone, and nothing is summed or otherwise combined over the set. In the notation of the equivariant family of Equations 7 and 8 of [[segol2020universal]], it is the case in which the matrix of the linear transmission layer is zero in every layer.

```quote
The DeepSets (Zaheer et al., 2017) architecture is Equation 7 with the choice of layers as in Equation 8. Taking ${\bm{B}}=0$ in all layers is the PointNet architecture (Qi et al., 2017).
```

## Remarks

- Because no element sees any other, the output at an element cannot depend on the other elements; in particular a PointNet cannot compute the map that gives each element the sum of all elements, and it is not equivariant universal ([[PointNet is not equivariant universal]]).
- The source writes `B` for the matrix of the term that mixes the elements; this wiki writes it out in words, and the term is described in [[PointNet with a linear transmission layer]].
