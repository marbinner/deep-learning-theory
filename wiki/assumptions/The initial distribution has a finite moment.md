---
type: assumption
summary: The initial parameters have a finite moment of order twice the square of the Hölder exponent of the objective gradient.
axis: initialization
source: "[[nguyen2019first]]"
locator: "A 6"
review: draft
---

The initial parameters satisfy

$$\mathbb{E}\lVert\theta_0\rVert^{2\gamma^2}<\infty,$$

where $\gamma$ is the Hölder exponent of the gradient of the objective from [[The objective gradient is Holder continuous and dissipative]].

```quote
where $\varepsilon$ is as in (7), the constants $m,M,b$ are defined by A3– A5 and

$\displaystyle K_{1}\triangleq$
$\displaystyle\frac{CM^{2+2\gamma}3^{\gamma}}{\varepsilon^{2}\sigma^{2}}\max\Big\{(2(b+m))^{\gamma^{2}},2^{\gamma^{2}}B^{2\gamma^{2}},d\varepsilon^{2\gamma^{2}}R_{1},d\varepsilon^{2\gamma^{2}}R_{2}\Big\},$

$\displaystyle K_{2}\triangleq$
$\displaystyle\frac{CM^{2+2\gamma}3^{\gamma}}{2\varepsilon^{2}\sigma^{2}}\Big(\mathbb{E}\|{W}(0)\|^{2\gamma^{2}}+{B^{2}}/{M^{2}}\Big),$
```

> [!notation]
> - $\gamma$ — the Hölder exponent of the objective gradient.
> - $\theta_0$ — the initial parameters.

## Remarks

- The condition enters the constant $K_2$ of [[The step size satisfies the finite-time first-exit bound]]; without it $K_2$ need not be finite.
- For the range $\frac{1}{2}<\gamma<1/\sqrt{2}$ of the source, the exponent $2\gamma^2$ lies between $1/2$ and $1$. A finite second moment implies $\mathbb{E}\lVert\theta_0\rVert^{2\gamma^2}<\infty$ by Lyapunov's inequality, but this condition does not imply a finite second moment.
