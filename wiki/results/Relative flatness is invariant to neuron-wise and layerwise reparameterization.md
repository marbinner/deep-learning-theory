---
type: result
summary: After preprocessing the feature layer by its sample variances, relative flatness is invariant to all neuron-wise and layerwise reparameterizations of the network.
rigor: proved
kind: theorem
provenance: published
source: "[[petzka2021relative]]"
locator: "Theorem 4"
assumes: ["[[Fully connected network with homogeneous activations]]"]
uses: ["[[Relative flatness]]"]
independent-of: [data, target, objective, initialization, algorithm, regime]
shows: ["[[Rescaling symmetry]]"]
quantity: ["[[Relative flatness]]"]
about: ["[[Flat minima]]"]
review: draft
---

For a [[Fully connected network with homogeneous activations]] decomposed at a layer into a feature map and a linear parameter matrix, the [[Relative flatness]] measure is invariant to layerwise reparameterization. After preprocessing the feature representation with the sample variances of its coordinates, as in Theorem 4 of the source, it is invariant to all neuron-wise reparameterizations as well.

```quote
#### Theorem 4 .

Let $\sigma_{i}$ denote the variance of the i-th coordinate of $\phi^{l}(x)$ over
samples $x\in S$ and $V=diag\left({\sigma_{1}},\ldots,{\sigma_{n_{l-1}}}\right)$. If the relative flatness measure $\kappa^{l}_{Tr}$ is applied to the representation

$$f(x)=\mathbf{w}^{L}\sigma(\ldots\sigma(\mathbf{w}^{l}V\ \sigma(V^{-1}\mathbf{w}^{l-1}\sigma(\ldots\sigma(\mathbf{w}^{1}x+b^{1}))\ldots)+V^{-1}b^{l-1})+b^{l})\ldots)+b^{L}$$

then $\kappa^{l}_{Tr}$ is invariant under all neuron-wise (and layer-wise) reparameterizations
```

## Proof

The source expands the Hessian blocks under a linear reparameterization of the layer and shows that the inner products of the parameter rows transform inversely to the Hessian blocks, leaving the sum in Definition 3 unchanged (Section 3). The variance preprocessing makes the same cancellation hold for neuron-wise rescalings of the feature layer (Theorem 4).

## Remarks

- Without the feature-layer preprocessing, relative flatness is invariant to layerwise reparameterizations but not to neuron-wise reparameterizations of the feature layer (Section 3).
- The source also shows that for a linear model with squared loss the measure reduces to a ridge penalty proportional to the squared parameter norm.
