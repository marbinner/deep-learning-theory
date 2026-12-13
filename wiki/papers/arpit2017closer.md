---
type: paper
title: "A Closer Look at Memorization in Deep Networks"
authors: [Devansh Arpit, Stanisław Jastrzębski, Nicolas Ballas, David Krueger, Emmanuel Bengio, Maxinder S. Kanwal, Tegan Maharaj, Asja Fischer, Aaron Courville, Yoshua Bengio, Simon Lacoste-Julien]
year: 2017
venue: "Proceedings of the 34th International Conference on Machine Learning (ICML 2017)"
arxiv: "1706.05394"
summary: Compares training on real and randomly labelled data, and reports that networks learn simple patterns before memorizing noise and that some regularizers slow memorization without hurting clean accuracy.
review: draft
---

## What it shows

- Defines the effective capacity of a learning algorithm as the set of hypotheses it can reach on some dataset, and argues that it depends on the data and not only on the architecture and optimizer.
- Reports qualitative differences between training on real and on random data: examples differ more in difficulty on real data, and the loss sensitivity is concentrated on a few examples on real data but spread over most examples on random data. See [[Training on random labels differs qualitatively from training on real labels]].
- Shows that for datasets with 20% to 80% random labels the network reaches its best validation accuracy on the clean set before it fits the training set, and that the critical sample ratio rises as the network moves from fitting real labels to fitting noise. See [[Networks learn simple patterns before fitting random labels]].
- Reports that dropout, input dropout, input and hidden Gaussian noise, weight decay and dropout with adversarial training change the training accuracy on random labels by different amounts, that for dropout the best validation accuracy on clean data stays roughly the same, and that dropout is the most effective. See [[Regularization can slow memorization without hurting clean accuracy]].

## Limits

The experiments use two-layer multilayer perceptrons on MNIST and small AlexNet-style convolutional networks on CIFAR-10, with the listed regularizers and ranges. The paper does not give a formal definition of memorization and does not prove why gradient-based training behaves differently on real and random data.