---
type: result
summary: "For full-batch gradient descent on a tanh network on a CIFAR-10 subset, each of the top six Hessian eigenvalues rises and plateaus, above the threshold under the squared loss and below it for some lesser eigenvalues under cross-entropy."
rigor: empirical
provenance: published
source: "[[cohen2021gradient]]"
locator: "Appendix P"
assumes: ["[[Gradient descent (definition)]]", "[[Squared loss]]", "[[Cross-entropy loss]]", "[[CIFAR-10]]", "[[A fully connected tanh network on a subset of CIFAR-10]]", "[[PyTorch default initialization]]"]
shows: ["[[Edge of stability]]"]
architectures: ["[[Multilayer perceptron]]"]
unreported: [regime]
about: ["[[Interacting unstable directions]]", "[[Edge of stability]]", "[[Mechanism of the edge of stability]]"]
review: draft
---

Run [[Gradient descent (definition)|full-batch gradient descent]] with a fixed step size $\eta$ on the training objective of a fully connected tanh network with two hidden layers of width $200$, trained on a subset of $5{,}000$ examples from CIFAR-10, monitoring the six largest Hessian eigenvalues. The paper reports that each of the top six eigenvalues rises and then plateaus, and that where it plateaus depends on the loss: with the [[Squared loss|mean squared error]] each eigenvalue rises past $2/\eta$ and plateaus just above that value, while with the [[Cross-entropy loss|cross-entropy loss]] some of the lesser eigenvalues plateau below $2/\eta$.

```quote
Throughout most of this paper, we have studied the evolution of the maximum Hessian eigenvalue during gradient descent. In this appendix, we examine the evolution of the top six eigenvalues. [...] Observe that each of the top six eigenvalues rises and then plateaus. The precise details differ between MSE loss and cross-entropy loss. For MSE loss, each eigenvalue rises past $2/\eta$, and then plateaus just above that value. In contrast, for cross-entropy loss, some of the lesser eigenvalues plateau below $2/\eta$.
```

## Method

The paper monitors the top six Hessian eigenvalues while training the fully connected tanh network of its Section 3 on a $5{,}000$-example subset of CIFAR-10, with cross-entropy loss and mean squared error loss at four step sizes each, and plots their evolution (its Figure 115). The number of eigenvalues it reports on is six, one network, one dataset and eight runs; the paper gives the result as a brief examination in an appendix.

## Remarks

- In this wiki's reading, which neither source states: the plateau of each eigenvalue near $2/\eta$ is the behaviour the [[Central flow of gradient descent|central flow]] of [[cohen2025understanding]] was later built to describe — that flow constrains every eigenvalue at $2/\eta$ from rising above it, and its covariance $C(t)$ is supported in the critical subspace, so its rank is at most the number of eigenvalues at the threshold. Neither source makes the connection: [[cohen2021gradient]] does not mention the central flow or any covariance, and [[cohen2025understanding]] never ties its flow to the top-six-eigenvalue observation of [[cohen2021gradient]].
- The source does not say whether the eigenvalues that plateau together oscillate in a coordinated way, nor which directions the oscillations follow; it reports only the eigenvalue curves.
- The source monitors the top six Hessian eigenvalues of the training loss along the training trajectory, on the $5{,}000$-example subset, and plots their evolution against the iteration count (its Figure 115). Appendix P does not restate the initialization, but the network is the one of its Section 3, whose experimental details Appendix I.1 gives: the default PyTorch initialization, weights sampled i.i.d. from $\text{Uniform}(-1/\sqrt{\text{fan in}},\,1/\sqrt{\text{fan in}})$.
- On [[Mechanism of the edge of stability]]: the problem lists this as the multi-eigenvalue observation a solution must handle — each of the top six eigenvalues rising and plateauing just above $2/\eta$ under the squared loss — so the note fixes, empirically on one network, the behaviour the several-unstable-eigenvalues part of the problem asks about.