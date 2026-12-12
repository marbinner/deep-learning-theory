---
type: result
summary: On eight datasets, with three losses and both convolutional networks and transformers, predictions move towards the optimal constant solution as the input distribution shifts further from the training distribution.
rigor: empirical
provenance: published
source: "[[kang2023deep]]"
locator: "Section 3.1, Section 3.2 and Figure 3"
assumes: ["[[CIFAR-10]]", "[[ImageNet]]", "[[OfficeHome]]", "[[SkinLesionPixels]]", "[[UTKFace]]", "[[BREEDS living-17]]", "[[BREEDS non-living-26]]", "[[WILDS Amazon]]", "[[Cross-entropy loss]]", "[[Squared loss]]", "[[Gaussian negative log-likelihood]]", "[[Gradient-based training]]"]
unreported: [initialization, regime]
shows: ["[[Reversion to the optimal constant solution]]"]
about: ["[[Extrapolation of neural networks]]"]
architectures: ["[[Convolutional networks]]", "[[Transformers]]"]
review: draft
---

In the experiments of the source, networks are trained on eight datasets — [[CIFAR-10]], [[ImageNet]], [[OfficeHome]], [[SkinLesionPixels]], [[UTKFace]], [[BREEDS living-17]], [[BREEDS non-living-26]] and [[WILDS Amazon]] — with the [[Cross-entropy loss]], the [[Squared loss]] or the [[Gaussian negative log-likelihood]], and by [[Gradient-based training]] with the optimizer and learning rate that each task reports. Each model is then evaluated on inputs moved progressively further from the training distribution, and the distance between its prediction and the [[Reversion to the optimal constant solution|optimal constant solution]] is measured. As the out-of-distribution score of the evaluation set rises, that distance falls: the predictions move towards the constant that minimizes the training loss. The trend is reported for [[Convolutional networks]] and [[Transformers]], and the source reports two instances where it does not hold: an MNIST classifier evaluated on an adversarially generated dataset (FGSM), and a UTKFace model evaluated on inputs with impulse noise.

```quote
Based on our observations, we hypothesize that as the likelihood of samples from $P_{\mathrm{OOD}}(x)$ under $P_{\mathrm{train}}(x)$ decreases, $f_{\hat{\theta}}(x)$ for $x\sim P_{\mathrm{OOD}}(x)$ tends to approach $f^{*}_{\mathrm{constant}}$.
```

## Method

The source trains models on eight datasets — CIFAR10, ImageNet, OfficeHome, SkinLesionPixels, UTKFace, BREEDS living-17, BREEDS non-living-26 and WILDS Amazon — with natural and synthetic distribution shifts. The architectures are ResNet and VGG style convolutional networks and [[DistilBERT]] for text. The out-of-distribution score is the average predicted likelihood that an evaluation input comes from the evaluation distribution, measured by a low-capacity discriminator trained to separate the training and evaluation datasets; it is $0.5$ when the two are indistinguishable and $1$ when they are perfectly separated. The distance to the constant solution is a Kullback–Leibler divergence for the cross-entropy and Gaussian NLL models and a mean squared error for the reward models. Each point in the source's Figure 3 is one evaluation dataset, with the standard deviation over five training runs.

## Remarks

- The finding is an observation, not a theorem: the source calls it a hypothesis and says that it does not characterize when the reversion holds or how far from the training distribution it begins.
- The source reports two instances where the trend does not hold (Appendix A): an MNIST classifier, trained via cross entropy, evaluated on an adversarially generated dataset (FGSM), and Gaussian NLL models trained on UTKFace and evaluated on inputs with impulse noise; neither is a distribution shift of the kind the experiments otherwise use.
- The paper's theoretical analysis of the mechanism is for deep homogeneous ReLU networks trained by gradient flow on the exponential loss in a binary classification setting, and bounds feature norms and the final bias rather than the predictions themselves (Section 4.2).
