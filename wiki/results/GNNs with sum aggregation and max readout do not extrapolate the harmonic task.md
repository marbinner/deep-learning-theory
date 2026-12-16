---
type: result
summary: One-layer GNNs with sum aggregation and max readout, trained with squared loss in the NTK regime when all nodes have scalar feature one, do not extrapolate the harmonic task.
rigor: proved
kind: theorem
provenance: published
source: "[[ko2021learning]]"
locator: "Theorem 2 and Appendix A.2"
assumes: ["[[Every node carries the scalar feature one]]", "[[Harmonic task]]", "[[A one-layer graph neural network with sum aggregation and max readout]]", "[[NTK parameterization]]", "[[Squared loss]]", "[[Gradient flow (definition)]]", "[[Width to infinity with the sample size fixed]]"]
independent-of: []
shows: []
quantity: []
uses: []
models: []
architectures: ["[[Graph neural networks]]"]
about: ["[[Extrapolation of neural networks]]"]
review: draft
---

Let every node of every graph carry the scalar feature one and let the target be the [[Harmonic task|harmonic task function]]. A [[A one-layer graph neural network with sum aggregation and max readout|one-layer GNN with sum aggregation and max readout]], trained on the [[Squared loss]] in the [[NTK parameterization|NTK regime]] by [[Gradient flow (definition)|gradient flow]] with the width tending to infinity and the sample size fixed, does not extrapolate well on the harmonic task: there are domains on which it cannot learn the target.

```quote
Assume all nodes have the same scalar feature $1$. Then, one-layer GNNs with sum-aggregation and max-readout trained with squared loss in the NTK regime do not extrapolate well in the harmonic task.
```

## Proof

In the source, Appendix A.2: the harmonic target is the reciprocal of a sum of reciprocal degrees; a GNN with sum aggregation and max readout would need its MLP readout to learn a non-linear transformation between the max and the inverse function, but [[A two-layer ReLU network in the NTK regime extrapolates linearly along every ray]] shows that an MLP in the NTK regime converges to a linear function along rays from the origin. Hence there always exist domains on which the GNN cannot learn the target function.

## Remarks

- The theorem is the negative half of the source's argument about why pooling matters for [[Encoding nonlinearity in the architecture or representation lets a neural network extrapolate]]: with sum aggregation and max readout the non-linearity is left to an MLP module in the NTK regime, whereas the numerator of the target is encoded by a GNP pooling function in [[A one-layer GNN with generalized norm-based pooling learns the harmonic task in the NTK regime]].
- The source adds that the same argument shows one-layer GNNs with sum aggregation and min, sum or mean readout cannot learn the harmonic target on some domain (Appendix A.2), but states and proves only the max-readout version as Theorem 2.
- The finite-width experiments of the source agree: among the basic pooling functions, none extrapolates the harmonic task (Section 4.2).
