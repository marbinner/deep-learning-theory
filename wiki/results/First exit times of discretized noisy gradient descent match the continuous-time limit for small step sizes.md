---
type: result
summary: For SGD with isotropic Gaussian noise and stable Lévy noise with independent components, an explicit step-size bound makes the finite-horizon first exit probability from a neighbourhood of a local minimum close to the continuous-time one.
rigor: proved
kind: theorem
provenance: published
source: "[[nguyen2019first]]"
locator: "Section 3, Theorem 2"
assumes: ["[[The objective gradient is Holder continuous and dissipative]]", "[[The gradient noise is isotropic Gaussian plus stable Levy noise]]", "[[The step size satisfies the finite-time first-exit bound]]", "[[The initial distribution has a finite moment]]"]
independent-of: [data, target, architecture, regime]
uses: []
shows: []
quantity: []
models: []
architectures: []
about: ["[[Escape from minima under SGD]]"]
review: draft
---

Let the objective $\mathcal{L}$ satisfy [[The objective gradient is Holder continuous and dissipative]] with constants $\gamma,M,G,\kappa_1,\kappa_0$ and tail index $\alpha$, and let the noisy gradient dynamics have [[The gradient noise is isotropic Gaussian plus stable Levy noise|isotropic Gaussian and stable Lévy noise]] with independent identically distributed stable components, amplitude $\varepsilon$, Gaussian scale $\sigma_{\mathrm{g}}$ and tail index $\alpha$. Let the step size satisfy [[The step size satisfies the finite-time first-exit bound]] for a tolerance $\delta>0$, horizon $T=N\eta$ and number of steps $N$, and let the initial parameters satisfy [[The initial distribution has a finite moment]]. The source also assumes that the continuous-time equation has a unique strong solution and an exponential integrability condition on the drift-to-noise ratio (Assumptions A1 and A2).

Let $\theta^\star$ be a local minimum of $\mathcal{L}$. For a radius $a>0$ and a signed inflation parameter $s$ equal to $\pm\bar\varepsilon$, define the continuous and discrete first exit times

$$\tau_{s,a}=\inf\{t\ge0:\lVert\theta_t-\theta^\star\rVert\notin[0,a+s]\},\qquad \bar\tau_{s,a}=\inf\{k\in\mathbb{N}:\lVert\theta_k-\theta^\star\rVert\notin[0,a+s]\}.$$

Then there exist constants $C_1,C_\alpha,C>0$, independent of $\eta$ and $\varepsilon$, such that

$$\mathbb{P}[\tau_{-\bar\varepsilon,a}>N\eta]-C_{N,\eta,\varepsilon,p,\bar\varepsilon}-\delta\le\mathbb{P}[\bar\tau_{0,a}>N]\le\mathbb{P}[\tau_{\bar\varepsilon,a}>N\eta]+C_{N,\eta,\varepsilon,p,\bar\varepsilon}+\delta,$$

where $p$ is the number of trainable parameters and

$$C_{N,\eta,\varepsilon,p,\bar\varepsilon}=\frac{C_1(N\eta(p\varepsilon+1)+1)^\gamma\exp(M\eta)M\eta}{\bar\varepsilon}+1-\Bigl(1-Cp\exp\bigl(-\bar\varepsilon^2\exp(-2M\eta)(\varepsilon\sigma_{\mathrm{g}})^{-2}/(16p\eta)\bigr)\Bigr)^N+1-\Bigl(1-C_\alpha p^{1+\alpha/2}\eta\exp(\alpha M\eta)\varepsilon^\alpha\bar\varepsilon^{-\alpha}\Bigr)^N .$$

