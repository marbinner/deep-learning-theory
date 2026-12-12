---
type: result
summary: For ResNets trained from scratch, the test error against the pruned dataset size falls faster than the power law of the full dataset at large initial datasets and aggressive pruning.
rigor: empirical
provenance: published
source: "[[sorscher2022beyond]]"
locator: "Section 4 and Figure 3"
assumes: ["[[CIFAR-10]]", "[[SVHN]]", "[[ImageNet]]", "[[Nesterov momentum]]"]
unreported: ["initialization"]
shows: ["[[Better-than-power-law scaling of the test error]]"]
architectures: ["[[Convolutional networks]]"]
review: draft
---

For a ResNet-18 trained from scratch on [[CIFAR-10]] and on [[SVHN]], and a ResNet-50 on [[ImageNet]], the test error against [[Data pruning algorithm|the number of retained examples]] falls faster than the power law fitted to training on the full dataset, at the larger initial dataset sizes and the more aggressive compression levels. The experiments varied the size of the initial dataset and the fraction kept; the examples were ranked by an EL2N score for CIFAR-10 and SVHN and by a memorization score for ImageNet, and each model was trained from scratch on its retained subset.

```quote
We verified all three of these predictions on ResNets trained on SVHN, CIFAR-10, and ImageNet using varying amounts of initial dataset size and fractions of data kept under data pruning [...] In each experimental setting we see better than power law scaling at larger initial data set sizes and more aggressive pruning. Moreover we would likely see even better scaling with even larger initial datasets
```

## Method

- **Data and networks.** CIFAR-10 and SVHN with a ResNet-18, ImageNet with a ResNet-50, all trained from scratch. The source's Appendix B gives the fractions of data kept (0.1 to 1.0) and the training details, one model per fraction of data kept for each dataset size; the sizes of the initial subsets are not given in the text. For its ImageNet experiments the source uses a 50 per cent class-balancing ratio (Section 5); it states no class balancing for CIFAR-10 and SVHN.
- **Scores.** For CIFAR-10, an EL2N score averaged over ten probes trained for 20 epochs on CIFAR-10; for SVHN, an EL2N score averaged over ten probes trained for 40 epochs; for ImageNet, a memorization score.
- **Training.** Stochastic gradient descent with Nesterov momentum and weight decay, batch size 128 for CIFAR-10 and SVHN and 8 times 256 for ImageNet. CIFAR-10 and SVHN models were trained for 200 epochs on each retained subset, with the learning rate decayed by a factor of 5 after 60, 120 and 160 epochs. ImageNet models were trained for a matched number of iterations, corresponding to 105 epochs on the full dataset, with the learning rate decayed by a factor of 10 after 30, 60, 90 and 100 epochs on the full dataset. The source does not state the loss function.
- **What is compared.** The curves of test error against the number of retained examples, one per initial dataset size, against the curve of training on the full dataset, whose best-fit power law is drawn beside them. The claim in the statement is the comparison at the larger initial dataset sizes and the more aggressive compression levels, which is where the source says the better-than-power-law behaviour appears.

## Remarks

- The source reports the same behaviour for a ViT pre-trained on [[ImageNet-21k]] and fine-tuned on pruned subsets of CIFAR-10, where fine-tuning on 10 per cent of CIFAR-10 matched or exceeded fine-tuning on all of it (Figure 4A). That is a separate observation on a transferred model.
- The observation is over the dataset sizes and compression levels that were run. The source says it would likely see better scaling with even larger initial datasets, which it did not run.
- The comparison is with the power law fitted to the unpruned curve, not with a theoretical prediction of the exponent.
