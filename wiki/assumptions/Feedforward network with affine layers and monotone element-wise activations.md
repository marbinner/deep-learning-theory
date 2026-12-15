---
type: assumption
summary: "The classifier is a feed-forward network built from affine layers and element-wise monotone activation functions, with logits as its output."
axis: architecture
source: "[[gowal2019effectiveness]]"
locator: "Section 3"
review: draft
---

A network satisfies this condition when it is a feed-forward network whose layers are affine transformations, such as fully connected or convolutional layers, alternating with element-wise monotone activation functions such as ReLU, tanh or sigmoid, and whose output is a vector of logits over the classes.

```quote
We focus on feed-forward neural networks trained for classification tasks. [...] The above optimization problems can be solved quickly and in closed form for affine layers and monotonic activation functions. [...] Propagating bounds through any element-wise monotonic activation function (e.g., ReLU, tanh, sigmoid) is trivial.
```
