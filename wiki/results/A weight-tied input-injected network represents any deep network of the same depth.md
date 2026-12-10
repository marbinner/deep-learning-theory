---
type: result
summary: Any layer-stacked feedforward network can be represented by a weight-tied, input-injected network of the same depth whose hidden layer is as wide as the sum of the original hidden layers.
rigor: proved
kind: theorem
provenance: published
source: "[[bai2019deep]]"
locator: "Theorem 3"
about: ["[[Deep equilibrium models]]"]
architectures: ["[[Multilayer perceptron]]"]
independent-of: [data, target, initialization, objective, algorithm, regime]
review: draft
---

Let an $L$-layer feedforward network compute $h^{[i+1]} = \varphi^{[i]}(W^{[i]} h^{[i]} + b^{[i]})$ for $i = 0, \dots, L-1$ with $h^{[0]} = x$, where $W^{[i]}$ and $b^{[i]}$ are the weights and biases of layer $i$ and $\varphi^{[i]}$ is its nonlinearity. Then the same function can be computed by a weight-tied, input-injected network

$$\tilde h^{[i+1]} = \varphi(A \tilde h^{[i]} + C x + \tilde b), \qquad i = 0, \dots, L-1,$$

with one weight matrix $A$, one input matrix $C$, one bias $\tilde b$ and one nonlinearity $\varphi$ shared by every layer. The hidden layer of the weight-tied network has width equal to the sum of the widths of the original hidden layers, and its depth equals the original depth.

> [!notation]
> - $h$ — the hidden state of the layer-stacked network; $h^{[i]}$ is its value at depth $i$.
> - $\tilde h$ — the hidden state of the weight-tied network; $\tilde h^{[i]}$ is its value at depth $i$.
> - $A$ — the shared weight matrix that maps one hidden state to the next.
> - $C$ — the shared matrix that injects the input at every layer.
> - $\tilde b$ — the shared bias vector.

```quote
Although the DEQ model corresponds to an infinite-depth network, as mentioned above it applies only to the specific case of weight-tied, input-injected infinite-depth models. This seems at first glance a substantial restriction over traditional deep networks, which have no requirement that the weights at each layer be identical. However, as we show below, this is not an actual restriction on the representational capacity from a mathematical point of view. Specifically, any deep network can be represented as a deep weight-tied network with no increase in depth and only a linear increase in the size of the hidden layer.
```

## Proof

The source proves the theorem in Appendix C by a block-shift construction: $A$ has the original $W^{[i]}$ on its subdiagonal, $C$ has $W^{[0]}$ in its first block row, and $\tilde b$ stacks the original biases. After $L$ applications, the hidden state contains all the original hidden states.

## Remarks

- The theorem says that weight tying does not reduce what a network of a given depth can represent, at the cost of a wider hidden layer. It does not say that the weight-tied network is easier to train or that the representation is sparse.
- The source writes the shared matrices as `W_z` and `W_x`; this note writes $A$ and $C$, because $W$ is the weight matrix of one layer in this wiki.
- The source notes that the construction is not used in practice, where the layers are dense matrices (Appendix C).
