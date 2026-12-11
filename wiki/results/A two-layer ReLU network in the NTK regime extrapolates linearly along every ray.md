---
type: result
summary: A two-layer ReLU network trained in the NTK regime becomes linear along every ray from the origin at a rate of order one over the distance, so it extrapolates only functions that are almost linear away from the data.
rigor: proved
kind: theorem
provenance: published
source: "[[xu2021how]]"
locator: "Theorem 1"
assumes: ["[[Two-layer ReLU network trained in the NTK regime]]"]
independent-of: [data, target]
about: ["[[Extrapolation of neural networks]]"]
models: ["[[Two-layer network]]"]
review: draft
---

Let $f$ be a [[Two-layer ReLU network trained in the NTK regime|two-layer ReLU network trained in the neural tangent kernel regime]] on any training set. For every direction $v$ and every distance $\rho$ along it, write $x_0 = \rho v$. Then for every step $h > 0$,

$$f(x_0 + h v) - f(x_0) \longrightarrow s_v\,h \qquad (\rho \to \infty),$$

where $s_v$ is a constant that depends on the direction and on the training data. Moreover, for every $\varepsilon > 0$ the convergence holds once $\rho = O(1/\varepsilon)$.

> [!notation]
> - $v$ — the direction of the ray from the origin.
> - $\rho$ — the distance from the origin along the ray.
> - $h$ — a step along the same ray.
> - $s_v$ — the slope of the network's output along the ray in the direction $v$; the source writes `\beta_{v}`.
> - $\varepsilon$ — the accuracy of the linear approximation.

```quote
Suppose we train a two-layer ReLU MLP $f:\mathbb{R}^{d}\rightarrow\mathbb{R}$ with squared loss in the NTK regime. For any direction ${\bm{v}}\in\mathbb{R}^{d}$, let $\bm{x}_{0}=t{\bm{v}}$. As $t\rightarrow\infty$, $f(\bm{x}_{0}+h{\bm{v}})-f(\bm{x}_{0})\rightarrow\beta_{{\bm{v}}}\cdot h$ for any $h>0$, where $\beta_{{\bm{v}}}$ is a constant linear coefficient. Moreover, given $\epsilon>0$, for $t=O(\frac{1}{\epsilon})$, we have $|\frac{f(\bm{x}_{0}+h{\bm{v}})-f(\bm{x}_{0})}{h}-\beta_{{\bm{v}}}|<\epsilon$.
```

## Proof

In the source, Appendix B.1: in the NTK regime the network output is the minimum-norm solution in the reproducing kernel Hilbert space of the neural tangent kernel, and the feature map of a two-layer ReLU network is linear in the input once the indicators of the units are fixed, which they are along a ray for large enough distance.

## Remarks

- The theorem holds for any training set and any target: the linear coefficient and the constant terms in the rate depend on the training data, and the coefficient depends on the direction as well.
- The rate is in the distance along the ray, not in the sample size or the width. The width is already infinite in the regime, and the sample size is fixed.
- The source reports that the linear extrapolation is visible in experiments with other depths, widths, learning rates and batch sizes (Appendix C.1 and C.2), but proves it for two layers.
- The corresponding statement for a ReLU network at any weights, without training and without a rate, is [[A ReLU network is asymptotically linear along every ray from the origin]].
