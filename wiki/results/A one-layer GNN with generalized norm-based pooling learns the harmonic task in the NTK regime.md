---
type: result
summary: Under linear algorithmic alignment and at the proof's GNP exponents, a one-layer GNN with GNP trained with squared loss in the NTK regime when all nodes have scalar feature one learns the harmonic task.
rigor: proved
kind: theorem
provenance: published
source: "[[ko2021learning]]"
locator: "Theorem 1 and Appendix A.2"
assumes: ["[[Linear algorithmic alignment]]", "[[The generalized norm-based pooling exponents are set to infinity, one, infinity and zero]]", "[[Every node carries the scalar feature one]]", "[[Harmonic task]]", "[[A one-layer graph neural network with generalized norm-based pooling]]", "[[NTK parameterization]]", "[[Squared loss]]", "[[Gradient flow (definition)]]", "[[Width to infinity with the sample size fixed]]"]
independent-of: []
shows: []
quantity: []
uses: ["[[Generalized norm-based pooling]]"]
models: []
architectures: ["[[Graph neural networks]]"]
about: ["[[Extrapolation of neural networks]]"]
review: draft
---

Let every node of every graph carry the scalar feature one and let the target be the [[Harmonic task|harmonic task function]] $f^\star$. Under the source's assumed [[Linear algorithmic alignment|linear algorithmic alignment]] of [[xu2021how]] and with the [[The generalized norm-based pooling exponents are set to infinity, one, infinity and zero|GNP exponents at the setting the proof assumes]], a [[A one-layer graph neural network with generalized norm-based pooling|one-layer GNN with generalized norm-based pooling]], trained on the [[Squared loss]] in the [[NTK parameterization|NTK regime]] by [[Gradient flow (definition)|gradient flow]] with the width tending to infinity and the sample size fixed, learns $f^\star$; the source concludes that it can therefore extrapolate.

```quote
Assume all the nodes in $G$ have the same scalar feature $1$. Then, a GNN defined as equation 5 trained with squared loss in the NTK regime learns the harmonic task function (equation 7).
```

## Proof

In the source, Appendix A.2: with the GNP parameters set to `(p^{+},p^{-},q^{+},q^{-})=(\infty,1,\infty,0)`, the positive part of GNP vanishes and its negative part aligns with the harmonic target; the graph neural tangent kernel feature map is then simplified, and the minimum-norm solution of the resulting constrained optimization problem is shown to equal the harmonic task function (Lemma 1, taken from [[xu2021how]]).

## Remarks

- The theorem is proved under the source's assumed linear algorithmic alignment (the content of the conjecture [[Encoding nonlinearity in the architecture or representation lets a neural network extrapolate]]), not evidence for it: under the linear algorithmic alignment hypothesis of [[xu2021how]], it proves that a one-layer GNN with GNP learns the harmonic task in the NTK regime. The GNP readout encodes the inverse and sum structure of the target, so the statement is that the GNN learns it and the source concludes that it therefore extrapolates.
- The source states the theorem informally in Section 3.4 and proves the precise version in Appendix A.2; the proof evaluates GNP at one setting of its learnable exponents and does not show that gradient training of the GNP parameters reaches that setting.
- The negative counterpart for basic pooling is [[GNNs with sum aggregation and max readout do not extrapolate the harmonic task]], and the finite-width experiment on the same task is [[A GIN with generalized norm-based pooling extrapolates the harmonic task where basic pooling fails]].
