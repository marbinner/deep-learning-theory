---
type: result
summary: With the data, the architecture and the algorithm fixed, widening a fully connected network scales the bulk of its Hessian spectrum and leaves the number and size of the large eigenvalues unchanged.
rigor: empirical
provenance: published
source: "[[sagun2017empirical]]"
locator: "Section 3.2 and Figure 3"
assumes: ["[[Hessian measured at an iterate on the full-batch loss]]", "[[The full Hessian, not a block of it or a Gauss-Newton approximation]]"]
unreported: [data, target, initialization, algorithm]
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

Four fully connected networks trained on the same 1,000 examples of MNIST, with 10, 30, 50 and 70 hidden units, at the same step size and for the same number of iterations, end at points whose Hessian spectra have the same right edge: the largest 120 eigenvalues keep their shape as the number of parameters grows, and only the bulk scales with it.

```quote
For the right edge of the spectrum (that is, for the large positive eigenvalues), the shape of the plot remains invariant as the number of parameters increase (Figure 3).
```

## Method

The training set is 1,000 examples drawn from MNIST and held fixed. Each of the four networks has one hidden layer of a different width and is trained by full-batch gradient descent with the same step size and the same number of iterations. The exact Hessian is computed at the end of training, through Hessian-vector products to machine precision, and its largest 120 eigenvalues are plotted in increasing order. The source does not say what the loss is, how the weights are initialized or which learning rate is used.

## Remarks

- The paper's account of why is a rank argument rather than a measurement: near a minimum the Hessian is approximated by a sum of rank-one matrices, one per training example, so a network with more parameters than the training set has examples carries at least that many more trivial eigenvalues, and widening the network adds only to those.
- This is one dataset, one architecture family and one stopping point. The source does not report a second data set or a second width range, so the invariance is stated here for the runs it made.
- [[The Hessian spectrum of a deep network is a dense bulk plus a few isolated outliers]] reports the same division of labour at the scale of VGG11, where the concentration of eigenvalues at zero is attributed to the number of parameters being large next to the number of training examples.