```quote
#### Theorem 2 .

Under assumptions A1- A6, the following inequality holds:

$\displaystyle\mathbb{P}[\tau_{-\bar{\varepsilon},a}(\varepsilon)>K\eta]-C_{K,\eta,\varepsilon,d,\bar{\varepsilon}}-\delta\leq\mathbb{P}[\bar{\tau}_{0,a}(\varepsilon)>K]\leq\mathbb{P}[\tau_{\bar{\varepsilon},a}(\varepsilon)>K\eta]+C_{K,\eta,\varepsilon,d,\bar{\varepsilon}}+\delta,$

where,

$\displaystyle C_{K,\eta,\varepsilon,d,\bar{\varepsilon}}\triangleq$
$\displaystyle\frac{C_{1}(K\eta(d\varepsilon+1)+1)^{\gamma}e^{M\eta}M\eta}{\bar{\varepsilon}}+1-\Big(1-Cde^{-\bar{\varepsilon}^{2}e^{-2M\eta}(\varepsilon\sigma)^{-2}/(16d\eta)}\Big)^{K}$

$\displaystyle+1-\Big(1-C_{\alpha}d^{1+\alpha/2}\eta e^{\alpha M\eta}\varepsilon^{\alpha}\bar{\varepsilon}^{-\alpha}\Big)^{K},$

for some constants $C_{1},C_{\alpha}$ and $C$ that does not depend on $\eta$ or $\varepsilon$,
$M$ is given by A3 and $\varepsilon$ is as in (6)–(7).
```

> [!notation]
> - $\theta^\star$ — a local minimum of the objective.
> - $\tau_{s,a}$ — the continuous first exit time from the interval of radii up to $a+s$.
> - $\bar\tau_{s,a}$ — the discrete first exit time from the same interval.
> - $s$ — the signed inflation of the exit radius, equal to $\bar\varepsilon$ or $-\bar\varepsilon$.
> - $a$ — the radius around the local minimum.
> - $\bar\varepsilon$ — the nonnegative inflation or deflation of the exit radius.
> - $\gamma$ — the Hölder exponent of the objective gradient.
> - $M$ — the Hölder constant of the objective gradient.
> - $G$ — the bound on the objective gradient at the origin.
> - $\kappa_1$ — the coefficient of the dissipative inward drift.
> - $\kappa_0$ — the additive constant in the dissipative bound.
> - $\alpha$ — the tail index of the stable noise.
> - $\varepsilon$ — the noise amplitude.
> - $\sigma_{\mathrm{g}}$ — the scalar scale of the Gaussian noise component.
> - $\delta$ — the tolerance added to the probability comparison.
> - $N$ — the number of discrete steps in the horizon $T=N\eta$.
> - $C_1,C_\alpha,C$ — positive constants independent of $\eta$ and $\varepsilon$.
> - $C_{N,\eta,\varepsilon,p,\bar\varepsilon}$ — the error term in the probability comparison.

## Proof

The source proves the theorem in the supplementary material by a change of measure that removes the drift and compares the discrete and continuous paths and exit events at the grid points and between them; the weak reflection principle for Gaussian and stable Lévy processes controls the probability of leaving the neighbourhood between grid points, and the step-size bound of Assumption A6 makes the resulting error at most $C_{N,\eta,\varepsilon,p,\bar\varepsilon}+\delta$.

## Remarks

- The source writes the parameter dimension as `d`, the Gaussian scale as `\sigma`, the bound at the origin as `B`, the objective constants as `m,b`, the horizon as `t=K\eta` and the constants as `C_{K,\eta,\varepsilon,d,\bar\varepsilon}`; the wiki writes $p$, $\sigma_{\mathrm{g}}$, $G$, $\kappa_1,\kappa_0$, $T=N\eta$ and $C_{N,\eta,\varepsilon,p,\bar\varepsilon}$. The theorem's formula in the statement is written in the wiki's symbols; the quote keeps the source's.
- The theorem bounds the exit-time probability at a fixed finite horizon $N\eta$ and allows an error $C_{N,\eta,\varepsilon,p,\bar\varepsilon}+\delta$. It does not give a limit with the step size taken to zero at the exponentially long time scale of escape from a local minimum.
- The Gaussian coefficient is a scalar; the stable Lévy motion has independent identically distributed components, which the source does not call isotropic. The source's numerical illustrations are for a quadratic objective and for small fully connected networks on MNIST (Section 5).
