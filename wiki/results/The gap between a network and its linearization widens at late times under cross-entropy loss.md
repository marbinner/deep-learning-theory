---
type: result
summary: "In reported cross-entropy experiments, logits of a deep tanh network grow indefinitely late in training and the gap to the linearization widens if the models deviated earlier."
rigor: empirical
provenance: published
source: "[[lee2019wide]]"
locator: "Section 3, Figure S4"
assumes: ["[[Cross-entropy loss]]", "[[Binary CIFAR classification task]]"]
unreported: [initialization, algorithm, regime]
frameworks: ["[[Neural tangent kernel]]"]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Finite-width corrections]]"]
review: draft
---

In the experiments of [[lee2019wide]] on binary CIFAR classification with a fully connected hyperbolic tangent network of depth $L=4$ and the [[Cross-entropy loss|cross-entropy loss]], the linearized model and the network are compared across training. For the softmax output, some logits grow indefinitely at late times, unlike the squared-loss case in which logits converge to their targets. The error between the network and its linearized version becomes much worse at late times when the two models deviate significantly before the logits enter their late-time steady-growth regime: for narrower networks a large early deviation can lead to a significantly large late-time logit deviation, while as the network becomes wider the logit deviation appears at a later point in training.

```quote
For cross-entropy loss with softmax output, some logits at late times grow indefinitely, in contrast to MSE loss where logits converge to target value. The error between original and linearized model for cross entropy loss becomes much worse at late times if the two models deviate significantly before the logits enter their late-time steady-growth regime (See Figure S4).
```

## Method

The source trains the network and its linearization on binary CIFAR classification with cross-entropy loss and compares the logits across training; Figure S4 displays the logit deviation for narrower and wider networks, and the caption states that wider networks deviate at a later point in training.

## Remarks

- This is an empirical observation about one architecture and loss; it does not identify a first step at which the deviation begins and does not give a rule depending only on initialization quantities.
- The source notes that the squared-loss experiments do not show this late-time logit divergence.
