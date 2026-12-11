---
type: assumption
summary: The activation is a scaled exponential linear unit with the paper's constants, so that the moments of the activations of a layer are drawn to a fixed point.
axis: architecture
source: "[[klambauer2017self]]"
locator: "Equation (2), Definition 1, Theorem 1"
review: draft
---

The activation is the **scaled exponential linear unit**: for two positive constants $\alpha_{\mathrm{s}}$ and $\lambda_{\mathrm{s}}$,

$$\varphi(u) = \lambda_{\mathrm{s}} \begin{cases} u & \text{if } u > 0, \\[2pt] \alpha_{\mathrm{s}}\,\mathrm{e}^{u} - \alpha_{\mathrm{s}} & \text{if } u \le 0, \end{cases}$$

with the values $\alpha_{\mathrm{s}} = \alpha_{\mathrm{01}} \approx 1.6733$ and $\lambda_{\mathrm{s}} = \lambda_{\mathrm{01}} \approx 1.0507$ that put the fixed point of the layer-to-layer map of the mean and the variance of the activations at zero mean and unit variance.

```quote
For the activation function,
we propose ‘‘scaled exponential linear units’’ (SELUs) to render a FNN
as self-normalizing. The SELU activation function is given by

$\displaystyle\selu(x)\ $
$\displaystyle=\ \lambda\ \begin{cases}x&\text{if }x>0\\
\alpha e^{x}-\alpha&\text{if }x\leqslant 0\end{cases}\ .$

(2)

SELUs allow to construct a mapping $g$ with properties that lead to SNNs.
SNNs cannot be derived with (scaled)
rectified linear units (ReLUs), sigmoid units, $\tanh$ units, and leaky
ReLUs.
The activation function is required to have
(1) negative and positive values for controlling the mean,
(2) saturation regions (derivatives approaching zero) to dampen the variance if
it is too large in the lower layer,
(3) a slope larger than one to increase the variance if
it is too small in the lower layer,
(4) a continuous curve.
The latter ensures a fixed point, where variance damping is equalized by variance increasing.
We met these properties of the activation function by multiplying the exponential linear
unit (ELU) [7] with $\lambda>1$ to ensure a slope larger than one
for positive net inputs.
```

> [!notation]
> - $\varphi_{\mathrm{SELU}}$ — the scaled exponential linear unit: the activation above with the two constants of this definition.
> - $\alpha_{\mathrm{s}}$ — the first constant of the scaled exponential linear unit: the negative branch rises from its saturation value $-\lambda_{\mathrm{s}}\alpha_{\mathrm{s}}$ to zero.
> - $\lambda_{\mathrm{s}}$ — the second constant of the scaled exponential linear unit: the slope of its positive branch.
> - $\alpha_{\mathrm{01}}$, $\lambda_{\mathrm{01}}$ — the values of those two constants at the fixed point of zero mean and unit variance.
> - $u$ — the argument of the activation.
> - $\mu$, $\nu$ — the mean and the variance, across the units of one layer, of its activations.
> - $\omega_{\mathrm{w}}$, $\tau_{\mathrm{w}}$ — the sum of the weights of one unit and the sum of their squares.

The source writes this activation as `selu` and the two constants as `alpha` and `lambda`; here they are $\varphi_{\mathrm{SELU}}$, $\alpha_{\mathrm{s}}$ and $\lambda_{\mathrm{s}}$, since $\lambda$ is the penalty strength throughout the wiki and $m$ is the width.

## Remarks

- The assumption names the activation: it fixes the function and its two constants, and says nothing about the weights. The source's Theorem 1 restricts four variables to intervals — the mean and the variance of a layer's activations, $\mu \in [-0.1, 0.1]$ and $\nu \in [0.8, 1.5]$, and the two weight moments of a unit, $\omega_{\mathrm{w}} \in [-0.1, 0.1]$ and $\tau_{\mathrm{w}} \in [0.95, 1.1]$ — and the initialization the paper uses is Gaussian weights with mean zero and variance $1/n$. Those are conditions on the moments of the activations and of the weights, not on the activation, so this assumption does not state them; the statement that uses this assumption records them.
- The four properties the source asks of such an activation are, in its words: negative and positive values for controlling the mean, saturation regions where the derivative approaches zero to dampen the variance when it is too large in the layer below, a slope larger than one to increase the variance when it is too small, and a continuous curve. The source says that it cannot derive an SNN from scaled or unscaled rectified linear units, sigmoid units, $\tanh$ units or leaky rectified linear units; it offers no proof that no such map exists for them.
- This is one activation, not the general notion: [[Self-normalizing feed-forward network]] is the property, and this assumption is one activation for which the source proves that property.
- The activation is continuous and is not a polynomial, so it meets [[Continuous activation]] and [[Non-polynomial activation]]. Its derivative is at most $\lambda_{\mathrm{s}}$ on the positive branch and strictly below $\lambda_{\mathrm{s}}\alpha_{\mathrm{s}}$ on the negative one, so it is Lipschitz continuous and meets [[Lipschitz continuous activation]]; that bound on the derivative is a computation of this wiki, and the source states no bound on it. It is bounded below, by $-\lambda_{\mathrm{s}}\alpha_{\mathrm{s}}$, and not above, but it does meet [[Activation with a linear envelope]]: it is linear above and tends to $-\lambda_{\mathrm{s}}\alpha_{\mathrm{s}}$ below, and [[matthews2018gaussian]] names the ELU and the SeLU among the nonlinearities that have the property.
