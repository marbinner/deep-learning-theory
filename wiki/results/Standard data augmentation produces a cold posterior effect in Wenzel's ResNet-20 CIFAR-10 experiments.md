---
type: result
summary: Running the ResNet-20 CIFAR-10 code of Wenzel et al. with random crops and flips yields the cold posterior effect, for both normalization choices.
rigor: empirical
provenance: published
source: "[[izmailov2021what]]"
locator: "Section 7.1 and Appendix G, Table 7"
assumes: ["[[CIFAR-10]]", "[[Data augmentation by random crops and horizontal flips]]", "[[Centred Gaussian prior on the parameters]]", "[[Cross-entropy loss]]", "[[Stochastic gradient Markov chain Monte Carlo]]"]
shows: ["[[Cold posterior effect]]"]
architectures: ["[[Convolutional networks]]"]
review: draft
---

Using the code of [[wenzel2020how]] for a ResNet-20 on [[CIFAR-10]] with data augmentation, a colder temperature improves test accuracy and cross-entropy, regardless of whether batch normalization or filter response normalization is used.

```quote
Table 7: Role of data augmentation in the cold posterior effect.
Results of a single chain ensemble constructed with the SGHMC-CLR-Prec sampler of Wenzel et al. (2020) at
temperatures $T=1$ and $T=0.1$ for different combinations of batch normalization (BN) or filter response normalization (FRN) and data augmentation (Aug).
We use the ResNet-20 architecture on CIFAR-10.
Regardless of the normalization technique, the cold posteriors effect is present when data
augmentation is used, and not present otherwise.
```

## Method

The source runs a single-chain ensemble with the SGHMC-CLR-Prec sampler of Wenzel et al. (2020) at temperatures one and 0.1 for a ResNet-20 on CIFAR-10 with random crops and horizontal flips (Appendix G, Table 7). For both batch normalization and filter response normalization, the accuracy and cross-entropy are better at temperature 0.1 than at temperature one.

## Remarks

- The source states that it identifies data augmentation as the key factor responsible for the cold posterior effect in Wenzel et al. (2020).
