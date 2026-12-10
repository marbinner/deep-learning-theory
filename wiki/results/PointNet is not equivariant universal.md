---
type: result
summary: PointNet, which applies one map to each element and mixes no elements, cannot approximate every continuous permutation-equivariant function on sets.
rigor: proved
kind: theorem
provenance: published
source: "[[segol2020universal]]"
locator: "Theorem 1(i)"
assumes: ["[[Continuous permutation-equivariant target]]", "[[Inputs in the unit box]]", "[[PointNet]]"]
independent-of: [initialization, objective, algorithm, regime]
excludes: ["[[Universality of a symmetric architecture]]"]
about: ["[[Universality of invariant and equivariant networks]]"]
review: draft
---

Let the target class be the [[Continuous permutation-equivariant target|continuous permutation-equivariant maps]] on the unit cube of input matrices, with at least two elements. Then there is a map in the class that no [[PointNet]] represents to within $1/2$ in the sup norm: the map that gives every element the sum of the input vectors.

```quote
PointNet is not equivariant universal. [...] Adding a single linear transmission layer (i.e., ${\bm{X}}\mapsto\mathbf{1}\mathbf{1}^{T}{\bm{X}}$) to PointNet makes it equivariant universal.
```

## Proof

Theorem 1(i) of [[segol2020universal]], from its Lemma 3. The map that sends every element to the sum of the input vectors is equivariant and continuous. A PointNet computes each output from its own element alone, so its output at element $i$ is a function of that element only. At the input with a single coordinate equal to one and at the zero input, the sum changes by one while the element itself is unchanged at zero, so no such function is within $1/2$ of the sum at every element.

## Remarks

- The statement is about PointNet without the transmission layer; one added layer makes it equivariant universal ([[PointNet with a linear transmission layer is equivariant universal]]).
- The failure is not about the width or the depth: a PointNet of any size computes each output from its own element, and the map that couples the elements is outside that class.
- The result is a statement about representability and says nothing about what a trained PointNet computes.
