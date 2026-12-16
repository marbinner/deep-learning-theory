---
type: paper
title: "Spherical Motion Dynamics: Learning Dynamics of Neural Network with Normalization, Weight Decay, and SGD"
authors: ["Ruosi Wan", "Zhanxing Zhu", "Xiangyu Zhang", "Jian Sun"]
year: 2020
venue: "arXiv preprint"
arxiv: "2006.08419"
summary: Proves that the norm of a scale-invariant weight under SGD or momentum SGD with weight decay converges to an equilibrium value, and that the angular update converges to a value set by the learning rate and the decay.
review: draft
---

## What it shows

- **The weight norm reaches an equilibrium and converges to it linearly** (Theorem 1 for SGD, Theorem 2 for SGD with momentum): for a scale-invariant weight trained by SGD with weight decay, if the squared norm of the unit gradient has a locally constant conditional mean, bounded conditional variance and a lower bound, then the squared weight norm converges in mean square to an equilibrium value of order the fourth root of the learning rate over the decay strength, at a geometric rate set by the product of the learning rate and the decay strength; with momentum the equilibrium value and the rate carry the momentum parameter.
- **The angular update converges to a value fixed by the hyperparameters** (Theorem 3): with the variance of the squared unit gradient norm set to zero for SGD (or of the adjusted momentum quantity for momentum SGD), the angle between successive weight vectors tends to the square root of twice the learning rate times the decay strength for SGD, and to the square root of twice that product divided by one plus the momentum parameter for momentum SGD, so the effective progress per step in equilibrium depends only on the learning rate, weight decay and momentum.
- **The equilibrium can be reached long before the loss converges** (Section 1 and Appendix B.1): the assumptions require the squared unit gradient norm to be locally steady rather than zero, and the paper reports synthetic simulations and ResNet50 experiments on ImageNet and MSCOCO where the predicted weight norm and angular update track the observed ones.

## Limits

- The theorems are about the scale-invariant weight of one normalized layer, with the gradient noise conditions assumed rather than derived from data, architecture or loss; the paper says the analysis of the modified momentum quantity is left to future work.
- The angular update convergence proof sets the variance of the squared unit gradient norm to zero for SGD (and of the adjusted momentum quantity for momentum SGD), and the paper says its bounds from Theorems 1 and 2 (Eqs. (17) and (20)) are not tight enough to estimate the variance of the angular update in general, leaving that gap to future work.
- The experiments are on convolutional vision models (ResNet50, Mask R-CNN with ResNet50, MobileNetV2 and ShuffleNetV2+) on ImageNet and MSCOCO; the paper reports no transformer or language-model experiment.
