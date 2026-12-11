---
type: paper
title: "Three Mechanisms of Weight Decay Regularization"
authors: ["Guodong Zhang", "Chaoqi Wang", "Bowen Xu", "Roger Grosse"]
year: 2019
venue: "International Conference on Learning Representations (ICLR)"
arxiv: "1810.12281"
summary: Finds experimentally that weight decay helps networks through three different mechanisms, the first of which is a higher effective learning rate in networks with batch normalization.
review: draft
---

## What it shows

- **Weight decay is more effective than L2 regularization wherever the two differ** (Section 3 and Figure 1): across SGD, Adam and K-FAC on CIFAR-10 and CIFAR-100 with VGG16 and ResNet32, weight decay gave better test accuracy than the equivalent L2 penalty.
- **In networks with batch normalization the effect is the effective learning rate** (Section 4.1): the network's predictions are unchanged when a batch-normalized layer's parameters are scaled, so the penalty cannot constrain the function; weight decay instead lowers the weight norm and raises the effective learning rate, which the source measures over training. Applying the decay only to the batch-normalized layers accounts for most of the generalization benefit, and rescaling the weights of a network trained without decay to match the norms of one trained with it closes almost the whole gap.
- **With K-FAC the decay approximates a Jacobian penalty** (Section 4.2): the squared K-FAC Gauss-Newton norm equals the depth plus one times the squared Frobenius norm of the input-output Jacobian for a linear network with whitened inputs, and K-FAC with weight decay reduces the measured Jacobian norm far more than SGD with weight decay does.
- **With K-FAC the decay also lowers the effective damping** (Section 4.3): a damped second-order method loses its second-order behaviour when the weight norm grows, and weight decay keeps the damping term small.

## Limits

- The three mechanisms are identified from experiments on image classification with VGG16 and ResNet32 on CIFAR-10 and CIFAR-100, with ResNet32 on CIFAR-100 alone for the effective-learning-rate mechanism, and with fully connected networks on MNIST and VGG11 to VGG19 on CIFAR-10 for the Jacobian experiments; the source says it would not be surprised if there are further mechanisms, and does not claim that the three exhaust the effect.
- The equivalence between the K-FAC Gauss-Newton norm and the Jacobian norm is proved for linear networks with whitened inputs; the step to nonlinear networks is measured as a correlation, not proved.
- The paper measures test accuracy; it does not model the training trajectory analytically.
