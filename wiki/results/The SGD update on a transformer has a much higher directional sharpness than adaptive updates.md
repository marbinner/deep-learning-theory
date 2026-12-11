---
type: result
summary: On transformer training, the SGD update direction has a much larger directional sharpness than the update directions of Adam, Adafactor, Lion and signSGD, measured under the same local geometry.
rigor: empirical
provenance: published
source: "[[pan2023toward]]"
locator: "Section 3.2, Table 1 and Figures 2 to 4"
assumes: ["[[The Stack]]", "[[Stochastic gradient descent with momentum]]", "[[Adam]]", "[[Adafactor]]"]
unreported: [initialization, objective]
quantity: ["[[Directional sharpness]]"]
architectures: ["[[Transformers]]"]
about: ["[[Why adaptive methods beat SGD on transformers]]"]
review: draft
---

At points of a training run of a transformer, the [[Directional sharpness|directional sharpness]] of the update direction of [[Stochastic gradient descent with momentum|SGD with momentum]] is much larger than that of [[Adam]], [[Adafactor]], [[Lion]] and signSGD, all of them used with momentum. The source measures this on a GPT-Neo model trained on [[The Stack]] for Python code generation, and reports the same ordering on a T5 model trained on machine translation, where the ratio of the directional sharpness to that of SGD is 0.029 for Adam, $6.9 \times 10^{-6}$ for Adafactor and 0.014 for Lion. Clipping the largest gradient coordinates at every step lowers the directional sharpness of every algorithm the source clips, for SGD with the top 10% of coordinates clipped by a factor of about 16.

```quote
Empirically, we observe that there can be a significant gap between the directional sharpness in the update direction of different optimization algorithms. In particular, the directional sharpness is much lower for adaptive algorithms than for SGD.
```

## Method

The algorithms are compared under the same local geometry: at points of a training run the source computes the update each algorithm would take, using pseudo-update steps for the momentum so that it is computed from the same sequence of gradients rather than from a separate run (Section 3.2). The directional sharpness is the curvature of the training loss along that direction, and the source also plots the loss along the direction for step sizes normalized by the norm of the update (Figures 2 to 4). The models are a small T5 on the opus books English-French corpus and a GPT-Neo on Python code from The Stack, both trained with the algorithms the paper lists (Section 5, Appendix B). The ratios quoted are from Table 1, which reports the machine-translation run.

## Remarks

- The quantity is the curvature along the update direction, not the [[Sharpness (definition)|sharpness]], which is the largest eigenvalue of the Hessian; the source argues that the direction an algorithm takes matters more than the worst direction.
- The source attributes the large sharpness of SGD to a few coordinates with large gradient and large curvature, and states the positive correlation between the coordinates of the gradient and of the Hessian as a conjecture, supported by a Gauss-Newton approximation (Section 4.2, Appendix D).
- The measurement is of the loss landscape at points of a run and does not by itself give a convergence rate; the paper argues from the landscape to the speed of convergence and reports that clipping speeds up training on its two tasks.
- The paper reports that the ordering can reverse on images: on ResNet classification the directional sharpness of adaptive methods can be worse than that of SGD (Appendix E).