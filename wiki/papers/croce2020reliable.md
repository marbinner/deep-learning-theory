---
type: paper
title: "Reliable evaluation of adversarial robustness with an ensemble of diverse parameter-free attacks"
authors: [Francesco Croce, Matthias Hein]
year: 2020
venue: "International Conference on Machine Learning (ICML) 2020"
arxiv: "2003.01690"
summary: Introduces AutoAttack, an ensemble of four attacks without free parameters, and finds with it that the robustness reported for most of over 50 published defenses was overestimated.
review: draft
---

## What it shows

- Proposes Auto-PGD, a version of projected gradient descent that chooses its step size from the progress of the attack, with momentum, and a loss, the difference of logits ratio, that does not change when the logits are shifted or rescaled.
- Combines two versions of Auto-PGD with the targeted FAB attack and the gradient-free Square attack into AutoAttack, which is run with the same settings on every model.
- Evaluates over 50 models of 35 defenses on MNIST, CIFAR-10, CIFAR-100 and ImageNet in the $\ell_\infty$ and $\ell_2$ threat models. The robust accuracy it finds is lower than the one reported by the authors in all but one of the 49 deterministic cases, by more than 10 percentage points in 13 of them (its Section 6 and Table 2).
- Compares Auto-PGD with projected gradient descent at three fixed step sizes, with and without momentum, at the same budget of 100 iterations and 5 restarts, with the cross-entropy, Carlini–Wagner and difference of logits ratio losses (its Appendix C.1 and Tables 9–11).

## Limits

The attacks use the gradient of the model, except Square. When the gradient is uninformative, as for a defense that makes the classifier discontinuous, the gradient-based attacks overestimate the robustness (its Appendix D). A lower robust accuracy than the reported one shows that an evaluation was too weak. A robust accuracy that AutoAttack cannot lower is an upper bound, not a guarantee.
