---
type: paper
title: "Spectrally-normalized margin bounds for neural networks"
authors: [Peter L. Bartlett, Dylan J. Foster, Matus Telgarsky]
year: 2017
venue: "Advances in Neural Information Processing Systems 30 (NIPS 2017)"
arxiv: "1706.08498"
summary: A margin-based multiclass generalization bound for neural networks that scales with the product of the spectral norms of the weight matrices divided by the margin.
review: draft
---

## What it shows

- States a multiclass margin bound for a feedforward network whose nonlinearities are fixed: the classification error of every network with a given set of weight matrices is bounded, with high probability, by its empirical margin risk plus a term that scales with the spectral complexity of the network over the margin, where the spectral complexity is the product of the spectral norms of the weight matrices times a correction factor that sums, over the layers, the $(2,1)$-norms of the differences of the transposed weight matrices from reference matrices. The bound has no explicit dependence on the number of layers or nodes outside log factors. See [[A spectral-norm bound controls the margin error of a network]].
- The bound is derived through the empirical Rademacher complexity of the class of margin-loss functions, which the paper upper bounds with a Dudley entropy integral over covering numbers; the layer-wise induction through the spectral norms replaces a direct Rademacher analysis that would pay a factor of $\sqrt{k}$ in the number of classes. See [[A spectral-norm bound controls the margin error of a network]].
- Lower bound: by reduction to the linear case, the Rademacher complexity of the class of ReLU networks with scalar output and every non-output dimension at least 2 whose spectral norms multiply to at most a radius is at least a constant times the norm of the data matrix times that radius, so the product of spectral norms is the right dependence for such classes. See [[A Rademacher lower bound for ReLU networks scales with the product of spectral norms]].
- Empirically, on AlexNet trained with SGD on MNIST and CIFAR-10 with original and random labels, the bound, the Lipschitz constants (the product of the spectral norms of the weight matrices) and the excess risks are all in direct correlation: random labels make CIFAR-10 and MNIST much more difficult, random-MNIST is as hard as random-CIFAR-10, and weight decay does not significantly change the margins or the generalization. The paper reads this as evidence that SGD selects predictors whose complexity scales with the difficulty of the task.
- The paper leaves open whether Theorem 1.1 can be proved solely via Rademacher complexity, with no invocation of covering numbers.

## Limits

The bound is stated for feedforward networks with fixed nonlinearities, and the correction factor beyond the product of spectral norms is specific to the proof. The lower bound covers ReLU networks with a scalar output and at least two units in every non-output dimension, the input dimension and every hidden dimension. The empirical study of the correlation between the bound, the Lipschitz constants and the excess risks is on two image datasets (cifar10 and mnist) with one architecture and one optimizer; cifar100 enters only a separate comparison of margin distributions.