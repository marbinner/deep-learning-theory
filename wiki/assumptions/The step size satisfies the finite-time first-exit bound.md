---
type: assumption
summary: The learning rate is positive and lies below an explicit minimum of five bounds depending on the tolerance, the finite horizon and the constants of the objective and noise.
axis: algorithm
source: "[[nguyen2019first]]"
locator: "A 6"
review: draft
---

For a tolerance $\delta>0$, a finite horizon $T=N\eta$ and a constant $C>0$, the step size $\eta>0$ satisfies

$$\eta\le\min\left\{1,\frac{\kappa_1}{M^2},\left(\frac{\delta^2}{2A_1T^2}\right)^{\frac{1}{\gamma^2+2\gamma-1}},\left(\frac{\delta^2}{2A_2T^2}\right)^{\frac{1}{2\gamma}},\left(\frac{\delta^2}{2A_3T^2}\right)^{\frac{\alpha}{2\gamma}},\left(\frac{\delta^2}{2A_4T^2}\right)^{\frac{1}{\gamma}}\right\},$$

where $A_1,A_2,A_3,A_4$ are the positive constants of Assumption A6 of [[nguyen2019first]], which depend on $C$, the objective constants $\kappa_1,M,\kappa_0,G$, the Hölder exponent $\gamma$, the tail index $\alpha$, the parameter dimension $p$, the noise parameters $\varepsilon,\sigma_{\mathrm{g}}$, and the moment $\mathbb{E}\lVert\theta_0\rVert^{2\gamma^2}$.

```quote
For a given $\delta>0$, $t=K\eta$, and for some $C>0$, the step-size satisfies the following condition:

$\displaystyle 0<\eta\leq\min\Big\{1,\frac{m}{M^{2}},\Big(\frac{\delta^{2}}{2K_{1}t^{2}}\Big)^{\frac{1}{\gamma^{2}+2\gamma-1}},\Big(\frac{\delta^{2}}{2K_{2}t^{2}}\Big)^{\frac{1}{2\gamma}},\Big(\frac{\delta^{2}}{2K_{3}t^{2}}\Big)^{\frac{\alpha}{2\gamma}},\Big(\frac{\delta^{2}}{2K_{4}t^{2}}\Big)^{\frac{1}{\gamma}}\Big\},$

where $\varepsilon$ is as in (7), the constants $m,M,b$ are defined by A3– A5 and

$\displaystyle K_{1}\triangleq$
$\displaystyle\frac{CM^{2+2\gamma}3^{\gamma}}{\varepsilon^{2}\sigma^{2}}\max\Big\{(2(b+m))^{\gamma^{2}},2^{\gamma^{2}}B^{2\gamma^{2}},d\varepsilon^{2\gamma^{2}}R_{1},d\varepsilon^{2\gamma^{2}}R_{2}\Big\},$

$\displaystyle K_{2}\triangleq$
$\displaystyle\frac{CM^{2+2\gamma}3^{\gamma}}{2\varepsilon^{2}\sigma^{2}}\Big(\mathbb{E}\|{W}(0)\|^{2\gamma^{2}}+{B^{2}}/{M^{2}}\Big),$

$\displaystyle K_{3}\triangleq$
$\displaystyle\frac{M^{2}3^{\gamma}\varepsilon^{2\gamma-2}d^{2\gamma}}{2\sigma^{2}}\Big(\frac{2^{2\gamma}\Gamma((1+2\gamma)/2)\Gamma(1-2\gamma/\alpha)}{\Gamma(1/2)\Gamma(1-\gamma)}\Big),$

$\displaystyle K_{4}\triangleq$
$\displaystyle\frac{M^{2}3^{\gamma}\varepsilon^{2\gamma-2}d^{2\gamma}}{2\sigma^{2}}\Big(2^{\gamma}{\Gamma(\frac{2\gamma+1}{2})}/{\sqrt{\pi}}\Big),$

with

$$R_{1}\triangleq\Big(\frac{2^{2\gamma^{2}}\Gamma((1+2\gamma^{2})/2)\Gamma(1-2\gamma^{2}/\alpha)}{\Gamma(1/2)\Gamma(1-\gamma^{2})}\Big),R_{2}\triangleq\Big(2^{\gamma^{2}}{\Gamma\left(\frac{2\gamma^{2}+1}{2}\right)}/{\sqrt{\pi}}\Big)\Big).$$
```

> [!notation]
> - $\delta$ — the tolerance in the probability comparison.
> - $T$ — the finite horizon, equal to $N\eta$.
> - $N$ — the number of discrete steps in the horizon.
> - $C$ — a positive constant in the step-size bounds.
> - $A_1$, $A_2$, $A_3$, $A_4$ — the positive constants defined in Assumption A6 of the source; the source writes them `K_1,\dots,K_4`.
> - $\kappa_1$ — the coefficient of the dissipative inward drift in the objective gradient assumption.
> - $\kappa_0$ — the additive constant in the dissipative bound.
> - $M$ — the Hölder constant of the objective gradient.
> - $G$ — the bound on the objective gradient at the origin.
> - $\gamma$ — the Hölder exponent of the objective gradient.
> - $\alpha$ — the tail index of the stable noise.
> - $\varepsilon$ — the noise amplitude.
> - $\sigma_{\mathrm{g}}$ — the scalar scale of the Gaussian noise component.
> - $R_1,R_2$ — the positive constants in the definition of $A_1$ (the source's $K_1$); they are not the risk $R$.

## Remarks

- The source writes the Gaussian scale as `\sigma`, the bound at the origin as `B`, the dissipative constants as `m,b` and the step-size constants as `K_1,\dots,K_4`; the wiki writes $\sigma_{\mathrm{g}}$, $G$, $\kappa_1,\kappa_0$ and $A_1,\dots,A_4$ in the statement, while the quote keeps the source's symbols.
- The bound becomes stricter as the horizon $T$ grows: the powers of $T^{-2}$ in the four terms show explicitly how the step size must shrink with the number of steps.
