---
type: result
summary: "For a one-hidden-layer block with GELU or SiLU units and no biases, every function of the weights that gradient flow keeps constant for all data and all starts is a constant."
rigor: proved
kind: theorem
provenance: published
source: "[[tran2026conservation]]"
locator: "Theorem 4.1; proof in Appendices A.1 and A.2"
assumes: ["[[Gradient flow (definition)]]", "[[Loss whose output gradients span the output space]]"]
uses: ["[[Conservation law of an architecture]]", "[[GELU]]", "[[SiLU]]"]
architectures: ["[[Multilayer perceptron]]", "[[Transformers]]"]
independent-of: [data, target, initialization, regime]
about: ["[[Balancedness and conservation laws]]"]
review: draft
---

Let $f(x;\theta) = W^{(2)} \varphi( W^{(1)} x )$ with $W^{(1)} \in \mathbb{R}^{m \times d}$, $W^{(2)} \in \mathbb{R}^{d \times m}$, no biases, and $\varphi$ the [[GELU]] or the [[SiLU]]. Then every [[conservation law of an architecture|conservation law]] of $f$ under [[gradient flow (definition)|gradient flow]] is a constant function, for a [[Loss whose output gradients span the output space|loss whose gradients in the output span the output space]].

In particular the difference of squared norms of the output and the input weights of a unit, which [[Balancedness and conservation laws|ReLU and linear units conserve]], is not conserved for all data.

```quote
All conservation laws for FFNs with GELU or SiLU activations are constant functions.
```

## Proof

Appendices A.1 and A.2 of the source. A conservation law has a gradient orthogonal to the gradients of the network at every input. The source takes inputs along one coordinate axis and compares the coefficients of the power series in the size of the input. For weights that are not zero and have distinct squares, this forces the gradient of the law to vanish. Such weights are dense, and the gradient is continuous, so it vanishes everywhere.

## Remarks

- "No conservation law" means no quantity that is constant for every dataset and every start. For one dataset the flow can keep further quantities.
- The gated unit is different. A block with [[SwiGLU]] units conserves, for each unit, the squared norm of its output weights less that of the weights of its linear projection. Every conservation law is constant on the connected pieces of the sets on which all these differences are fixed, and none involves the weights inside the activation (Theorem 4.2 of the source).
- The block has one hidden layer, as many outputs as inputs, no normalization and no residual connection.
