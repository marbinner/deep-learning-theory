---
type: result
summary: Adding one linear transmission layer to PointNet makes it able to approximate every continuous permutation-equivariant function on sets of vectors, uniformly on the unit cube.
rigor: proved
kind: theorem
provenance: published
source: "[[segol2020universal]]"
locator: "Theorem 1(ii)"
assumes: ["[[Continuous permutation-equivariant target]]", "[[Inputs in the unit box]]", "[[PointNet with a linear transmission layer]]"]
independent-of: [initialization, objective, algorithm, regime]
shows: ["[[Universality of a symmetric architecture]]"]
about: ["[[Universality of invariant and equivariant networks]]"]
review: draft
---

Let the target be a [[Continuous permutation-equivariant target|continuous permutation-equivariant map]] from sets of $N$ vectors in $\mathbb{R}^d$ to one output vector per element, on the unit cube of input matrices, and let $\delta>0$. Then there are a depth, a width and weights of a [[PointNet with a linear transmission layer]] whose output differs from the target by less than $\delta$ in the sup norm at every input of the cube.

```quote
Adding a single linear transmission layer (i.e., ${\bm{X}}\mapsto\mathbf{1}\mathbf{1}^{T}{\bm{X}}$) to PointNet makes it equivariant universal.
```

> [!notation]
> - $\delta$ — the accuracy to which an architecture approximates a map.

## Proof

Theorem 1(ii) of [[segol2020universal]]. The proof characterizes the permutation-equivariant polynomial maps (the paper's Theorem 2): each is a sum over the elements of a monomial weighted by an invariant polynomial in the power-sum multi-symmetric polynomials. The invariant polynomials are computed from the sum of the per-element monomials, the one linear transmission layer carries that sum to every element, and the per-element monomials and the output map are approximated by multilayer perceptrons; equivariant polynomials are dense in the continuous equivariant maps on the cube (the paper's Lemma 4).

## Remarks

- The paper's part (iii) bounds the width needed with a ReLU activation by a formula in the input and output feature counts and the set size; the statement above needs only that some width exists, and the paper says the bound is sufficient, not necessary.
- The theorem is about the unit cube and the sup norm over it, and about representability with suitable weights; it says nothing about whether training finds those weights.
- [[PointNet]] without the added layer is not equivariant universal ([[PointNet is not equivariant universal]]): the single layer is what lets each element see the sum of the others.
