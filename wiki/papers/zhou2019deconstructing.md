---
type: paper
title: "Deconstructing Lottery Tickets: Zeros, Signs, and the Supermask"
authors: [Hattie Zhou, Janice Lan, Rosanne Liu, Jason Yosinski]
year: 2019
venue: Advances in Neural Information Processing Systems 32 (NeurIPS 2019)
arxiv: "1905.01067"
summary: Ablates the lottery ticket procedure and finds that the signs of the initial weights, and not their magnitudes, are what make a reinitialized winning ticket train; masks alone can give above-chance accuracy without training.
review: draft
---

## What it shows

- Varies the mask criterion, the treatment of kept weights, and the treatment of pruned weights in the lottery ticket procedure on a fully connected network for MNIST and Conv-2/4/6 for CIFAR-10.
- Finds that reinitializing the kept weights while preserving their original signs lets the network train, with the signed-constant variant showing no significant difference from rewinding to the original initialization.
- Finds that freezing pruned weights at zero performs better than freezing them at their initial values, and interprets masking as a form of training.
- Introduces supermasks: masks applied to an untrained, randomly initialized network that give far better than chance accuracy, up to 86% on MNIST and 41% on CIFAR-10 with signed constant weights.
- Trains masks directly and reaches up to 95.3% on MNIST and 65.4% on CIFAR-10 without changing the underlying weights.

## Limits

The experiments use the same small vision networks as the original lottery ticket work. The authors say that extending the experiments to larger datasets and deeper models is left for future work, and note that the original lottery ticket algorithm is reported not to generalize to ResNet on ImageNet.
