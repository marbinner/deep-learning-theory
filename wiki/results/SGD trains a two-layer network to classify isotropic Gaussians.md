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

Let the data be two isotropic Gaussians with the same mean: with probability $1/2$, $y=+1$ and $x$ is a centred Gaussian with covariance $(1+\Delta)^2$ times the identity; with probability $1/2$, $y=-1$ and $x$ is a centred Gaussian with covariance $(1-\Delta)^2$ times the identity, for some $\Delta>0$.

Let the network be

$$f_m(x;\theta)=\frac{1}{m}\sum_{j=1}^{m}\varphi(w_j^\top x) ,$$

with a monotone piecewise linear activation $\varphi$ and no output weight or offset. Initialize the weights $w_j^0$ independently: the norm is drawn from $\bar\rho_0$, and the direction is drawn uniformly from the unit sphere $\mathbb{S}^{d-1}$. The distribution $\bar\rho_0$ is absolutely continuous with bounded density and has limiting radial risk below one. Train by [[One-pass SGD]] with step size $\varepsilon\in[1/m^{10},1/(C_0 d)]$.

Then for every accuracy $\zeta>0$, separation $\Delta>0$ and failure probability $\alpha>0$ there are a dimension $d_0$, a time $T$ and a constant $C_0$ such that, for every $d\geq d_0$ and every width $m\geq C_0 d$, the population risk satisfies

$$R_m(\theta^k)\leq\inf_{\theta}R_m(\theta)+\zeta$$

for every $k\in[T/\varepsilon,10T/\varepsilon]$, with probability at least $1-\alpha$. In particular, with $\varepsilon=1/(C_0 d)$ the number of SGD steps is $k\in[(C_0T)d,(10C_0T)d]$, which is linear in the dimension and independent of the width.

> [!notation]
> - $\Delta$ — the separation parameter of the two Gaussians.
> - $\bar\rho_0$ — the initial distribution of the norm of a weight vector.
> - $d_0$ — the dimension above which the statement holds.
> - $\zeta$ — the accuracy tolerance of the statement.
> - $\alpha$ — the failure probability of the statement.
> - $T$ — the time horizon of the statement.
> - $C_0$ — a constant that depends on the accuracy, the initialization, the separation and the failure probability.

## Proof

In the source, Section 8.4 of the Supplementary Information. The proof combines the convergence of the distributional dynamics with the symmetry of the Gaussian problem, and shows that the limiting risk is minimized by a uniform distribution over a sphere of the right radius.

## Remarks

The source writes the width as `N`, the activation as `σ`, and the accuracy tolerance as `η`. This note uses $m$, $\varphi$ and $\zeta$, because $\eta$ is the learning rate in the wiki's notation.

The theorem is asymptotic in the dimension: the constants $d_0$, $T$ and $C_0$ may depend on $\Delta$, on the accuracy and on the initialization. The source also treats anisotropic Gaussians in which the network must select a relevant subspace (Theorem 2), with the same conclusion.