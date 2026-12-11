---
type: result
summary: On CIFAR-10 and CIFAR-100, sharpness-aware minimization lowers the test error of WideResNet, Shake-Shake and PyramidNet in every setting tried and, the authors report, reaches a new state of the art on CIFAR-100 without additional data.
rigor: empirical
provenance: published
source: "[[foret2021sharpness]]"
locator: "Section 3.1 and Table 1"
about: ["[[Sharpness-aware minimization]]"]
assumes: ["[[CIFAR-10]]", "[[CIFAR-100]]", "[[Sharpness-aware minimization (definition)]]"]
architectures: ["[[Convolutional networks]]"]
unreported: [objective, initialization, regime]
review: draft
---

[[CIFAR-10]] and [[CIFAR-100]] image classification, trained from scratch — with the basic augmentation of the source's runs and also with Cutout and [[AutoAugment]], and with the batch and learning-rate hyperparameters of the source's tables — with the base optimizer set to [[Sharpness-aware minimization (definition)|sharpness-aware minimization]] with its perturbation radius $\rho$ tuned over $\{0.01, 0.02, 0.05, 0.1, 0.2, 0.5\}$ on 10% of the training set. Across all fifteen settings of Table 1 — WideResNet-28-10 (at 200 and 1,800 epochs), Shake-Shake 26 2x96d, PyramidNet and PyramidNet+ShakeDrop, each with basic augmentation, Cutout or AutoAugment — the test error with sharpness-aware minimization is below the error without it. A simple WideResNet reaches 1.6% test error on CIFAR-10 against 2.2% without it, and PyramidNet with ShakeDrop regularization reaches 10.3% on CIFAR-100, which the paper writes as a new state of the art on that dataset without additional data.

```quote
As seen in Table 1, SAM improves generalization across all settings evaluated for CIFAR-10 and CIFAR-100. For example, SAM enables a simple WideResNet to attain 1.6% test error, versus 2.2% error without SAM. [...] Furthermore, SAM delivers improvements even when applied atop complex architectures that already use sophisticated regularization: for instance, applying SAM to a PyramidNet with ShakeDrop regularization yields 10.3% error on CIFAR-100, which is, to our knowledge, a new state-of-the-art on this dataset without the use of additional data.
```

## Method

Every setting trains the paper's own implementation of the architecture, whose generalization without sharpness-aware minimization matches or exceeds the prior work it cites. The batch size is 256; the learning rate and weight decay come from a joint grid search run before sharpness-aware minimization is applied, and all other hyperparameters follow prior work (Table 6 of the source). Each run is one of five independent replicas with independent weight initialization and data shuffling, and the reported numbers are the means of the test error with 95% confidence intervals. Because one update of sharpness-aware minimization needs two backpropagations, the non-SAM runs are allowed twice as many epochs, and the best score of each is reported over the standard and the doubled epoch count. The architectures are WideResNet-28-10 (at 200 and 1,800 epochs), Shake-Shake 26 2x96d, PyramidNet, and PyramidNet with the ShakeDrop regularization in one row; the augmentations are horizontal flip with four-pixel padding and random crop (basic), Cutout, and AutoAugment.

## Remarks

- The finding is a comparison of one optimizer setting against another on the same architectures and data; the paper does not prove that lower loss sharpness causes the improvement.
- The gains hold at the tuned radius, and the paper reports in Appendix C.3 that the CIFAR-10 and CIFAR-100 numbers barely change at the untuned default $\rho = 0.05$.
- The result is one dataset family and three architectures; the paper's other datasets are reported in their own results, and no setting outside image classification is named here.
- The source does not name the loss function it trains with in these experiments; the objective is therefore not recorded here.
