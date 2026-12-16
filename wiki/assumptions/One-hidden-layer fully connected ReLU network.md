---
type: assumption
summary: "The model is a fully connected network with one hidden layer of ReLU units and scalar output."
axis: architecture
source: "[[morwani2023simplicity]]"
locator: "Section 3.1 and Theorem 4.1"
models: ["[[Two-layer network]]"]
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

The model is a fully connected network with one hidden layer of rectified linear units, $f((\bar w,\bar b,\bar a),x)=\langle\bar a,\varphi(\bar w x+\bar b)\rangle$, with a scalar output and $\varphi$ applied entrywise.

```quote
A 1-hidden layer neural network model for predicting the label for a given instance $x$, is defined by parameters $(\bar{w}\in{\mathbb{R}}^{m\times d},\bar{b}\in{\mathbb{R}}^{m},\bar{a}\in{\mathbb{R}}^{m})$.
```

> [!notation]
> - $\bar w$ — the first-layer weight matrix.
> - $\bar b$ — the first-layer bias vector.
> - $\bar a$ — the output weights.

## Remarks

In Theorem 4.1 the activation is ReLU and the width is taken to infinity in rich initialization; both are separate conditions.
