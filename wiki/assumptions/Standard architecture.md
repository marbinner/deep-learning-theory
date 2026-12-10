---
type: assumption
summary: A network built as a composition of multilayer perceptrons, recurrent networks, convolutions, pooling, skip connections, normalization layers and attention.
axis: architecture
source: "[[yang2019tensor]]"
locator: "Abstract"
review: draft
---

A network has a **standard architecture** when it is a composition of multilayer perceptrons, recurrent networks such as long short-term memory networks and gated recurrent units, skip connections, convolutions in any number of dimensions or on a graph, pooling, batch normalization, layer normalization and attention.

```quote
We show that this Neural Network-Gaussian Process correspondence surprisingly extends to all modern feedforward or recurrent neural networks composed of multilayer perceptron, RNNs (e.g. LSTMs, GRUs), [...] convolution, pooling, skip connection, attention, batch normalization, and/or layer normalization.
```

## Remarks

- The condition is a class of architectures, not one architecture: a result that holds under it holds for each of these compositions, and the source says that the class is what its language can express (Section 1, Appendix A).
- [[yang2020tensor]] uses the same phrase for the architectures whose neural tangent kernel its theorem covers.
