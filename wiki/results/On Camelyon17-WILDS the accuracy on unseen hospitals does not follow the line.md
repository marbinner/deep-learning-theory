---
type: result
summary: On Camelyon17-WILDS, models with 95% in-distribution accuracy have out-of-distribution accuracies from about 50% to 95%, and the variation persists after averaging over ten independent training runs.
rigor: empirical
provenance: published
source: "[[miller2021accuracy]]"
locator: "Section 4.1 and Figure 3"
about: ["[[Accuracy on the line]]", "[[Distribution shift]]"]
models: []
architectures: ["[[Convolutional networks]]"]
unreported: [initialization, objective, algorithm, regime]
review: draft
---

Camelyon17-WILDS is a binary classification of tissue patches for tumor tissue, with the out-of-distribution test set from a hospital not seen in training and the shift arising from differences in staining and imaging protocols. Training different ImageNet models and random features models from scratch across a variety of random seeds, the source finds significant variation in out-of-distribution performance at every in-distribution accuracy: the models with 95% in-distribution accuracy have out-of-distribution accuracies that range from about 50% (random chance) to 95%, and the variability holds even after averaging each model over ten independent training runs. There is no precise linear trend on this shift.

```quote
There is significant variation in OOD performance.
For example, the models with 95% ID accuracy have OOD accuracies that range from about 50% (random chance) to 95%.
This high degree of variability holds even after averaging each model over ten independent training runs (see Appendix C.1).
```

## Remarks

- ImageNet pretraining does not increase the in-distribution–out-of-distribution correlation, while strong data augmentation significantly reduces but does not eliminate the variation (Appendix C.1 of the source).
- A possible cause is the similarity between images from the same slide or hospital: in a synthetic CIFAR-10 setting, shrinking the effective test-set size this way increases the out-of-distribution variation more than shrinking the effective training-set size does (Section 4.1).
- The shift is the counterexample that keeps the phenomenon from being a law: it shows the line is a property of particular shift–model pairs, not of distribution shift in general.