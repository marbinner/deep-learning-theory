---
type: paper
title: "Influence Functions in Deep Learning Are Fragile"
authors: [Samyadeep Basu, Philip Pope, Soheil Feizi]
year: 2021
venue: International Conference on Learning Representations (ICLR) 2021
arxiv: "2006.14651"
summary: An empirical study of first-order influence estimates against leave-one-out retraining in deep networks, reporting that depth, width, regularization and the test example all change the accuracy.
review: draft
---

## What it shows

- Compares the first-order influence estimate with the change in loss from retraining the model without an example, measured by Pearson and Spearman rank correlation, on Iris, MNIST, CIFAR-10, CIFAR-100 and ImageNet, with feed-forward networks, a small convolutional network, LeNet, VGG networks and ResNets (Section 5).
- Reports that on Iris the rank correlation is 0.97 for a depth-one, width-five network trained with a weight-decay term, and 0.508 without it, where the Hessian is singular and a damping term is added (Section 5.1, Figure 1).
- Reports that the correlation falls as the network gets deeper and as it gets wider, and that the top eigenvalue of the Hessian rises with depth (Sections 5.1 and 5.3, Figures 1 and 2, Table 1).
- Reports that with weight decay on a small convolutional network trained on 10% of MNIST the estimate is accurate on the most influential training points, that it is much worse for training points at the 30th percentile of the influence distribution, and that without weight decay it is poor for both sets (Section 5.2, Figure 3).
- Reports that the correlation ranges from 0.92 to 0.38 across test examples for that network, and that the choice of test example has a substantial effect in the deeper architectures too (Sections 5.2 and 5.3).
- Reports that the stochastic estimate of the inverse-Hessian vector product is slightly less accurate than the exact one, and that on ImageNet the correlation with retraining is below 0.15 for two test examples (Sections 5.1 and 5.4, Figure 11).
- Reports preliminary group-influence results in which the correlation is 0.01 to 0.21 for ResNet-18 on MNIST and 0.01 to 0.18 on CIFAR-100 (Appendix 9.11).

## Limits

The study is empirical and its ground truth is retraining from the trained parameters, not from scratch; the paper checks the two against each other on its settings (Section 6, Figure 5). Accuracy is measured on the top influential training points, where it is best, and on a set at the 30th percentile. The paper says precise reasons for the differences across architectures are difficult to establish, and offers loss-landscape geometry and the tuning of the weight-decay strength as hypotheses (Section 5.3). The estimates it tests are the first-order one of [[koh2017understanding]] with a damped or stochastically estimated inverse Hessian; it does not test other attribution methods.