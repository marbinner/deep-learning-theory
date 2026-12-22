---
type: assumption
summary: "The model is a fully connected network without biases whose hidden activation is continuously differentiable and acts on each entry, with a linear output layer."
axis: architecture
source: "[[rawal2026theory]]"
locator: "Sections 2 and 3"
review: draft
---

The model is a fully connected network of depth $L$ without biases,

$$f(x; \theta) = W^{(L)} \varphi\bigl( W^{(L-1)} \varphi( \cdots \varphi( W^{(1)} x ) ) \bigr) ,$$

with a continuously differentiable activation $\varphi$ after each hidden layer and none after the last.

The source states it for a network with one output and hidden layers of one width.

```quote
We study $L$-layer fully connected feedforward networks with linear readout: [...] the activation is applied entrywise at the hidden layers only.
```
