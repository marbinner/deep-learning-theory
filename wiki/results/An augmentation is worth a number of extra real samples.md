---
type: result
summary: On CINIC-10 with ResNet-18, fitted exchange rates show that diverse TrivialAugment produces about 100,000 effective extra samples at 50,000 base samples, while horizontal flips remain beneficial to 350,000.
rigor: empirical
provenance: published
source: "[[geiping2023much]]"
locator: "Section 3.1, Figure 1"
uses: ["[[Exchange rate]]"]
unreported: [target, architecture, initialization, objective, algorithm]
about: ["[[Data augmentation theory]]"]
architectures: ["[[Convolutional networks]]"]
review: draft
---

The source fits power laws to validation accuracy against the number of base samples and converts each augmented model's accuracy gap into the number of additional real samples an un-augmented reference model would need. In the reported CINIC-10 experiments with ResNet-18, TrivialAugment—diverse but inconsistent with the underlying data distribution—reaches a peak benefit of about 100,000 effective extra samples at 50,000 base samples and then falls off faster. Horizontal flips are less diverse but more consistent and remain beneficial up to 350,000 base samples.

```quote
A central role of data augmentation is to serve as extra data and expand limited datasets used for training large models. In this section, we quantify this property, conducting a series of experiments culminating in measurements exchange rates, which indicate exactly how much data an augmentation is worth – the number of additional data samples which would yield the same performance gain as the augmentation. [...] Policies that are strong but inconsistent, such as TrivialAug, reach the highest peak benefit (at 50 000 base samples TrivialAug generates effectively 100 000 extra samples), but also fall off faster than consistent augmentations, such as horizontal flips, which provide benefits up to 350 000 base samples.
```

## Method

The source trains ResNet-18 models on subsets of CINIC-10 and fits power laws $r(n_{\mathrm{base}})=a_{\mathrm{fit}}n_{\mathrm{base}}^{-c_{\mathrm{fit}}}+b_{\mathrm{fit}}$ to validation accuracy versus base-sample count. The [[Exchange rate|exchange rate]] is the difference between the base-sample count at which the reference curve reaches the augmented accuracy and the augmented model's actual base-sample count. The quoted numbers are the values reported for TrivialAugment and horizontal flips in Figure 1.

> [!notation]
> - $n_{\mathrm{base}}$ — the number of base training samples.
> - $r(n_{\mathrm{base}})$ — validation accuracy as a function of base-sample count for a fitted power law.
> - $a_{\mathrm{fit}}$ — the prefactor of the fitted power law.
> - $c_{\mathrm{fit}}$ — the exponent of the fitted power law.
> - $b_{\mathrm{fit}}$ — the asymptotic accuracy level of the fitted power law.

## Remarks

- This is an empirical exchange-rate measurement, not a theorem that an augmentation is equivalent to a fixed number of samples.
- The source states that its dataset setup is specific to the CIFAR-10/CINIC-10 pairing and that repeating it on ImageNet would require a pairing such as ImageNet/JFT-300, which would be prohibitive; it includes ImageNet and other-dataset validations in Appendices F and B.
- The result compares accuracy curves; it does not establish a causal mechanism by itself. The source later separates invariance, diversity and stochasticity in other experiments.