---
type: assumption
summary: The network is a fully connected architecture with two hidden layers of width 200 and tanh activations, trained on a subset of 5,000 examples from CIFAR-10.
axis: architecture
source: "[[cohen2021gradient]]"
locator: "Section 3.1"
review: draft
---

The network is a [[Multilayer perceptron|fully connected architecture]] with two hidden layers of width $200$ and [[Hyperbolic tangent|tanh]] activations. Its training set is a subset of $5{,}000$ examples from [[CIFAR-10]], and the training runs either with the [[Squared loss|mean squared error]] loss for classification, encoding the correct class with $1$ and the others with $0$, or with the [[Cross-entropy loss|cross-entropy loss]].

```quote
Here, we use (full-batch) gradient descent to train a network on a subset of 5,000 examples from CIFAR-10, and we monitor the evolution of the sharpness during training. The network is a fully-connected architecture with two hidden layers of width 200, and tanh activations. In Figure 3(a), we train using the mean squared error loss for classification (Hui & Belkin, 2020), encoding the correct class with 1 and the other classes with 0.
```

## Remarks

- The source's Appendix P experiment on the top six eigenvalues trains this network with both losses at four step sizes each; the Figure 3(a) run of Section 3.1 is at a step size small enough that the sharpness stays beneath the threshold throughout.
- The source writes the eigenvectors as `\mathbf{q}_{i}` and the iterates as `\mathbf{x}_{t}`; the wiki writes $\theta_t$.