---
type: result
summary: On CIFAR-10, l-1 and l-2 regularization, cutout, mixup and semi-supervised augmentation, each tuned, all end with a higher robust test error than early stopping on a validation set.
rigor: empirical
provenance: published
source: "[[rice2020overfitting]]"
locator: "Section 4 and Table 2"
about: ["[[Robust overfitting]]"]
assumes: ["[[CIFAR-10]]", "[[Adversarial training]]", "[[Projected gradient descent adversary]]", "[[Early stopping of an iterative algorithm]]"]
architectures: ["[[Convolutional networks]]"]
unreported: [initialization, objective, regime]
review: draft
---

On [[CIFAR-10]], with a pre-activation ResNet18 trained by [[adversarial training]] against a ten-step [[projected gradient descent adversary]] in an $\ell_\infty$ ball of radius 8/255, the source tunes each of five remedies for overfitting over its own hyperparameter and compares the robust test error of the model at the end of training with that of [[Early stopping of an iterative algorithm|early stopping]] on a validation set. Early stopping on the validation set ends at 46.9% robust test error, and every one of the five methods is above it: the closest is semi-supervised data augmentation at 47.1%, then [[Cutout]] with a patch length of 14 at 48.8%, mixup with mixing parameter 1.4 at 49.1%, $\ell_1$ regularization with its best penalty at 53.0%, and $\ell_2$ regularization at 55.2%. The source reports that most of these techniques either fail to prevent robust overfitting or regularize the model so much that its robust performance is worse; it says that mixup stops robust overfitting to some degree and that the semi-supervised approach does not show severe robust overfitting.

```quote
Our extensive suite of experiments testing the effect of implicit and explicit regularization methods on preventing overfitting found that most of these techniques tend to over-regularize the model or do not prevent robust overfitting, and all of them in isolation do not improve upon early stopping.
```

## Method

The source sweeps the $\ell_1$ penalty over $\{5 \cdot 10^{-6}, 5 \cdot 10^{-5}, 5 \cdot 10^{-4}, 5 \cdot 10^{-3}\}$ and the $\ell_2$ penalty over $5 \cdot 10^{-4}$ up to 5 in powers of ten, and 0.01, [[Cutout]] over patch lengths 2 to 20, and mixup over its mixing parameter from 0.2 to 2.0, and reports each method at its best hyperparameter. The final robust test error is the mean over the last five epochs; early stopping is the checkpoint of lowest robust error on a validation set, and its final error is the error at that checkpoint. The semi-supervised experiment uses 500,000 pseudo-labelled TinyImages examples together with the labelled CIFAR-10 data, in equal parts per batch.

## Remarks

- The source's Table 2 gives 55.2% for the final robust test error of $\ell_2$ regularization and its expanded Table 5 gives 51.4%; this note states the Table 2 value, and both are above early stopping, so the disagreement does not affect the finding.
- The $\ell_2$ penalty is weight decay applied to the weights of the affine transformations, excluding biases and batch-normalization parameters.
- The source reports that combining semi-supervised data augmentation with early stopping reaches 40.2% robust test error, the only combination it finds that improves on early stopping alone; that is a separate finding from the one this note states.