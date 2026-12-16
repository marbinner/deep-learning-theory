---
type: result
summary: "During the first 4,000 iterations of ResNet-20 training on CIFAR-10, gradient magnitude, accuracy, weight magnitude, sign changes and distance from initialization pass through three sub-phases."
rigor: empirical
provenance: published
source: "[[frankle2020early]]"
locator: "Section 4 and Figure 3"
assumes: ["[[CIFAR-10]]", "[[Stochastic gradient descent with momentum]]"]
unreported: [initialization, objective]
architectures: ["[[Convolutional networks]]"]
about: ["[[Finding a trainable subnetwork early]]", "[[Early phase of training]]"]
review: draft
---

During the first 4,000 iterations (ten epochs) of ResNet-20 training on [[CIFAR-10]] with [[Stochastic gradient descent with momentum|stochastic gradient descent with momentum]], gradient magnitude, evaluation accuracy, average weight magnitude, the fraction of weights that change sign, and distance from initialization pass through three sub-phases: first a short phase of very large gradients and rapid change; second, about 500 iterations in which accuracy and weight magnitudes rise quickly, signs change, and gradient magnitude reaches a minimum before settling; third, all these quantities continue to change in the same direction but decelerate. The source reports that evaluation accuracy reaches 55% by the end of the first epoch (400 iterations), more than halfway to its final 91.5%, and approaches 80% by 2,000 iterations (Section 4 and Figure 3).

```quote
During the first 4000 iterations of training, we observe three sub-phases.
In the first phase, lasting only the initial few iterations, gradient magnitudes are very large and, consequently, the network changes rapidly.
In the second phase, lasting about 500 iterations, performance quickly improves, weight magnitudes quickly increase, sign differences from initialization quickly increase, and gradient magnitudes reach a minimum before settling at a stable level.
Finally, in the third phase, all of these quantities continue to change in the same direction, but begin to decelerate.
```

## Method

The source records telemetry from ResNet-20 on CIFAR-10 over the first 4,000 iterations (10 epochs): evaluation accuracy and loss, average weight magnitude, the percentage of weights that change sign from initialization, the values of ten randomly selected weights, gradient magnitude, and the distance and cosine similarity of the weights from initialization and from the final weights. The figure aggregates the runs over different random seeds as the source states for its experiments. The source trains with weight decay and data augmentation but does not name the loss, so `objective` is listed as unreported; it does not state the initialization distribution, so `initialization` is listed as unreported.

## Remarks

- The observation describes the trajectory of simple statistics; it does not show that any one of them identifies a mask whose subnetwork matches the dense network. The source cites the rapid change of these statistics only as context for why early weights matter.
- The source reports qualitatively similar behavior for its other vision networks in Appendix B (Figure A3).
