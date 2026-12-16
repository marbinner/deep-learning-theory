---
type: result
summary: "Across many commercial classification models on CIFAR-10, CIFAR-100 and ImageNet, a lower effective dimensionality of the Hessian of the loss goes with higher relative accuracy under adversarial attacks."
rigor: empirical
provenance: published
source: "[[khachaturov2024complexity]]"
locator: "Section 4.3, Figure 2"
assumes: ["[[CIFAR-10]]", "[[CIFAR-100]]", "[[ImageNet]]"]
unreported: [initialization, objective, algorithm]
shows: ["[[Adversarial examples]]"]
quantity: ["[[Effective dimensionality of a symmetric matrix (definition)]]"]
architectures: ["[[Convolutional networks]]"]
review: draft
---

Let $H$ be the Hessian of the loss of the model, with eigenvalues $\nu_1 \ge \nu_2 \ge \cdots \ge \nu_p$, and let $z > 0$ be a regularization constant. Across the models [[khachaturov2024complexity]] measure — ResNet, ShuffleNetV2 and YOLOv8 on ImageNet, and ResNet, MobileNetV2, RepVGG, ShuffleNetV2 and VGG on CIFAR-10 and CIFAR-100 — a lower [[Effective dimensionality of a symmetric matrix (definition)|effective dimensionality]] $N_z(H)$ of the Hessian $H$ of the loss goes with higher relative accuracy under PGD and AutoAttack attacks in the $\ell_\infty$ norm and under Gaussian noise: the relationship is near-linear and inverse, models with a lower effective dimensionality exhibit better robustness. A separate experiment on ResNet18, WRN28 and WRN34, trained with standard, adversarial (AT, TRADES, MART), AWP and extra-data training, lowers the effective dimensionality along with raising robustness. The paper states that the results are purely empirical and "do not establish a direct causal relationship between effective dimensionality and adversarial robustness", with outliers on ResNet on ImageNet and VGG on CIFAR.

```quote
We find a near-linear negatively-correlated relationship between a model’s robustness to adversarial examples and its effective dimensionality. Namely, we find that models with a lower effective dimensionality exhibit improved robustness properties.
```

> [!notation]
> - $\nu_i$ — the $i$-th largest eigenvalue of the Hessian $H$.
> - $N_z$ — the effective dimensionality of a symmetric matrix with respect to the regularization constant $z$.

## Method

The source computes the effective dimensionality of each model from an approximate eigenspectrum of the Hessian of the loss on the test data, by the method of [[maddox2020rethinking]] (a slightly modified version of its code), and its robustness as the relative accuracy under PGD, AutoAttack and Gaussian-noise attacks at the budgets stated in its Section 3: top-5 accuracy for AutoAttack and top-1 for PGD and Gaussian noise. The models of the correlation are the ones listed in its Section 3; the adversarial-training comparison is a separate experiment on ResNet18, WRN28 and WRN34, trained with standard, AT, TRADES, MART, AWP and extra-data training (Section 3, Section 4.4).

## Remarks

- The finding is a correlation over the trained models tried, not a theorem: the source lists the lack of a causal claim among its limitations, together with the outliers and the untested larger models (Section 5.1).
- The effective dimensionality is computed on the Hessian of the loss in parameter space, not on the spectrum of a representation: it measures how many parameter directions the data have determined ([[Effective dimensionality of a symmetric matrix (definition)]], [[maddox2020rethinking]]). The page [[Effective dimension of representations]] collects both readings of "effective dimension".
- [[maddox2020rethinking]] report the same quantity tracking generalization through double descent on CIFAR-100; the two papers' settings differ in the data on which the Hessian is computed, training data for the earlier and test data for this one.
- The relation to [[Adversarial examples]] is that of a predictor to a phenomenon: the result says that within a family of trained classifiers, the ones the measure ranks as less complex are the ones that resist the attacks better; it does not say what makes either happen.