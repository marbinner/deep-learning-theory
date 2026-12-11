---
type: definition
kind: object
summary: "The target model is trained to reproduce its inputs: the label of each input is the input itself, and the loss is the squared error between the reconstruction and the input."
axis: target
source: "[[braun2025apd]]"
locator: "Section 3.1"
review: draft
---

The **input-reconstruction target** is the task in which a model is trained so that its output reproduces its input: the label of an input $x$ is $x$ itself, and the training loss is the squared error between the model's output $\hat x$ and $x$. The toy model of superposition is trained on this target, and the inputs it reconstructs are the sparse sums of one-hot features that form its training data.

```quote
The model is trained to reconstruct its inputs, which are sparse sums of one-hot $m_{2}$-dimensional input features, scaled to a random uniform distribution $[0,1]$.
```

## Remarks

- The source states the task without naming a loss for it; the toy model of superposition is a two-layer autoencoder, and the reconstruction is read as a squared error in this wiki.
- The compressed-computation and cross-layer models are not trained on this target: their labels are the piecewise-linear functions $y_i = x_i + \varphi(x_i)$ of the input features, which [[Toy model of compressed computation]] records.
