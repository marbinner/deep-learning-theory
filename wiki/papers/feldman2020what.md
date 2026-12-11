---
type: paper
title: "What Neural Networks Memorize and Why: Discovering the Long Tail via Influence Estimation"
authors: [Vitaly Feldman, Chiyuan Zhang]
year: 2020
venue: "Advances in Neural Information Processing Systems 33 (NeurIPS 2020)"
arxiv: "2008.03703"
summary: Designs subsampled estimators of the memorization value and the influence of a training example, and uses them on MNIST, CIFAR-100 and ImageNet to measure what networks memorize and which training examples determine test examples.
review: draft
---

## What it shows

- Defines the subsampled influence of a training example on a test example as the expected influence of removing it from a random subset of the training data, and proves that $t$ training runs estimate all the memorization and influence values at every example with squared error controlled by $1/(pt)$ plus an exponential term (Lemma 2.1). See [[Subsampled influence values are estimated by a few training runs]].
- Estimates memorization values on MNIST (a simplified Inception model), CIFAR-100 and ImageNet (ResNet50 models) and reports that on ImageNet about 32% of examples have memorization estimates above 0.3, that these examples have higher marginal utility than a random subset of the same size, and that examples with high estimates are atypical, ambiguous or mislabeled. See [[Memorized examples have higher marginal utility than random ones]].
- Selects training-test pairs in the same class whose memorization and influence estimates pass thresholds, and reports 35, 1015 and 1641 such pairs on MNIST, CIFAR-100 and ImageNet, most of the influenced test examples being influenced by a single training example; on CIFAR-100 removing the training examples of these pairs costs 2.54 percentage points of test accuracy, nearly all of it on the influenced test examples. See [[Many memorized training examples determine single test examples]].
- Reports that training only a fresh linear layer on frozen penultimate-layer representations finds almost no memorized examples, 38 above the threshold against 18,099 for full ResNet50 models on CIFAR-100, suggesting that memorization happens in the learned representation. See [[Memorization is present in the representation before the final layer]].

## Limits

The experiments are on three image benchmarks with ResNet50 (ResNet18, Inception and DenseNet100 for the architecture comparison on CIFAR-100), and the memorization and influence values are estimates from subsampled training runs with thresholds chosen by the authors (0.25 for memorization, 0.15 for influence); selection bias affects estimates near the thresholds. The pairs are selected by estimated influence, so the counts depend on the thresholds. The paper states that its results clearly support the key ideas of the long tail theory; that it does not test the theory's assumptions, such as the form of the frequency prior, is the writer's judgment from what the experiments measure. The long tail theory is that of [[feldman2020does]].
