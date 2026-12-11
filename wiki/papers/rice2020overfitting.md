---
type: paper
title: "Overfitting in adversarially robust deep learning"
authors: [Leslie Rice, Eric Wong, J. Zico Kolter]
year: 2020
venue: "Proceedings of the 37th International Conference on Machine Learning (ICML 2020), PMLR 119:8093-8104"
arxiv: "2002.11569"
summary: Reports that adversarially trained networks lose robust test accuracy when training continues past the checkpoint of best robust test error, and that early stopping recovers as much robustness as the newer adversarial training algorithms.
review: draft
---

## What it shows

- Names and documents **robust overfitting**: in adversarial training the robust training loss keeps falling while the robust test error rises, on SVHN, CIFAR-10, CIFAR-100 and ImageNet against $\ell_\infty$ and $\ell_2$ perturbations with projected gradient descent, and on CIFAR-10 also with fast gradient sign and TRADES training; the rise follows the first learning-rate decay on CIFAR-10 and CIFAR-100 and precedes it on SVHN.
- Reports that early stopping at the checkpoint of best robust test error brings vanilla projected gradient descent adversarial training on CIFAR-10 to 42.3% robust test error, against the 43.4% that TRADES reported, and that a 1,000-example hold-out validation set recovers 46.9% against the 46.7% of the best test-set checkpoint.
- Reports that the robust test error of the final model traces a double descent curve in the width of a Wide ResNet, falling and then rising to a peak before falling again, while the gap between the best and final checkpoint remains at every width, so the two effects are distinct.
- Reports that $\ell_1$ and $\ell_2$ regularization, cutout, [[Mixup]] and semi-supervised data augmentation, each tuned over its hyperparameter, do not beat early stopping in isolation when trained to convergence; only semi-supervised data augmentation combined with early stopping improves on it.

## Limits

The results are experiments on image classification with convolutional networks; the paper proves nothing about why robust overfitting occurs. The paper says it does not fully explain the effect, and that its measurements of robust error come from a projected gradient descent attack. Some experiments start from ImageNet checkpoints released by others and continue training them, and the initial learning rates and schedules differ between datasets.