---
type: result
summary: On CIFAR-10H, training on about fifty human labels per image makes the gain from tempering far smaller than when training on a single label per image.
rigor: empirical
provenance: published
source: "[[aitchison2021statistical]]"
locator: "Section 5.3"
assumes: ["[[CIFAR-10H human labels]]", "[[Cross-entropy loss]]", "[[Stochastic gradient Langevin dynamics]]"]
architectures: ["[[Convolutional networks]]"]
unreported: [initialization]
review: draft
---

Training a ResNet18 on the approximately 50 human labels per image of CIFAR-10H produces much smaller tempering effects in test log-likelihood and accuracy than training on a single label per image; the source says the effect is dramatically reduced but not eliminated.

```quote
As expected, when training on the single-label from the original CIFAR-10 testset (blue lines Fig. 6BC), there are very large tempering effects.
In contrast, when training on the $\sim 50$ labels provided CIFAR-10H (orange), the effects of tempering are far smaller.
In a sense, this is not surprising — using 50 labellers in effect makes the likelihood 50 times stronger, which is very similar to applying tempering.
But this simplicity is the point: in the Bayesian setting we need to condition on all data — in our case all the labels, and once we do that, the cold posterior effect disappears.

Note that while tempering-effects are dramatically reduced, they have not been eliminated entirely.
```

## Method

The source trains on the 10,000 CIFAR-10 test images with their roughly 50 CIFAR-10H labels and tests on the 50,000 original CIFAR-10 training images with their single labels, comparing with training on the same 10,000 images under their single CIFAR-10 label (Section 5.3). It uses stochastic gradient Langevin dynamics with code adapted from Zhang et al. (2019), a ResNet18, momentum 0.9 and a cyclic cosine schedule; to keep the effective step size equal it divides the learning rate by the number of labellers, which leaves the stationary distribution unchanged (Section 5.3). It plots test log-likelihood and accuracy against the tempering constant for the two training sets (Section 5.3, Figure 6).

## Remarks

- The source attributes the residual tempering effect to the mismatch between the real setup and the ideal generative model and to noise in SGLD.
