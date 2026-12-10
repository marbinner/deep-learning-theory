---
type: result
summary: Training a ResNet-32 on CIFAR-10 with randomly flipped training labels, sharpness-aware minimization reaches a test accuracy on par with methods built for noisy labels, outperforming them at every noise level but one.
rigor: empirical
provenance: published
source: "[[foret2021sharpness]]"
locator: "Section 3.3 and Table 4"
about: ["[[Sharpness-aware minimization]]"]
assumes: ["[[CIFAR-10]]", "[[Uniform label noise]]", "[[Sharpness-aware minimization (definition)]]"]
architectures: ["[[Convolutional networks]]"]
unreported: [objective, initialization, regime]
review: draft
---

[[CIFAR-10]] image classification with label noise: a fraction of the training labels is randomly flipped, from 20% to 80%, while the test set stays clean, and a ResNet-32 is trained for 200 epochs with [[Sharpness-aware minimization (definition)|sharpness-aware minimization]] at radius $\rho = 0.1$ ($0.05$ at the 80% noise level, for more stable convergence). This wiki's [[uniform label noise]] condition — the replacement label drawn uniformly from the incorrect classes, once before training — is what the source does not report: the source says only that the labels are randomly flipped. The paper reports that SAM provides a high degree of robustness to label noise, on par with the state-of-the-art procedures that specifically target learning with noisy labels: training with SAM outperforms every prior method in the table except MentorMix, and bootstrapping SAM — retraining from scratch on the labels predicted by the first model — yields performance comparable to MentorMix.

```quote
As seen in Table 4, SAM provides a high degree of robustness to label noise, on par with that provided by state-of-the art procedures that specifically target learning with noisy labels. Indeed, simply training a model with SAM outperforms all prior methods specifically targeting label noise robustness, with the exception of MentorMix (Jiang et al., 2019). However, simply bootstrapping SAM yields performance comparable to that of MentorMix (which is substantially more complex).
```

## Method

The test accuracy is measured on the clean test set, as a mean over five independent runs. The model is a ResNet-32 of similar size to the specialized architectures of the prior work, trained for 200 epochs following the protocol of Jiang et al. (2019). The five variants compared are standard stochastic gradient descent, stochastic gradient descent with Mixup, SAM, and bootstrapped variants of stochastic gradient descent with Mixup and with SAM; the Mixup baselines try the four values of the Mixup mixing parameter $\alpha$ that the source lists, $\{1, 8, 16, 32\}$, and report the best score at each noise level. The upper block of Table 4 quotes scores from the literature, per Jiang et al. (2019).

> [!notation]
> - $\alpha$ — the mixing parameter of Mixup, the weight the source draws for the convex combination of two examples and their labels.

## Remarks

- The source states the setting as a fraction of the training labels randomly flipped, and does not say where the replacement label comes from nor when the flipped labels are drawn; this wiki's [[uniform label noise]] condition supplies both, drawing the replacement uniformly from the incorrect classes once before training, from another source. The two agree when the replacement is uniform over all other classes, and the source does not report which of the two it ran.
- The paper does not state how the flipped labels are chosen, whether per epoch or once, nor how the model is initialized.
- The finding is one architecture and one dataset at five noise levels; the paper does not prove that robustness to parameter perturbations is the cause.
