---
type: paper
title: "Understanding the Generalization Benefit of Normalization Layers: Sharpness Reduction"
authors: [Kaifeng Lyu, Zhiyuan Li, Sanjeev Arora]
year: 2022
venue: "Advances in Neural Information Processing Systems 35 (NeurIPS 2022)"
arxiv: "2206.07085"
summary: "Shows that gradient descent with weight decay on a scale-invariant loss enters the edge of stability and then follows a sharpness-reduction flow, and that with batch normalization the limit is the minimum-norm interpolant."
review: draft
---

## What it shows

- For a scale-invariant loss and gradient descent with weight decay, the effective learning rate of the direction on the unit sphere grows until the iteration reaches the edge of stability, where the sharpness equals twice the inverse of that rate.
- Under assumptions of a local minimizer manifold with a maximal-rank Hessian, a unique top eigenvalue and a perturbed initialization, the trajectory of the normalized parameters tracks a sharpness-reduction flow on the manifold that decreases the spherical sharpness.
- In linear regression with batch normalization, the flow converges to the minimizer of the spherical sharpness, and its coefficients solve the minimum-$\ell_2$-norm interpolation problem, although the mechanism is the sharpness reduction and not the weight decay directly.
- Experiments on VGG-11 and ResNet-20 with batch normalization on CIFAR-10 and on matrix completion show the spherical sharpness falling while the test accuracy rises, and ablations show that removing either the normalization or the weight decay removes the effect.

## Limits

- The theory needs weight decay: the paper states that without it the analysis of Arora et al. guarantees convergence in the stable regime, and the ablation shows the sharpness-reduction effect disappears.
- The main theorem assumes a unique top Hessian eigenvalue on the minimizer manifold; the paper says the multiplicity case is left to future work.
- The initialization is smoothed by a random perturbation of the direction; a special bad direction may not lead to the bias.
- The results are for full-batch gradient descent; the paper names stochastic gradient descent as a necessary next step.