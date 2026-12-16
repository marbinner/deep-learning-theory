---
type: result
summary: Under the finite-family-of-concepts assumption, a concept can be separated from the rest of the data by one ReLU neuron exactly when its convex hull does not meet the closed convex hull of its complement.
rigor: proved
kind: theorem
provenance: published
source: "[[zhang2026geometric]]"
locator: "Section 4.1, Theorem 4.2"
assumes: ["[[Finite family of compact concepts]]", "[[Sparse autoencoder (definition)]]"]
independent-of: [target, initialization, algorithm, regime]
review: draft
---

Under [[Finite family of compact concepts]], a concept $C$ is separated from its complement $D_C = \mathcal{U} \setminus C$ by one ReLU neuron if and only if its convex hull is disjoint from the closure of the convex hull of its complement:

$$\operatorname{Conv}(C) \cap \overline{\operatorname{Conv}(D_C)} = \varnothing.$$

Here separation by one neuron means that every point of $C$ activates the neuron and every point of $\mathcal{U} \setminus C$ does not.

```quote
A concept $C$ can be separated from $D_{C}$ by one neuron if and only if [...] Intuitively, one affine boundary must place the entire target on one side and all non-target points on the other; taking convex hulls preserves these constraints.
```

> [!notation]
> - $\operatorname{Conv}$ — the convex hull of a subset of the data space.

## Proof

The source proves Theorem 4.2 in Appendix A.6.1. A ReLU neuron's superlevel set is one side of an affine hyperplane; if such a boundary separates $C$ from $D_C$, then it separates their convex hulls, and the closure of the complement's hull avoids the target hull. Conversely, disjoint convex sets can be separated by an affine hyperplane, which yields an affine threshold that is positive on $C$ and non-positive on the complement.

## Remarks

The result characterizes representability by a single ReLU neuron, not whether a sparse autoencoder learns such a neuron. The source's Theorem 4.4 gives the analogous condition for separation by finitely many neurons: the convex hull of $C$ must avoid the closure of $D_C$ itself, without taking its convex hull, because different neurons can exclude different non-target regions. The source notes that this still fails for some hierarchical concepts, which need more than finitely many such units to be separated exactly. The paper's framework treats other neuron regions and concept learning in Section 4.2 and Appendix A.6.
