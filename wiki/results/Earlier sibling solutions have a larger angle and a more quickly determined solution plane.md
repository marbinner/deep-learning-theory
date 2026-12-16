---
type: result
summary: "For ResNet-20 on CIFAR-10 forked at different epochs, earlier siblings have a larger angle from the fork point and their difference plane aligns with the final one sooner."
rigor: empirical
provenance: published
source: "[[singh2024landscaping]]"
locator: "Section 2 and Figure 3"
about: ["[[Onset of linear connectivity]]", "[[Linear mode connectivity]]"]
uses: ["[[Error barrier]]"]
assumes: ["[[CIFAR-10]]", "[[Stochastic gradient descent with momentum]]"]
architectures: ["[[Convolutional networks]]"]
unreported: [initialization, objective]
review: draft
---

For ResNet-20 trained on [[CIFAR-10]] with [[Stochastic gradient descent with momentum|SGD with momentum]], the source forks the parent run at epochs 0, 1, 2 and 15 and trains the child networks to convergence with different samples of SGD noise. Measuring the angle between the final siblings at a base point that is either the origin or the fork point, it finds that the angle between earlier siblings is larger than that between later siblings, whichever base point is used. Measuring how early the sibling difference plane is determined, as the cosine similarity between the sibling difference at child step $t$ and the final sibling difference, it finds that the siblings forked earlier have their solution plane determined more quickly than later ones. At a lower learning rate the angles between siblings are even smaller and the solution plane is determined even faster (Section 2 and Figure 3; Appendix B.2.4).

```quote
Sibling angles and solution planes. [...] We observe that, regardless of the choice of the base point, the angle between earlier siblings is larger than that for later siblings, which is in line with our view, as shown pictorially in Figure 3 that the earlier ridges lead to more lateral or cross-sectional separation than later ridges.

In a similar vein, we check, for different forking points, how early is the sibling solution plane determined, as measured by cosine similarity between sibling difference at step $t$ of their training, ${\boldsymbol{\theta}}^{t}_{1}-{\boldsymbol{\theta}}^{t}_{2}$ and the final sibling difference ${{\boldsymbol{\theta}}^{\ast}_{1}}-{{\boldsymbol{\theta}}^{\ast}_{2}}$. The results are shown in Figure 3(a)(b), where we find that the siblings forked earlier have their solution plane determined most quickly than the later ones, which would occur if the former were indeed traversing on different sides of the planes and their cross-section largely determined rapidly into training.

Lastly, we also carry out a similar experiment when the models are trained with a lower learning rate, and the results for which we can be found in Figure 11(a). The angles between siblings are even less and the sibling solution plane gets determined even faster, further corroborating our hypothesis.
```

## Method

The source trains ResNet-20 on CIFAR-10 with SGD, following the hyper-parameters of [[frankle2020linear]]: 160 epochs, initial learning rate 0.1 reduced by a factor of 10 at epochs 80 and 120, weight decay $10^{-4}$, batch size 128 and momentum 0.9 (Appendix B.1). It forks the parent trajectory at epochs 0, 1, 2 and 15, trains the two children with different samples of SGD noise, and measures the sibling angle from the origin and from the fork point, and the cosine similarity between the sibling difference at child step $t$ and the final sibling difference. The source does not state the initialization distribution or name the training loss, so `initialization` and `objective` are listed as unreported.

## Remarks

- The result is empirical and descriptive: it measures the geometry of the final siblings and their evolution, not an indicator available before the children converge. Computing the angle uses the final child parameters, and computing the alignment of the solution plane uses the final sibling difference.
- The source presents these observations as support for its mountainside-and-ridge picture, in which earlier forks separate the siblings more laterally across a ridge and later forks only separate them along one slope. It leaves open whether an early geometric indicator predicts the final barrier (Section 4, Future Work).
