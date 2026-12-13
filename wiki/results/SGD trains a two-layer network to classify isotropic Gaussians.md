---
type: result
summary: A two-layer network trained by one-pass SGD on two isotropic Gaussians reaches a near-optimal risk with a width proportional to the dimension and a number of samples linear in the dimension.
rigor: proved
kind: theorem
provenance: published
source: "[[mei2018mean]]"
locator: "Theorem 1"
assumes: ["[[One-pass SGD]]"]
uses: ["[[SGD converges to the distributional dynamics of a two-layer network]]"]
review: draft
---

Let the data be two isotropic Gaussians with the same mean: with probability $1/2$, $y=+1$ and $x$ is a centred Gaussian with covariance $(1+\Delta)^2$ times the identity; with probability $1/2$, $y=-1$ and $x$ is a centred Gaussian with covariance $(1-\Delta)^2$ times the identity, for a separation $0<\Delta<1$.

Let the network be

$$f_m(x;\theta)=\frac{1}{m}\sum_{j=1}^{m}\varphi(w_j^\top x) ,$$

with no output weight or offset. The source states the theorem for the piecewise linear sigmoid activation and shows in the Supplementary Information (conditions S0-S4) that it holds for any bounded, non-decreasing, Lipschitz activation whose radial average satisfies those conditions; the note writes this activation $\varphi$. Initialize the weights $w_j^0$ independently: the norm is drawn from $\bar\rho_0$, and the direction is drawn uniformly from the unit sphere $\mathbb{S}^{d-1}$. The distribution $\bar\rho_0$ is supported on $(0,\infty)$, is absolutely continuous with bounded density on $(0,\infty)$, and has limiting radial risk below one. Train by [[One-pass SGD]] with step size $\varepsilon\in[1/m^{10},1/(C_0 d)]$.

Then for every accuracy $\zeta>0$, every separation $0<\Delta<1$ and every failure probability $\alpha>0$ there are a dimension $d_0$, a time $T$ and a constant $C_0$ such that, for every $d\geq d_0$ and every width $m\geq C_0 d$, the population risk satisfies

$$R_m(\theta^k)\leq\inf_{\theta}R_m(\theta)+\zeta$$

for every $k\in[T/\varepsilon,10T/\varepsilon]$, with probability at least $1-\alpha$. In particular, with $\varepsilon=1/(C_0 d)$ the number of SGD steps is $k\in[(C_0T)d,(10C_0T)d]$, which the source describes as linear in the dimension and independent of the width; the time $T$ may itself depend on the dimension (see Remarks).

```quote
Theorem 1. For any $\eta,\Delta,\delta>0$, and $\overline{\rho}_{0}\in\mathscrsfs{P}_{\mbox{\tiny\rm good}}$, there exists $d_{0}=d_{0}(\eta,\overline{\rho}_{0},\Delta)$, $T=T(\eta,\overline{\rho}_{0},\Delta)$, and $C_{0}=C_{0}(\eta,\overline{\rho}_{0},\Delta,\delta)$, such that the following holds for the problem of classifying isotropic Gaussians. For any dimension $d\geq d_{0}$, number of neurons $N\geq C_{0}d$, consider SGD initialized with $({\bm{w}}_{i}^{0})_{i\leq N}\sim_{iid}\overline{\rho}_{0}\times{\rm Unif}(\mathbb{S}^{d-1})$ and step size ${\varepsilon}\in[1/N^{10},1/(C_{0}d)]$. Then we have

$\displaystyle R_{N}({\bm{\theta}}^{k})\leq\inf_{{\bm{\theta}}\in{\mathbb{R}}^{N\times d}}R({\bm{\theta}})+\eta$ (15)

for any $k\in[T/{\varepsilon},10T/{\varepsilon}]$ with probability at least $1-\delta$.

In particular, if we set ${\varepsilon}=1/(C_{0}d)$, then the number of SGD steps is $k\in[(C_{0}T)\,d,(10C_{0}T)\,d]$: the number of samples used by SGD does not depend on the number of hidden units $N$, and is only linear in the dimension.
```

> [!notation]
> - $\Delta$ — the separation parameter of the two Gaussians, with $0<\Delta<1$.
> - $\bar\rho_0$ — the initial distribution of the norm of a weight vector.
> - $d_0$ — the dimension above which the statement holds.
> - $\zeta$ — the accuracy tolerance of the statement.
> - $\alpha$ — the failure probability of the statement.
> - $T$ — the time horizon of the statement.
> - $C_0$ — a constant that depends on the accuracy, the initialization, the separation and the failure probability.
> - $r_\star$ — the radius at which the limiting radial risk is minimized by a point mass (Theorem 8 of the source's SI).

## Proof

In the source, Section 8.4 of the Supplementary Information. The key step is that the dynamics for large but finite $d$ is well approximated by the dynamics at $d=\infty$; at $d=\infty$ the limiting radial risk is minimized by a point mass at a radius $r_\star(\Delta)$ (Theorem 8 of the SI), which the finite-$d$ SGD trajectory tracks.

## Remarks

The source writes the width as `N`, the activation as `σ`, and the accuracy tolerance as `η`. This note uses $m$, $\varphi$ and $\zeta$, because $\eta$ is the learning rate in the wiki's notation.

The theorem is asymptotic in the dimension: the constants $d_0$, $T$ and $C_0$ may depend on $\Delta$, on the accuracy and on the initialization, and $T$ may depend on the parameter dimension. The source's own sentence that the number of samples "is only linear in the dimension" leaves the dependence of $T$ on the dimension open; examining the proof of the related Theorem 5 suggests that $T$ grows like $\exp(O(D))$ in general ([[mei2018mean]], Section 3.1). The source also treats anisotropic Gaussians in which the network must select a relevant subspace (Theorem 2), with the same conclusion.