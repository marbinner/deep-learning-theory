---
type: conjecture
summary: In general, for a fully connected network with a smooth activation trained from a small initialization, the maximal number of condensed orientations in the initial training stage is twice the multiplicity of the activation function.
status: open
provenance: published
source: "[[zhou2021condensation]]"
locator: "Sections 4.3, 4.4, 5"
assumes: ["[[Small initialization of the weights]]"]
independent-of: ["data", "target", "objective"]
uses: ["[[Multiplicity of an activation function]]", "[[Condensation of hidden weights]]"]
models: []
architectures: ["[[Multilayer perceptron]]", "[[Convolutional networks]]"]
about: ["[[Neuron alignment and condensation]]"]
review: draft
---

For a fully connected network with a smooth activation function trained by gradient flow from a small initialization, the maximal number of orientations onto which the hidden input weights condense in the initial training stage is twice the [[Multiplicity of an activation function|multiplicity]] $\mu$ of the activation. The source states this as a conjecture supported by experiments across many activations and networks, and proves it only in the two cases of [[A layer condenses onto at most twice the multiplicity of its activation]]: $\mu=1$ with arbitrary-dimensional input, and a one-dimensional layer input with arbitrary $\mu$.

```quote
Taken together, our theoretical analysis is consistent with our experiments, that is, the maximal number of condensed orientations is twice the multiplicity of the activation function used when parameters are small.
```

> [!notation]
> - $\mu$ — the multiplicity of the activation function: the order of its first non-vanishing derivative at the origin.

## Remarks

- The conjecture is the general form of the empirical finding in [[Networks with small initialization condense onto at most twice the multiplicity of their activation]]; the proved proposition covers the two special cases. The source states the claim for fully connected networks in general — "used in general NNs" (Section 4.1) — and its experiments cover two-layer, six-layer residual and ResNet-18-like convolutional networks; the source does not restrict the conjecture to two-layer networks.
- The source says the general problem, counting the roots of the direction field for arbitrary $\mu$ and arbitrary-dimensional input, is "equivalent to counting the number of the roots of a high-order multivariate polynomial with a special structure originated from NNs" and is left open (Section 6).
- The training data affect how many of the $2\mu$ orientations are reached but not the maximum, so the conjecture is about the maximum over the data (Appendix A.7 of [[zhou2021condensation]]).