---
type: definition
kind: object
family: activation
summary: "The scaled exponential linear unit: the exponential linear unit multiplied by a constant, with two constants that fix the zero mean, unit variance fixed point of self-normalizing networks."
axis: architecture
source: "[[klambauer2017self]]"
locator: "Equation (2), Section 2"
formula: "\\varphi_{\\mathrm{SELU}}(u) = \\lambda_{\\mathrm{s}} \\begin{cases} u & \\text{if } u > 0 \\\\ \\alpha_{\\mathrm{s}}\\,\\mathrm{e}^{u} - \\alpha_{\\mathrm{s}} & \\text{if } u \\le 0 \\end{cases}"
smooth: no
monotone: yes
bounded: no
positively-homogeneous: no
polynomial: no
gated: no
review: draft
---

**The scaled exponential linear unit** (SELU) is the activation, of two positive constants $\alpha_{\mathrm{s}}$ and $\lambda_{\mathrm{s}}$,

$$\varphi_{\mathrm{SELU}}(u) = \lambda_{\mathrm{s}} \begin{cases} u & \text{if } u > 0, \\[2pt] \alpha_{\mathrm{s}}\,\mathrm{e}^{u} - \alpha_{\mathrm{s}} & \text{if } u \le 0, \end{cases}$$

the exponential linear unit multiplied by a constant above one. Its two branches meet at zero with the same value, $0$, and the source asks that the curve be continuous, so that variance damping and variance increase are equalized at a fixed point. The negative branch rises from the saturation value $-\lambda_{\mathrm{s}}\alpha_{\mathrm{s}}$ to that value at zero, and the positive branch is the line of slope $\lambda_{\mathrm{s}}$. The source's construction of self-normalizing networks fixes the two constants at the pair $\alpha_{\mathrm{01}} \approx 1.6733$ and $\lambda_{\mathrm{01}} \approx 1.0507$ that puts the fixed point of the layer-to-layer map of the moments of a layer's activations at zero mean and unit variance; [[Self-normalizing network activation]] is that activation with those constants, and [[Self-normalizing feed-forward network]] is the property it gives the networks built from it. The source says it obtained the function by multiplying the exponential linear unit by a constant larger than one, so that the slope of the positive branch is above one, and lists among the properties it requires negative and positive values to control the mean, saturation regions where the derivative approaches zero to dampen a variance that is too large, a slope above one to raise one that is too small, and a continuous curve.

```quote
For the activation function, we propose ‘‘scaled exponential linear units’’ (SELUs) to render a FNN as self-normalizing. The SELU activation function is given by

$\displaystyle\selu(x)\ $ $\displaystyle=\ \lambda\ \begin{cases}x&\text{if }x>0\\
\alpha e^{x}-\alpha&\text{if }x\leqslant 0\end{cases}\ .$

(2)

[...] We met these properties of the activation function by multiplying the exponential linear unit (ELU) [7] with $\lambda>1$ to ensure a slope larger than one for positive net inputs.
```

> [!notation]
> - $\varphi_{\mathrm{SELU}}$ — the scaled exponential linear unit: the activation above with the two constants of this definition.
> - $\alpha_{\mathrm{s}}$ — the first constant of the scaled exponential linear unit: the negative branch rises from its saturation value $-\lambda_{\mathrm{s}}\alpha_{\mathrm{s}}$ to zero.
> - $\lambda_{\mathrm{s}}$ — the second constant of the scaled exponential linear unit: the slope of its positive branch.
> - $u$ — the argument of the activation.

## Remarks

- The activation is not smooth: it is the identity on the positive half-line and $\alpha_{\mathrm{s}}\,\mathrm{e}^{u} - \alpha_{\mathrm{s}}$ on the non-positive half-line, and the two pieces meet at $u = 0$ with the value $0$, but not with the same slope. The derivative of the negative branch at $u = 0$ is $\lambda_{\mathrm{s}}\alpha_{\mathrm{s}} \approx 1.7581$ and that of the positive branch is $\lambda_{\mathrm{s}} \approx 1.0507$; since $\alpha_{\mathrm{s}} \ne 1$ they differ, so the activation is continuous but not differentiable at $u = 0$. This is a computation of this wiki from the formula. The source asks for a continuous curve and gives no derivative of the SELU, and never calls it smooth.
- The activation is monotone: each branch is increasing and the value at zero is the largest value of the negative branch and the smallest of the positive one, so the function never decreases. Its values are bounded below by the saturation value $-\lambda_{\mathrm{s}}\alpha_{\mathrm{s}}$ and unbounded above, so it is not bounded. It is not a polynomial, and it is not positively homogeneous: scaling the argument by a positive number does not scale the output by the same number, because the negative branch is exponential.
- The source fixes the constants through the layer-to-layer map of the moments of the activations: the pair $\alpha_{\mathrm{01}} \approx 1.6733$ and $\lambda_{\mathrm{01}} \approx 1.0507$ solves the fixed-point equations of the map at zero mean and unit variance, with closed forms that the source gives in its Equation (14). The map, the fixed point and the theorem that it is stable and attracting are [[Self-normalizing network activation]] and [[Self-normalizing feed-forward network]], and are not restated here.
- The source writes the activation as `selu(x)` with `alpha` and `lambda` for the two constants; here it is $\varphi_{\mathrm{SELU}}(u)$, $\alpha_{\mathrm{s}}$ and $\lambda_{\mathrm{s}}$, as in [[Self-normalizing network activation]], since $\lambda$ is the penalty strength throughout the wiki.
- The source says that an SNN cannot be derived with (scaled) rectified linear units, sigmoid units, hyperbolic tangent units or leaky rectified linear units, and lists the four properties above that an activation must have for this; it offers no proof that no such map exists for them.
