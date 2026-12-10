---
type: assumption
axis: architecture
summary: The kernel is an inner-product kernel whose profile is five times continuously differentiable, with its value and its second, third and fourth derivatives zero at the origin and unit first derivative.
source: "[[latourellevigeant2026generalization]]"
locator: "Assumption 6"
review: draft
---

The model class is the reproducing kernel Hilbert space of an inner-product kernel $K(x, x') = h(\langle x, x' \rangle / d)$, where $h$ is five times continuously differentiable, $h(0) = 0$, $h'(0) = 1$, $h^{(k)}(0) = 0$ for $k = 2, 3, 4$, and its fifth derivative grows at most exponentially in the absolute value of its argument.

```quote
Assumption 6 (Kernel regularity for reverse process) . The kernel is a positive definite inner-product kernel of the form $K({\bm{x}},{\bm{x}}^{\prime})=h(\langle{\bm{x}},{\bm{x}}^{\prime}\rangle/d)$. The kernel function $h:\mathbb{R}\to\mathbb{R}$ is five times continuously differentiable, with $h(0)=0$, $h^{\prime}(0)=1$, and $h^{(k)}(0)=0$ for $k\in\{2,3,4\}$. Furthermore, there exists a constant $C\geq 1$ such that $|h^{(5)}(x)|\leq Ce^{C|x|}$ for all $x\in\mathbb{R}$.
```

> [!notation]
> - $h$ — the profile of the kernel: the function of the inner product per dimension whose value is the kernel.
> - $u$ — the argument of $h$: the inner product of two inputs divided by the input dimension.

## Remarks

- This is the source's stronger kernel condition, used where the reverse process is analysed. It asks for two more derivatives than [[Inner-product kernel with three continuous derivatives]] and for the second, third and fourth derivatives of the profile to vanish at the origin.
- The vanishing of the moments at the origin removes the constant and low-degree spikes of the kernel expansion from the linearization (Remark C.1 of the source).
