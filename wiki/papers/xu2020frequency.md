---
type: paper
title: "Frequency Principle: Fourier Analysis Sheds Light on Deep Neural Networks"
authors: [Zhi-Qin John Xu, Yaoyu Zhang, Tao Luo, Yanyang Xiao, Zheng Ma]
year: 2020
venue: "Communications in Computational Physics 28(5), 1746-1767"
arxiv: "1901.06523"
doi: 10.4208/cicp.OA-2020-0085
summary: Names and demonstrates the frequency principle, that networks fit target functions from low to high frequencies, on synthetic data and on MNIST and CIFAR-10, and gives an idealized analysis for tanh networks.
review: draft
---

## What it shows

- Defines the response frequency of a learned mapping through its non-uniform discrete Fourier transform, and defines the relative error at each frequency.
- On a one-dimensional target $\sin(x) + \sin(3x) + \sin(5x)$, a tanh network reduces the relative error at the lowest peak first, then at the next, then at the highest.
- On MNIST and CIFAR-10, using a projection onto the first principal direction and a Gaussian filtering of low and high frequencies, the low-frequency part converges faster than the high-frequency part. The experiments cover tanh and ReLU networks, fully connected networks, convolutional networks and VGG16, and mean squared error and cross-entropy loss.
- For a one-hidden-layer tanh network, proves that sufficiently near the zero initialization the gradient of the loss at a lower frequency dominates the gradient at a higher frequency, and that, when the target has only these two frequencies, the lower-frequency loss then decreases faster.
- Argues that this low-frequency bias explains good generalization when the target's power is concentrated at low frequencies, and poor generalization on a parity function whose power is concentrated at high frequencies.

## Limits

The theorems concern a one-hidden-layer tanh network near the zero initialization, not the trained deep networks of the experiments. The real-data evidence is experimental, and the generalization discussion is an interpretation of that evidence.