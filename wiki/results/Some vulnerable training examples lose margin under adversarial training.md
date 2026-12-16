---
type: result
summary: "On CIFAR-10, under one adversarial-training update from two pretrained ResNet-18 models, the margins of 28.8% and 29.4% of vulnerable training examples shrink instead of grow."
rigor: empirical
provenance: published
source: "[[xu2023exploring]]"
locator: "Section 4.2 and Figure 3"
assumes: ["[[CIFAR-10]]", "[[Adversarial training]]", "[[Projected gradient descent adversary]]"]
unreported: [initialization, objective, regime]
shows: []
quantity: ["[[Decision-boundary margin]]", "[[Speed of the decision boundary]]"]
uses: []
models: []
architectures: ["[[Convolutional networks]]"]
about: ["[[Robust overfitting]]"]
review: draft
---

Train a ResNet-18 with group normalization on [[CIFAR-10]] by [[adversarial training]] against a ten-step [[projected gradient descent adversary]] in an $\ell_\infty$ ball of radius $8/255$, starting from two pretrained models: one trained naturally, with $85\%$ clean accuracy and $0\%$ robust accuracy, and one partially adversarially trained, with $75\%$ clean accuracy and $42\%$ robust accuracy under a 20-step attack. From each pretrained model, run one iteration of adversarial training on a batch of training data and compute, for the correctly classified training examples, their [[Decision-boundary margin|decision-boundary margin]] and the [[Speed of the decision boundary|speed of the decision boundary]]. Among the examples whose margin is smaller than $8/255$, $28.8\%$ have negative speed on the naturally pretrained model and $29.4\%$ on the adversarially pretrained model. The source reports that on both models the decision boundary moves closer to a significant proportion of vulnerable training examples even though the update is computed on them.

```quote
Figure 3: Margin-speed plot of AT on a training batch. Among points with margins smaller than $\frac{8}{255}$, there are $28.8\%$ and $29.4\%$ points with negative speed on each pretrained model.
[...]
We can observe that on both pretrained models, the decision boundary has negative speed w.r.t. a significant proportion of non-robust points with $R(x_{i})<\frac{8}{255}$. That is, the margins of many vulnerable points decrease during adversarial training even though the current update of the model is computed on these points, which counteracts the objective of robust training.
```

## Method

The margin is the distance in input space to the decision boundary, computed with the Fast Adaptive Boundary attack, and the speed is evaluated from the closed-form expression of Proposition 3 of the source at the closest boundary point for the same update; the source replaces batch normalization by group normalization so that the decision boundary does not change between training and evaluation. The two pretrained models differ in how they were trained, and the source runs one adversarial-training iteration on one batch of training data for each.

## Remarks

- The measurement of this result is at two fixed pretrained checkpoints and one update, not a comparison across the training run, and the source does not test whether negative speed or a shrinking margin predicts when robust test error begins to rise.
- The source normalizes the speed values so that the maximum absolute value is one for the plot; the percentages of negative speed do not depend on that scaling.
- The source proposes Dynamics-Aware Robust Training (DyART), which directly increases small margins, and reports that it reduces the proportion of negative speed among small-margin points on the same pretrained models ([[xu2023exploring]], Section 6.2).
