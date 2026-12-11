---
type: paper
title: "SNIP: Single-shot Network Pruning based on Connection Sensitivity"
authors: [Namhoon Lee, Thalaiyasingam Ajanthan, Philip H. S. Torr]
year: 2019
venue: International Conference on Learning Representations (ICLR) 2019
arxiv: "1810.02340"
summary: Prunes a network once at initialization by scoring each connection by the change in loss when it is removed, and reports sparse subnetworks that train to the accuracy of the dense network on MNIST.
review: draft
---

## What it shows

- Introduces connection sensitivity, the normalized magnitude of the derivative of the loss with respect to a multiplicative connection indicator, and uses it to keep the connections with the highest scores at initialization.
- Scores the connections with one mini-batch of training data and one forward-backward pass, so that no pretraining and no pruning schedule are needed.
- On LeNet-300-100 and LeNet-5-Caffe for MNIST, prunes 98% and 99% of the weights at initialization with test errors of 2.4% and 1.1%, against 1.7% and 0.9% for the dense networks.
- Reports that the batch size used to compute the score changes which connections are kept, and that larger batches give lower error, which the authors read as evidence that the retained connections are specific to the task.
- Extends the experiments to convolutional, residual and recurrent networks on MNIST, CIFAR-10 and Tiny-ImageNet.

## Limits

- The paper does not compare against magnitude pruning at initialization, and its comparisons are mostly against methods that prune after training.
- The sparsity is imposed per network, and the paper does not report whether the score collapses an entire layer at high sparsity; later work reports that it does.
