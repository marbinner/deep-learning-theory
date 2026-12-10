---
type: paper
title: "Batch Normalization: Accelerating Deep Network Training by Reducing Internal Covariate Shift"
authors:
  - Sergey Ioffe
  - Christian Szegedy
year: 2015
venue: "Proceedings of the 32nd International Conference on Machine Learning, PMLR 37:448–456"
arxiv: "1502.03167"
summary: Introduces batch normalization, which standardizes each activation over the mini-batch and rescales it with learned gain and shift, and reports that it speeds up training and allows much higher learning rates on ImageNet.
review: draft
---

## What it shows

- It defines the batch normalizing transform: for each scalar activation over a mini-batch, subtract the mini-batch mean, divide by the mini-batch standard deviation, and apply a learned scale and shift (Algorithm 1, Section 3). The transform is differentiable and its statistics take part in backpropagation.
- At inference the normalization uses population estimates of the mean and variance, the variance taken as the unbiased estimate over the training mini-batches, rather than the statistics of the mini-batch; moving averages of those statistics are mentioned as a way to track the accuracy of the model during training (Section 3.1).
- On ImageNet, a batch-normalized Inception network reaches the accuracy of the original in less than half the training steps; with a learning rate five times larger it needs 14 times fewer steps, and with a learning rate thirty times larger it reaches 74.8% top-1 validation accuracy after $6 \times 10^6$ steps (Section 4.2.2, Figure 3).
- A batch-normalized Inception trained with sigmoid activations reaches 69.8% top-1 validation accuracy, while the same network without batch normalization never gets above 1/1000 (Section 4.2.2).
- It reports that batch normalization has a regularizing effect, so that dropout can be removed or reduced (Section 3.4).

## Limits

The paper gives no theorem. Its account of why batch normalization helps — that it reduces internal covariate shift — is the motivation it starts from, not a result it establishes: [[santurkar2018how]] measure the shift and find it no smaller with batch normalization. The ImageNet comparisons change several training settings at once (the learning rate, dropout, weight decay, the learning-rate decay and the input distortions, Section 4.2.1), so the reported speed-up is not attributable to batch normalization alone. The sigmoid comparison changes the activation function and adds batch normalization together.
