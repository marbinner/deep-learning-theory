---
type: result
summary: "A scalar-valued network with spectral-norm-at-most-one weights and monotone elementwise 1-Lipschitz activations whose gradient norm is one almost everywhere must be linear."
rigor: proved
kind: theorem
provenance: published
source: "[[anil2019sorting]]"
locator: "Theorem 1"
assumes: ["[[Spectral-norm-constrained network with monotone one-Lipschitz activations]]"]
independent-of: [data, target, initialization, objective, algorithm, regime]
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

Let $f:\mathbb{R}^d\to\mathbb{R}$ be a network satisfying [[Spectral-norm-constrained network with monotone one-Lipschitz activations]]: its weight matrices have spectral norm at most one, and its activation functions are applied entrywise, are monotone, and are 1-Lipschitz. If the gradient of $f$ has Euclidean norm one almost everywhere,

$$\lVert \nabla f(x) \rVert_2 = 1 \qquad \text{for almost every } x \in \mathbb{R}^d,$$

then $f$ is linear.

```quote
Consider a neural net, $f:\mathbb{R}^{n}\rightarrow\mathbb{R}$, built with matrix 2-norm constrained weights ($||\mathbf{W}||_{2}\leq 1$) and 1-Lipschitz, element-wise, monotonic activation functions. If $||\nabla f({\mathbf{x}})||_{2}=1$ almost everywhere, then $f$ is linear.
```

## Proof

The source's Appendix D tracks the Euclidean norm of the backpropagated gradient through the layers: because each weight matrix has spectral norm at most one and each activation is 1-Lipschitz and monotone, the gradient norm cannot increase from the output to the input, and if it is one almost everywhere then every layer must preserve it. For a ReLU activation, gradient norm can be preserved only if every activation is positive, apart from units that do not affect the output, which forces the input-output map to be linear (Section 3).

## Remarks

- The source writes the input dimension as $n$ and the weight matrices in bold; this note writes the input dimension $d$ and the spectral norm $\lVert W^{(l)} \rVert$.
- As a special case, 2-norm-constrained networks with ReLU, sigmoid or tanh activations cannot represent the absolute value function (Section 3, after Theorem 1). The condition that the gradient norm equals one almost everywhere is a property of the function computed, not of the training procedure; the source relates it to optimal dual solutions in Wasserstein distance estimation (Section 3).
- The limitation is specific to monotone elementwise activations: later work shows that GroupSort activations with nonexpansive layers are universal approximators of Lipschitz functions ([[Nonexpansive residual, GroupSort, spline and absolute-value networks approximate every vector-valued Lipschitz function]]).
