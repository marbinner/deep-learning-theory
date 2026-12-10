---
type: result
summary: On CIFAR-10, choosing the adversarial-training checkpoint by its robust error on a 1,000-example hold-out set recovers the best test-set robust error without looking at the test set.
rigor: empirical
provenance: published
source: "[[rice2020overfitting]]"
locator: "Section 3.2 and Figure 4"
about: ["[[Robust overfitting]]"]
assumes: ["[[CIFAR-10]]", "[[Adversarial training]]", "[[Projected gradient descent adversary]]", "[[Early stopping of an iterative algorithm]]"]
architectures: ["[[Convolutional networks]]"]
unreported: [initialization, objective, regime]
review: draft
---

On [[CIFAR-10]], a pre-activation ResNet18 is trained by [[adversarial training]] against a [[projected gradient descent adversary]], and [[Early stopping of an iterative algorithm|early stopping]] keeps the checkpoint whose robust error on a validation set of 1,000 examples held out from the training set is lowest. That checkpoint has 46.9% robust test error, against 46.7% for the checkpoint chosen by its robust error on the test set, which is the best any checkpoint of the run reaches. The source reports that the validation curve during training closely matches the test curve, and concludes that selecting the best checkpoint in adversarially robust training does not appear to significantly overfit to the test set.

```quote
Early stopping based on the test set performance, however, leaks test set information and goes against the traditional machine learning paradigm. Instead, we find that it is still possible to recover the best test performance achieved during training with a true hold-out validation set. By holding out 1,000 examples from the CIFAR-10 training set for validation purposes, we use validation-based early stopping to achieve 46.9% robust error on the test set without looking at the test set, in comparison to the 46.7% robust error achieved by the best-performing model checkpoint for a pre-activation ResNet18.
```

## Method

The model is a pre-activation ResNet18 trained against a ten-step projected gradient descent adversary with step size 2/255 in an $\ell_\infty$ ball of radius 8/255, with the training configuration of the source's CIFAR-10 experiments; 1,000 examples of the 50,000 training examples are held out for validation. The robust test error is measured against the same adversary. The comparison is between the validation-selected checkpoint and the checkpoint of lowest robust test error over the whole run, which the source also computes.

## Remarks

- The source reports one architecture, one dataset and one perturbation model for this experiment.
- The source does not name the loss function, and this note leaves the objective unreported.