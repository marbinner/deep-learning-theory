---
type: paper
title: "AdaBelief Optimizer: Adapting Stepsizes by the Belief in Observed Gradients"
authors: [Juntang Zhuang, Tommy Tang, Yifan Ding, Sekhar Tatikonda, Nicha Dvornek, Xenophon Papademetris, James S. Duncan]
year: 2020
venue: "Advances in Neural Information Processing Systems 33 (NeurIPS 2020)"
arxiv: "2010.07468"
summary: Proposes AdaBelief, an Adam variant that divides the momentum by the root of the moving average of the squared deviation of the gradient from that average.
review: draft
---

## What it shows

- Proposes [[AdaBelief]], which modifies [[Adam]] in one place without extra parameters: the step in each coordinate is divided by the square root of the exponential moving average of the squared deviation of the gradient from its own moving average, in place of Adam's moving average of the squared gradient (Algorithm 2).
- Reads that moving average of the squared deviation as the variance of the gradient around its prediction: viewing the moving average of the gradient as the prediction, a gradient far from its prediction gives a small step and one close to it a large step (Section 1, Section 2.2).
- Proves, for the variant without the bias correction, a regret bound of order the square root of the number of steps on online convex problems with a convex feasible set of bounded diameter, bounded gradients, and the per-coordinate average of the squared deviation bounded away from zero and non-decreasing (Theorem 2.1), and a convergence rate of order the logarithm of the number of steps divided by its square root for the average squared gradient norm in non-convex stochastic optimization under unbiased gradient noise with bounded variance and that average non-decreasing (Theorem 2.2).
- Reports empirically that AdaBelief achieves fast convergence on CIFAR-10/100 with VGG11, ResNet34 and DenseNet121, 70.08% top-1 accuracy on ImageNet with ResNet18 using decoupled weight decay, the lowest perplexity among the compared optimizers on Penn Treebank with 1-, 2- and 3-layer LSTMs, and the lowest FID scores in training WGAN and WGAN-GP on CIFAR-10, while several recent adaptive optimizers fail (Sections 3 and 3.1).

## Limits

- The convergence theorems are stated for the algorithm without the bias correction, and both assume the per-coordinate average of the squared deviation is non-decreasing, which the source notes requires an element-wise maximum against the previous iterate in code; the algorithm of Appendix A makes that maximum an optional AMSGrad-style branch.
- The claim of fast convergence with the generalization of SGD rests on the experiments reported in the paper; the bounds are worst-case and the source itself says they may be loose.
