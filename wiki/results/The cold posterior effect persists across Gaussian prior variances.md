---
type: result
summary: On CIFAR-10 with a ResNet-20 and random crops and flips, the cold posterior effect is present for every Gaussian prior variance tried.
rigor: empirical
provenance: published
source: "[[wenzel2020how]]"
locator: "Section 5.2, Figure 12"
assumes: ["[[CIFAR-10]]", "[[Data augmentation by random crops and horizontal flips]]", "[[Centred Gaussian prior on the parameters]]", "[[Cross-entropy loss]]", "[[Stochastic gradient Markov chain Monte Carlo]]"]
shows: ["[[Cold posterior effect]]"]
architectures: ["[[Convolutional networks]]"]
review: draft
---

For a ResNet-20 on [[CIFAR-10]] with random crops and horizontal flips, replacing the standard normal prior by an isotropic Gaussian prior of another variance does not remove the cold posterior effect: the optimal temperature is significantly below one for every prior variance tried. The source also finds that the performance is poor at all temperatures for its smallest prior variance.

```quote
Figure 12: ResNet-20/CIFAR-10 predictive performance as a function of temperature $T$ for different priors $p({\bm{\theta}})=\mathcal{N}(0,\sigma)$. The cold posterior effect is present for all choices of the prior variance $\sigma$. For all models the optimal temperature is significantly smaller than one and for $\sigma=0.001$ the performance is poor for all temperatures. There is no “simple” fix of the prior.
```

## Method

The source varies the variance of the isotropic Gaussian prior over the parameters of the ResNet-20 and plots test accuracy and test cross-entropy as a function of temperature for each prior variance (Section 5.2, Figure 12). The remaining setup is the CIFAR-10 experiment of the paper: random flips, zero-padding and random crops, cross-entropy loss and stochastic gradient Markov chain Monte Carlo.

## Remarks

- The source concludes that there is no simple fix of the prior by rescaling its variance, and Appendix L reports that a He-scaled prior also retains the effect.
