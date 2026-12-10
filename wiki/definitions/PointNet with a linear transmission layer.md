---
type: definition
kind: object
summary: PointNet with one added layer that adds a learned linear function of the sum of the elements to every element.
axis: architecture
architectures: ["[[Equivariant networks]]"]
source: "[[segol2020universal]]"
locator: "Section 4"
review: draft
---

**PointNet with a linear transmission layer** is [[PointNet]] with one added layer that replaces the feature vector of each element by itself plus a learned linear map of the sum of the feature vectors of all elements. The paper calls the added map a linear transmission layer and the resulting network PointNetST. It is the case of the equivariant family of Equation 7 with the layers of Equation 8 in which exactly one layer has a non-zero term carrying the sum.

```quote
where ${\bm{A}},{\bm{B}}\in\mathbb{R}^{k_{i}\times k_{i+1}}$, and ${\bm{c}}\in\mathbb{R}^{k_{i+1}}$ are the layer’s trainable parameters; we call the linear transformation ${\bm{X}}\mapsto\frac{1}{n}\mathbf{1}\mathbf{1}^{T}{\bm{X}}{\bm{B}}$ a linear transmission layer. [...] The DeepSets (Zaheer et al., 2017) architecture is Equation 7 with the choice of layers as in Equation 8. [...] PointNetST is an equivariant model of the form Equation 7 with layers as in Equation 8 where only a single layer ${\bm{L}}_{i}$ has a non-zero ${\bm{B}}$.
```

## Remarks

- The layer makes each element's output depend on the whole set through the sum, and this single mixing step is enough to make the network equivariant universal ([[PointNet with a linear transmission layer is equivariant universal]]).
- The source writes `B` for the matrix of the transmission and `n` for the number of elements; this wiki writes the number of elements as N in words and keeps the matrix in words, so that no symbol is given two meanings.
