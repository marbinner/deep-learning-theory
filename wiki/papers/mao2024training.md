---
type: paper
title: "The Training Process of Many Deep Networks Explores the Same Low-Dimensional Manifold"
authors: [Jialin Mao, Itay Griniasty, Han Kheng Teoh, Rahul Ramesh, Rubing Yang, Mark K. Transtrum, James P. Sethna, Pratik Chaudhari]
year: 2024
venue: "Proceedings of the National Academy of Sciences 121(12), e2310002121"
arxiv: "2305.01604"
doi: 10.1073/pnas.2310002121
summary: "Finds in experiments on CIFAR-10 and ImageNet that the predictions of many networks, recorded along training, can be embedded in a few dimensions that keep most of the structure of the distances between them."
review: draft
---

## What it shows

This is an experimental paper about predictions, not about weights. At each recorded moment of training, a network gives a probability to each class for each of $n$ examples. All these probabilities together are one point in the *prediction space*. For CIFAR-10 with its training examples this space has 450,000 dimensions. Two points are compared by the Bhattacharyya distance, averaged over the examples (Eq. 2). All points are then embedded together by a variant of principal component analysis that starts from the matrix of these distances (Eq. 6). Some coordinates count negatively in the squared distance.

- The data for CIFAR-10 are 2,296 training configurations and 151,407 recorded points. They cover six architectures (fully connected, convolutional, residual and attention-based), three optimizers, several batch sizes, weight decay or none, and ten random starts. The data for ImageNet are 792 points from three architectures.
- The *explained stress* is one minus the relative error, in the root of the sum of squares over all pairs, when the centred matrix of distances is replaced by that of the first coordinates (Eq. 8). For the training examples of CIFAR-10 it is 76% with three dimensions and 98% with 50. For the test examples it is 63% and 95%. For ImageNet it is nearly 84% and 96% on training examples.
- Ordinary principal component analysis of the predictions of all CIFAR-10 networks explains 91% of the variance in three dimensions on the training examples and 86% on the test examples (Appendix E.3).
- The architecture is what distinguishes the paths most. The optimizer and its settings matter less. A large and a small residual network have similar paths, and the large one gets further in the same number of steps (Figures 7 and 9).
- Networks of one configuration that were first fitted to random labels and then trained on the true labels join the paths of the others before they reach the end (Appendix E, Figure S.10).
- With synthetic data the dimension is also low when the inputs have no preferred directions. The authors believe that it comes from the structure of typical data and from the fact that networks usually start near the same prediction, equal probability for all classes (Discussion and Appendix F).

## Limits

- The paper has no theorem on the dimension. Its one theorem says that the embedding keeps all distances exactly if all coordinates are kept (Theorem 1, Appendix D.1).
- The findings do not carry over to weights. The authors checked that the weights along paths of one configuration from different random starts "do not lie in a low-dimensional linear subspace". They also explain that neither space being low-dimensional implies it for the other (Discussion).
- The explained stress is computed from a sum over all pairs of points. It does not bound how far a single point lies from the first few dimensions.
- The percentages are for all runs embedded together. The networks had 0.3 to 43.9 million parameters on CIFAR-10, and the paper gives no law for how the number of dimensions depends on the size of the network.
- Of 3,120 configurations that were started on CIFAR-10, those that failed to train were left out (Appendix C).
