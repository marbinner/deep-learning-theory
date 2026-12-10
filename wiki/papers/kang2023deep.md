---
type: paper
title: "Deep Neural Networks Tend To Extrapolate Predictably"
authors: [Katie Kang, Amrith Setlur, Claire Tomlin, Sergey Levine]
year: 2024
venue: "International Conference on Learning Representations (ICLR) 2024"
arxiv: "2310.00873"
summary: Observes across eight datasets that as inputs move further out of distribution, network predictions move towards the optimal constant solution, the input-independent prediction that minimizes the training loss.
review: draft
---

## What it shows

- States the "reversion to the optimal constant solution" hypothesis: as the likelihood of an input under the training distribution falls, the network's prediction tends to approach the constant prediction that minimizes the training loss without observing the input (Section 3.1).
- Reports the trend across eight datasets, including CIFAR10, ImageNet, OfficeHome and WILDS Amazon, with natural and synthetic distribution shifts, three losses (cross entropy, mean squared error and Gaussian negative log-likelihood) and both convolutional networks and transformers (Section 3.2 and Figure 3).
- Reports that the distance between the prediction and the constant solution falls as the out-of-distribution score rises, measured by a discriminator trained to separate the training and evaluation datasets.
- Reports that out-of-distribution representations have smaller norm in later layers and overlap less with the row space of the following weight matrix, so that the output is dominated by the accumulated biases (Section 4.1 and Figure 4).
- Proves, for deep homogeneous ReLU networks trained by gradient flow on the exponential loss in a binary classification setting, bounds on the feature norms of the training and out-of-distribution distributions (Proposition 4.1 and Theorem 4.1), and shows that the learned final bias is proportional to the sum of the labels of the margin points (Proposition 4.2).
- Reports that the phenomenon fails for adversarial inputs and for a UTKFace model evaluated on inputs with impulse noise (Appendix A).

## Limits

- The reversion is a hypothesis supported by observation; the paper does not characterize when it holds or how far from the training distribution it begins.
- The theorems are for deep homogeneous ReLU networks with the exponential loss in a binary classification problem, and they bound the feature norms and the magnitude of the output on the out-of-distribution distribution, and relate the learned bias to the margin points, rather than deriving the reversion itself.
- The eight datasets are image and text classification and regression tasks; the paper reports no experiment on a periodic target.
