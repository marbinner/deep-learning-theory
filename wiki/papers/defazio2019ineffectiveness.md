---
type: paper
title: "On the Ineffectiveness of Variance Reduced Optimization for Deep Learning"
authors: [Aaron Defazio, Léon Bottou]
year: 2019
venue: "Advances in Neural Information Processing Systems 32 (NeurIPS 2019)"
arxiv: "1812.04529"
summary: Reports that SVRG and streaming variance-reduced variants fail to reduce gradient variance or speed up training of modern convolutional networks, and examines why.
review: draft
---

## What it shows

- Defines the SVRG update, which replaces the stochastic gradient by a control variate using a snapshot point and its full gradient (Section 1, Equation (1)), and discusses how data augmentation, batch normalization, dropout, iterate averaging and snapshot intervals complicate its application (Sections 2 and 4).
- Measures the ratio of the SVRG gradient variance to the SGD gradient variance on CIFAR-10 for LeNet-5, ResNet-18, ResNet-110 and DenseNet-40-36: the ratio is below one for LeNet during the initial phase of convergence, but above one for the majority of each epoch on the DenseNet and ResNet-110 models before the first learning-rate reduction (Section 3 and Figure 2).
- Compares SGD, SVRG and the streaming method SCSG on CIFAR-10 and ImageNet; SVRG converges slightly faster on LeNet but is a little slower than SGD on ResNet-18 on ImageNet and DenseNet on CIFAR-10, and SCSG performs worst (Section 8 and Figure 5).
- Reports that starting SVRG after 0, 20, 40, 60 or 80 epochs of SGD on ImageNet gives no improvement in test accuracy for ResNet-50, and likewise for DenseNet-169 fine-tuned from epochs 60 and 80 (Section 9 and Figure 6).
- Attributes the lack of variance reduction to the snapshot becoming out of date as the iterate moves quickly on larger models, rather than to a larger measured curvature, and finds only a small improvement with the smooth ELU activation (Section 5).

## Limits

- The experiments are on convolutional image classifiers (LeNet, ResNet and DenseNet on CIFAR-10 and ImageNet) with standard deep-learning training methods; the authors write that their negative results do not rule out stochastic variance reduction on deep-learning problems and suggest adaptive, meta-level or hybrid uses such as combinations with AdaGrad or Adam (Conclusion).
- The measurements of gradient variance use one pass over the full dataset and still contain noise from data augmentation; transform locking and batch-norm resets were used to favour SVRG (Section 3).
