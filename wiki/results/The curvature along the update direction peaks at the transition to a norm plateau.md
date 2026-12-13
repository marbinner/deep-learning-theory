---
type: result
summary: On four algorithmic datasets the quadratic form of the loss Hessian along the optimizer's update momentarily peaks and settles back down whenever the last-layer weight norm stops growing.
rigor: empirical
provenance: published
source: "[[thilak2022slingshot]]"
locator: "Section 3.1, Figure 3; Appendix A.1"
assumes: ["[[Adam]]", "[[Cross-entropy loss]]"]
about: ["[[Slingshot mechanism]]"]
unreported: [data, target, architecture, initialization, regime]
supports: ["[[The adaptive denominator makes the last-layer norm growth stall at high curvature]]"]
review: draft
---

Let $H_t$ be the Hessian of the training loss at step $t$ and $u_t$ the update of the optimizer at that step, and measure the curvature along the trajectory by

$$\frac{1}{\lVert u_t \rVert^2} u_t^\top H_t u_t .$$

On the four algorithmic datasets of the source — addition, subtraction, multiplication and division modulo a prime — this quantity momentarily peaks and settles back down whenever the norm of the last layer's weights reaches a plateau, so the peak sits near the transition between the norm growth phase and the plateau phase.

The source says it takes the measurement as evidence for the hypothesis that the cycles happen in the vicinity of high loss curvature, and it says the small-dimensional synthetic dataset is what makes the measure easy to compute and uses it there to examine the interplay between the cycles and generalization on a four-layer fully connected network trained with [[Adam]]. It reports the measure's evolution only on the four arithmetic datasets.

> [!notation]
> - $u_t$ — the parameter update of the optimizer at step $t$.

```quote
Let $\mathcal{H}_{t}$ denote the local hessian matrix of the loss, and $u_{t}$ the parameter update at time $t$ given the optimization algorithm of choice. We use the local curvature along the trajectory of the optimizer, given by $\frac{1}{\|u_{t}\|^{2}}u_{t}^{\top}\mathcal{H}_{t}u_{t}$, as a curvature measure. Across the arithmetic datasets from [17], whenever the last layer weight norm plateaus, the curvature measure momentarily peaks and settles back down.
```

## Method

The curvature is measured as the quadratic form of the Hessian of the training loss along the optimizer's own update vector, divided by the squared norm of that update, at steps through the late part of training on each of the four arithmetic datasets of the source (Figure 3). The source also says that the synthetic dataset of Appendix A.1, which is small dimensional, allows this measure to be computed easily, and uses it there to examine the interplay between the cycles and generalization. The source does not report how the Hessian–vector product is computed, on how many samples, or at what spacing of steps.

## Remarks

- The source states this as evidence for a hypothesis, not as a claim that the peak causes the plateau, and it does not report a threshold value of the curvature at which the plateau begins.
- The measure is a curvature along one direction, the update of the optimizer, and not the largest eigenvalue of the Hessian, which is what [[Edge of stability]] measures. The source does cite that work, for the rise of the spectral norm under full-batch gradient descent, and it names its own measure "update sharpness"; what it does not do is report values of the largest eigenvalue alongside its own measure.
- The note records no condition on the data or the architecture because the source reports the measure for several datasets and models and gives no single setting; the datasets named in the statement are those of Figure 3.