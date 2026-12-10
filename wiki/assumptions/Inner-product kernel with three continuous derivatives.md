---
type: assumption
axis: architecture
summary: The kernel is an inner-product kernel whose profile is three times continuously differentiable, with value and second derivative zero at the origin and unit first derivative.
source: "[[latourellevigeant2026generalization]]"
locator: "Assumption 3"
review: draft
---

The model class is the reproducing kernel Hilbert space of an inner-product kernel $K(x, x') = h(\langle x, x' \rangle / d)$, where $h$ is three times continuously differentiable, $h(0) = h''(0) = 0$, $h'(0) = 1$, and its third derivative grows at most exponentially in the absolute value of its argument. The condition $h'(0) = 1$ is a normalization.

```quote
Assumption 3 (Kernel regularity) . The kernel is a positive definite inner-product kernel of the form $K({\bm{x}},{\bm{x}}^{\prime})=h(\langle{\bm{x}},{\bm{x}}^{\prime}\rangle/d)$. The kernel function $h:\mathbb{R}\to\mathbb{R}$ is three times continuously differentiable, with $h(0)=h^{\prime\prime}(0)=0$ and $h^{\prime}(0)=1$. Furthermore, there exists a constant $C\geq 1$ such that $|h^{\prime\prime\prime}(x)|\leq Ce^{C|x|}$ for all $x\in\mathbb{R}$.
```

> [!notation]
> - $h$ — the profile of the kernel: the function of the inner product per dimension whose value is the kernel.
> - $u$ — the argument of $h$: the inner product of two inputs divided by the input dimension.

## Remarks

- The kernel is an architecture in the sense of this wiki: it fixes the function class that the denoiser is chosen from. It describes a wide network in the lazy regime, not a trained deep network (Section 1.2 of the source).
- The source uses this condition for the training dynamics at moderate training time. Its analysis of the reverse process assumes two more derivatives; that is [[Inner-product kernel with five continuous derivatives]].
