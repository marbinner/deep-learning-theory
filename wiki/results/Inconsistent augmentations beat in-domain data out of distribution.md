---
type: result
summary: On CIFAR-10-C, diverse augmentations that are inconsistent with the training distribution are worth more than any number of additional in-domain samples, and even one fixed augmented repetition can beat adding almost any number of them.
rigor: empirical
provenance: published
source: "[[geiping2023much]]"
locator: "Section 3.2, Figures 4–5"
uses: ["[[Exchange rate]]"]
unreported: [target, architecture, initialization, objective, algorithm]
about: ["[[Data augmentation theory]]"]
architectures: ["[[Convolutional networks]]"]
review: draft
---

Models trained on CINIC-10 with ResNet-18 were evaluated on CIFAR-10 validation data and on CIFAR-10-C corruptions. The fitted [[Exchange rate|exchange rates]] show that on CIFAR-10 validation, under the mild shift, diverse augmentations quickly match models trained on many more in-domain samples; on CIFAR-10-C, under the larger shift, they are worth more than any number of additional in-domain samples. In the fixed-repetition experiment, even a single TrivialAugment repetition is worth more than almost any number of additional in-domain samples on CIFAR-10-C.

```quote
Note that for CIFAR-10-C, inconsistent augmentations are worth more than any number of additional in-domain samples. Augmentations really are worth much more, under slight (left) and large (right) distribution shifts. [...] For CIFAR-10-C, even a single repetition is worth more than any almost number of additional in-domain samples.
```

## Method

The source uses the same CINIC-10 training runs and ResNet-18 models as its exchange-rate experiments, then evaluates validation accuracy on CIFAR-10 and on CIFAR-10-C. It fits the unaugmented reference curve and compares the base-sample count needed by that curve to reach an augmented model's accuracy. Figures 4 and 5 report the resulting exchange rates under the two evaluation shifts.

## Remarks

- “Inconsistent” here means that the augmented samples are not drawn from the underlying training distribution; it does not mean that they fail to improve the measured target metric.
- The conclusion is empirical and evaluation-distribution dependent. The source interprets the effect as broadening the support of the training distribution, but the exchange rate itself is a fitted accuracy comparison.
- The quoted “any almost number” preserves the source's wording; the intended measurement is that one repetition exceeds the exchange-rate range reached by adding in-domain samples in the reported plot.