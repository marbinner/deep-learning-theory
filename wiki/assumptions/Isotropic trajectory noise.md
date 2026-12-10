---
type: assumption
summary: At the end of training the trajectory covers the directions of the loss equally in the directions of the Hessian's column space, however curved each is, the qualitative prediction of the modified loss of the limiting dynamics.
axis: trajectory
source: "[[kunin2024limiting]]"
locator: "Section 7"
review: draft
---

At the end of training, the trajectory of the parameters covers the directions of the loss equally in the directions of the column space of the Hessian, however different the curvature along those directions is: this is the source's prediction for the modified loss, checked qualitatively on the top and thirtieth eigendirections of one ResNet-18 resumed on ImageNet (Section 7, Figure 4).

```quote
This striking prediction suggests that no matter how anisotropic the original training loss – as reflected by poor conditioning of the Hessian eigenspectrum – the training trajectory of the network will behave isotropically, since it is driven not by the original anisotropic loss, but a modified isotropic loss.
```

## Remarks

- This is the qualitative prediction of the modified loss of the limiting dynamics, Eq. (15) of the source: its curvature is proportional to $H^{-1}(H + \lambda I)$, which is a multiple of the identity on the column space of $H$ when the weight decay $\lambda$ is near zero. The condition is therefore a consequence of the other assumptions of the source, stated here as what the trajectory does, not as an extra hypothesis.
- The source supports it with one measurement: the trajectory of a pre-trained ResNet-18 resumed on ImageNet, projected onto the plane of the top and the thirtieth Hessian eigenvector, covers both directions equally while the loss contours are strongly anisotropic (Section 7, Figure 4). It reads the isotropy as qualitative evidence, not as a measurement of the ratios of the displacements.
- The condition is about the run and not about the loss: it is what the trajectory does at the end of training, and a statement that assumes it conditions on what training does.
- It is kept as a condition because the two results on the trajectory ([[A resumed trajectory moves at a speed the batch size and momentum set]], [[At the end of training the squared distance from the stopping point grows as a power law whose exponent the hyperparameters set]]) are stated under it; the source derives it from Assumptions 1–4, and a reader who prefers the derivation can drop it and keep the four.
