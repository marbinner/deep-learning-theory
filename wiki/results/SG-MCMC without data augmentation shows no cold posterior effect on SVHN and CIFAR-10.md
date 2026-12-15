---
type: result
summary: With stochastic gradient MCMC on the full SVHN and CIFAR-10 datasets without data augmentation, temperature one is close to optimal.
rigor: empirical
provenance: published
source: "[[noci2021disentangling]]"
locator: "Section 4, Figure 1"
assumes: ["[[SVHN]]", "[[CIFAR-10]]", "[[Training without data augmentation]]", "[[Centred Gaussian prior on the parameters]]", "[[Cross-entropy loss]]", "[[Stochastic gradient Markov chain Monte Carlo]]"]
excludes: ["[[Cold posterior effect]]"]
architectures: ["[[Convolutional networks]]"]
review: draft
---

With stochastic gradient Markov chain Monte Carlo on the full SVHN and CIFAR-10 datasets without data augmentation, temperature one is close to optimal and there is no sign of a cold posterior effect.

```quote
We run SG-MCMC on SVHN and CIFAR-10 without data augmentation.
As can be seen in Figure 1, we observe that SG-MCMC inference on the full dataset $\mathcal{D}$ does not show any sign of a CPE, i.e. $T=1$ is close to optimal.
From this we can conclude that either SG-MCMC inference is accurate enough for this specific setting, or inaccurate inference is not necessary for the CPE to emerge.
We can also conclude that the curation of SVHN and CIFAR10 does not give rise to a CPE, which is somewhat surprising from Aitchison, (2020)’s consensus theory standpoint.
The curation hypothesis is discussed in more detail below.
```

## Method

The source runs stochastic gradient Markov chain Monte Carlo with the scheme of [[wenzel2020how]] on SVHN and CIFAR-10 without data augmentation, using ResNet-20 networks with standard normal priors over the parameters (Section 4 and Appendix D). It reports test cross-entropy as a function of temperature in Figure 1 and reports the expected calibration error and accuracy for the same runs in Appendix E.2 (Figures 10 and 11).

## Remarks

- The source notes that this is somewhat surprising from the consensus-curation account, since both datasets are curated, and argues that curation alone does not produce the effect here.
