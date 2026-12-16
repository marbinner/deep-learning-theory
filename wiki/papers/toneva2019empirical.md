---
type: paper
title: "An Empirical Study of Example Forgetting during Deep Neural Network Learning"
authors: [Mariya Toneva, Alessandro Sordoni, Remi Tachet des Combes, Adam Trischler, Yoshua Bengio, Geoffrey J. Gordon]
year: 2019
venue: "International Conference on Learning Representations (ICLR 2019)"
arxiv: "1812.05159"
summary: Defines a forgetting event, when a correctly classified training example is misclassified at the next update, and finds the counts across examples skewed, stable across seeds and architectures, and useful for pruning.
review: draft
---

## What it shows

- Defines a *forgetting event* as a training example going from correctly classified to misclassified between two consecutive SGD updates, counted at the presentations of the example in its minibatches, and an *unforgettable* example as one that is learnt at some point and never forgotten afterwards. See [[Forgetting event]].
- The distribution of forgetting events across examples is strongly skewed: examples common to five seeds that are never forgotten number 91.7% of the MNIST training set, 75.3% of permuted MNIST and 31.3% of CIFAR-10, and 7.62% of CIFAR-100. See [[The share of unforgettable examples falls as the task grows harder]].
- The per-example counts are stable: the average Pearson correlation of the counts between two random seeds is 89.2%, the counts of two sets of five seeds correlate at 97.6%, and a control in which the gradient updates are shuffled instead of applied in order produces at most two forgetting events per example. See [[Forgetting counts are stable across seeds and runs]].
- The orderings transfer between architectures: the ranking by forgetting counts on CIFAR-10 stabilizes after about 75 epochs, the unforgettable examples retrieved by a two-convolutional-layer network largely agree with those of a ResNet18, and a WideResNet trained on data pruned by the ResNet18 ordering still performs near optimally with 30% of the dataset removed. See [[Forgetting orderings transfer across architectures and epochs]].
- Frequently forgotten examples carry noisy or atypical labels: with 20% of CIFAR-10 labels randomized, the most forgotten examples are the noisy ones, no noisy example is unforgettable, and the same examples forget much more under the noisy label than under the true one. See [[Noisy labels concentrate the forgetting]].
- The count of forgetting events correlates negatively with the misclassification margin: the Spearman rank correlation between the two, over all examples of CIFAR-10, is $-0.74$, so frequently forgotten examples are forgotten at large margins. See [[The number of forgetting events correlates negatively with the misclassification margin]].
- Removing examples in order of increasing forgetting count keeps test error: on CIFAR-10, 30% of the training set can be removed with comparable performance and 35% with degradation below 0.2%, against a fast drop when the removed subset is random; the paper reads the forgettable examples as analogs of support vectors. See [[Removing the least forgotten examples costs little test error]].

## Limits

- The counts are recorded only at the presentations of an example in its minibatches, which the paper says gives a lower bound on the number of forgetting events during training.
- All experiments are supervised image classification on MNIST, permuted MNIST, CIFAR-10 and CIFAR-100 with convolutional networks (a two-convolutional-layer network for the MNIST datasets, ResNet18 for CIFAR-10, a WideResNet-28-10 trained with Adam in one experiment), and the support-vector reading of the pruning result is the paper's suggestion, connected to the maximum-margin result of [[soudry2018implicit]], not a theorem.
- The paper offers no theory of why examples are forgotten; its conclusion lists understanding forgetting events from a theoretical perspective as future work.
