---
type: paper
title: "Stochastic Collapse: How Gradient Noise Attracts SGD Dynamics Towards Simpler Subnetworks"
authors: ["Feng Chen", "Daniel Kunin", "Atsushi Yamamura", "Surya Ganguli"]
year: 2023
venue: "37th Conference on Neural Information Processing Systems (NeurIPS 2023)"
arxiv: "2306.04251"
doi:
summary: "Finds sets of weights that every minibatch step preserves, such as networks with a dead or a duplicated neuron, and proves for a diffusion model of SGD when gradient noise draws the weights towards such a set."
review: draft
---

## What it shows

- Definition 3.1, Theorem 3.1, Propositions 3.1 and 3.2: a set of parameters is an invariant set of SGD if the iterates that start in it never leave it, for every batch size, learning rate and sequence of batches. The fixed set of a reflection is invariant if the loss of every single example is symmetric under the reflection near the set. The two main cases are a hidden neuron with zero incoming and outgoing weights (when the activation vanishes at zero) and two hidden neurons of one layer with equal weights ([[The fixed set of a reflection symmetry of every example's loss is preserved by every minibatch step]], [[Dead and duplicated neurons stay so under every minibatch step]]).
- Section 4, Theorem 4.1: for one parameter, in the stochastic differential equation with the mean and the covariance of SGD steps, the noise makes an invariant point attractive if the curvature of the loss plus half the curvature of the diffusion coefficient is positive, and not if it is negative. A maximum of the loss can therefore attract ([[Gradient noise makes an invariant point attractive when half its curvature outweighs the negative curvature of the loss]]).
- Section 4, Theorem 4.2: a sufficient condition for an affine invariant set in any number of dimensions ([[An affine invariant set attracts the diffusion model of SGD if a curvature condition holds in every normal direction]]).
- Section 5, Theorem 5.1: for a network with one scalar hidden neuron, trained by the diffusion model of label-noise gradient descent with the squared loss, the point with both weights zero is attractive if the label noise is large enough against the correlation between inputs and labels.
- Section 5, Figures 3, 4 and 9: a VGG-16 on CIFAR-10 and a ResNet-18 on CIFAR-100, both with GELU activations, have groups of nearly identical neurons after training. A larger learning rate, or more label noise, typically leaves fewer independent neurons ([[Larger learning rates leave fewer independent neurons in trained image classifiers]]).
- Section 6, Theorem 6.1 and Corollary 6.1: an exact solution for a two-layer linear student with label noise. The noise suppresses each mode of the data whose strength is below a threshold ([[Label noise keeps the weak modes of a two-layer linear network from being learned]]).
- Section 6, Figure 6: a longer phase at learning rate 0.1, before a drop to 0.01, gives fewer independent neurons at the drop and a higher test accuracy at the end.

## Limits

- Every statement about attraction is proved for a stochastic differential equation, not for SGD. The source says that this equation "cannot be interpreted as the continuous-time limit of SGD" (Section 4), and names the extension to discrete steps as future work (Section 7). What is proved for SGD itself is the invariance of the sets.
- Discrete steps had been treated before in small models. The source names [[ziyin2022sgd]] for the observation that stochastic gradient descent can converge to a maximum of the loss, and [[ziyin2023type]] as concurrent work (Appendix A).
- "Attractive" means that a start close enough to the set stays close to it for all time with high probability (Definition 4.1). It is a local property. It does not say that training reaches the set from a usual initialization.
- In more than one dimension the condition is only sufficient. The source evaluates it for one scalar hidden neuron and for no larger network.
- The networks were trained with momentum 0.9, weight decay 0.0005 and data augmentation (Appendix J). Weight decay also shrinks unused neurons, and the source reports no run without it. The effect of the batch size does not follow the theory: it changes the number of independent neurons in a complex way, and in the VGG-16 the smallest batch leaves almost all neurons independent (Section 5, Figure 10).
- The formula printed for the stationary distribution of the quartic example does not agree with the threshold stated next to it. [[Gradient noise makes an invariant point attractive when half its curvature outweighs the negative curvature of the loss]] gives the corrected formula.
