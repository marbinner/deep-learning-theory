---
type: result
summary: Adding data augmentation to the SVHN and CIFAR-10 experiments of Noci et al. produces a cold posterior effect where the unaugmented runs show none.
rigor: empirical
provenance: published
source: "[[noci2021disentangling]]"
locator: "Section 4.1, Figure 3"
assumes: ["[[SVHN]]", "[[CIFAR-10]]", "[[Augmentation distribution]]", "[[Centred Gaussian prior on the parameters]]", "[[Cross-entropy loss]]", "[[Stochastic gradient Markov chain Monte Carlo]]"]
shows: ["[[Cold posterior effect]]"]
architectures: ["[[Convolutional networks]]"]
review: draft
---

With data augmentation, stochastic gradient Markov chain Monte Carlo on SVHN and CIFAR-10 shows a cold posterior effect, in contrast with the same experiments without augmentation.

```quote
Recent works (Izmailov et al.,, 2021; Fortuin et al.,, 2021), have identified data augmentation as a cause for the CPE.
We confirm that data augmentation can cause the CPE on SVHN and CIFAR-10, as shown in Figure 3.
In the next paragraph,
we provide evidence that the CPE can arise even without data augmentation.
From these observations we can conclude that data augmentation is sufficient but not necessary for the CPE to arise.
```

## Method

The source runs the SG-MCMC experiments with data augmentation on SVHN and CIFAR-10 using ResNet-20 networks and standard normal priors, and reports the cold posterior effect ratio as a function of temperature (Section 4.1, Figure 3). The augmentation details for each dataset are in Appendix E.4; the remainder of the setup matches the unaugmented runs of Section 4.

## Remarks

- The source concludes that data augmentation is sufficient but not necessary for the cold posterior effect, since later experiments produce it without augmentation.
