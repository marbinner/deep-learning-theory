---
type: definition
kind: object
family: activation
variant-of: "[[ELU]]"
formula: "\\begin{cases} x & \\text{if } x \\ge 0, \\\\ \\alpha\\left(\\exp\\left(\\frac{x}{\\alpha}\\right) - 1\\right) & \\text{if } x < 0 \\end{cases}"
smooth: no
monotone: yes
bounded: no
positively-homogeneous: no
polynomial: no
gated: no
summary: "The continuously differentiable exponential linear unit, the exponential linear unit reparametrized so that its derivative is continuous at zero for every nonzero value of its shape parameter."
axis: architecture
source: "[[barron2017continuously]]"
locator: "Equation (3)"
review: draft
---

**The continuously differentiable exponential linear unit** (CELU) is the activation

$$\varphi(x) = \begin{cases} x & \text{if } x \ge 0, \\ \alpha\left(\exp\left(\frac{x}{\alpha}\right) - 1\right) & \text{if } x < 0, \end{cases}$$

with a shape parameter $\alpha$. It is the [[ELU]] with the negative branch divided by $\alpha$ inside the exponential, so that its derivative,

$$\varphi'(x) = \begin{cases} 1 & \text{if } x \ge 0, \\ \exp\left(\frac{x}{\alpha}\right) & \text{if } x < 0, \end{cases}$$

tends to one at zero from both sides for every nonzero $\alpha$. The source introduces this reparametrization for that reason: the ELU is not continuously differentiable at zero when $\alpha \ne 1$, while the CELU has a continuous derivative for every nonzero $\alpha$. For $\alpha > 0$ the derivative is positive and at most one, so the activation is non-decreasing and its derivative is bounded. It is the identity on the positive half-line, and for $\alpha > 0$ its negative branch rises from $-\alpha$ toward zero, so it is unbounded above and bounded below; as $\alpha \to 0^+$ it tends to the rectified linear unit, and as $\alpha \to \infty$ it tends to the identity.

```quote
Our alternative parametrization of the ELU, which we dub “CELU”, is simply the ELU where the activation for negative values has been modified to ensure that the derivative at $x=0$ for all values of $\alpha$ is $1$:

$\displaystyle\operatorname{CELU}(x,\alpha)={\begin{cases}x&{\mbox{if }}x\geq 0\\
\alpha\left(\exp\left({x\over\alpha}\right)-1\right)&{\mbox{otherwise}}\end{cases}}$

(3)
```

> [!notation]
> - $\alpha$ — the hyperparameter of the exponential linear unit: the value $-\alpha$ at which its negative branch saturates.

## Remarks

- The activation is continuously differentiable for every nonzero $\alpha$, which is the property the source introduces it for, but it is not infinitely differentiable: its second derivative is $1/\alpha$ immediately to the left of zero and $0$ to the right, so it jumps at zero. It is therefore not smooth in the sense of that property, although it is smooth on each side of zero.
- The derivative in Equation (5) is positive for $\alpha > 0$, so the function is strictly increasing; it is the identity and unbounded above for non-negative arguments, and its negative branch takes values between $-\alpha$ and zero, so its values do not lie in a bounded interval.
- It is not positively homogeneous: multiplying an input by a positive number does not multiply the output by the same number in general. The source's scale similarity in Equation (6) scales the shape parameter together with the input and divides the output by the same factor; it is not homogeneity at fixed $\alpha$.
- It is not a polynomial, since the negative branch is exponential, and it is not gated, since it is a function of one input and not a product of two projections of it.
- When $\alpha = 1$ the CELU is the ELU (Equation (4)); as $\alpha \to 0^+$ it tends to the rectified linear unit and as $\alpha \to \infty$ to the identity (Equations (7) and (8)).
