---
type: assumption
summary: The model is trained to convergence with the default regularization of its architecture, so that it fits the training data almost perfectly and its training loss vanishes.
axis: [objective, regime]
source: "[[sagawa2020distributionally]]"
locator: "Section 3.1"
review: draft
---

Training runs to convergence under the default regularization of the architecture — batch normalization and the standard $\ell_2$ penalty for a ResNet50, dropout for a BERT — and the model fits the training data almost perfectly: worst-group training accuracies of at least $99.9\%$ on all of Waterbirds, CelebA and MultiNLI under ERM, and near-perfect training accuracy under group DRO, whose worst-group training accuracy the source does not separately quantify, so the training loss vanishes and the model is near-optimal for both the average and the worst-case training objectives. The condition names the regime in which training to convergence lets both objectives fail on the worst group; its negation — training that stops before the perfect fit, by early stopping or by a penalty strong enough to prevent the fit — is a condition of its own, and the results on this page state which one they need.

```quote
We start by showing that these overparameterized models do not generalize well on the worst-case group when they are trained to convergence using standard regularization and hyperparameter settings (He et al., 2016; Devlin et al., 2019), regardless of whether they are trained with ERM or group DRO. [...] The ERM and DRO models attain near-perfect training accuracy and vanishing training loss even in the presence of default regularization (batch normalization and standard $\ell_{2}$ penalties for ResNet50, and dropout for BERT).
```

## Remarks

- The condition is on the fit, not on the size of the model: it says the training loss vanishes, which an overparameterized model does under default settings but a regularized or early-stopped one does not.
- It is the regime in which importance weighting is known to have little effect: a model with zero training loss is optimal for every reweighting of the loss that keeps the same minimizers, as observed in [[lu2022importance]] (Section 1) and in [[sagawa2020distributionally]] (Section 6, citing Wen et al. 2014).