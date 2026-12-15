---
type: result
summary: Running the ResNet-20 CIFAR-10 code of Wenzel et al. without data augmentation yields no cold posterior effect, for both batch normalization and filter response normalization.
rigor: empirical
provenance: published
source: "[[izmailov2021what]]"
locator: "Section 7.1 and Appendix G, Table 7"
assumes: ["[[CIFAR-10]]", "[[Training without data augmentation]]", "[[Centred Gaussian prior on the parameters]]", "[[Cross-entropy loss]]", "[[Stochastic gradient Markov chain Monte Carlo]]"]
excludes: ["[[Cold posterior effect]]"]
architectures: ["[[Convolutional networks]]"]
review: draft
---

Using the code of [[wenzel2020how]] for a ResNet-20 on [[CIFAR-10]], turning off data augmentation is sufficient to remove the cold posterior effect, with both batch normalization and filter response normalization.

```quote
In the appendix K and Figure 28 of Wenzel et al. (2020), the authors show that if both
the data augmentation and batch normalization are turned off, we no longer observe the cold posteriors effect.
In Table 7 we confirm using the code provided by the authors that in fact it is
sufficient to turn off just the data augmentation to remove the cold posteriors effect.
It is thus likely that the results in Wenzel et al. (2020) are at least partly affected by the use of data augmentation.
```

## Method

The source runs a single-chain ensemble with the SGHMC-CLR-Prec sampler of Wenzel et al. (2020) at temperatures one and 0.1 for a ResNet-20 on CIFAR-10, in four combinations of batch normalization or filter response normalization with and without data augmentation (Appendix G, Table 7). Without augmentation, the temperature-one accuracy and cross-entropy are better than or comparable to those at temperature 0.1; with augmentation the colder posterior is better for both normalization choices.

## Remarks

- The source concludes that data augmentation is the key factor behind the cold posterior effect in these experiments, while leaving a principled Bayesian treatment of augmentation to future work.
- The corresponding result with augmentation turned on is stated separately ([[Standard data augmentation produces a cold posterior effect in Wenzel's ResNet-20 CIFAR-10 experiments]]).
