---
type: result
summary: "Whatever learning rates are fixed before training, one-pass SGD with many neurons needs a sharp number of fresh examples to find a hidden direction, and this number falls only like a power of the logarithm of the width."
rigor: proved
kind: theorem
provenance: original
author: "Claude Opus 5.6"
date: "2026-12-22"
assumes: ["[[Isotropic Gaussian covariates]]", "[[Labels of plus or minus one whose mean depends on one direction]]", "[[Bounded derivative of the activation with a symmetric law under a Gaussian]]", "[[Uniform initialization on the sphere]]", "[[Correlation loss]]", "[[Spherical online SGD]]", "[[Learning rates fixed before training]]", "[[Width above a power of the input dimension]]", "[[Dimension tending to infinity]]"]
about: ["[[Computational cost of weak recovery]]", "[[Information exponent]]", "[[Online learning dynamics in teacher-student models]]"]
models: ["[[Two-layer network]]", "[[Single-index models]]"]
review: draft
---

**Setting.** The inputs are [[Isotropic Gaussian covariates|standard Gaussian]] in $\mathbb{R}^d$. The [[Labels of plus or minus one whose mean depends on one direction|labels are $y\in\{-1,1\}$ with $\mathbb{E}[y\mid x]=\bar y(\langle w^\star,x\rangle)$]] for a unit vector $w^\star$. Let $h_j$ be the Hermite polynomials with $\mathbb{E}\,h_j(g)^2=1$ for $g\sim\mathcal{N}(0,1)$, and $\alpha_j=\mathbb{E}[\bar y(g)h_j(g)]$, $\beta_j=\mathbb{E}[\varphi(g)h_j(g)]$. The [[Information exponent (definition)|information exponent]] is $\kappa\ge3$: $\alpha_j=0$ for $1\le j<\kappa$ and $\alpha_\kappa\ne0$. The derivative $\varphi'$ is [[Bounded derivative of the activation with a symmetric law under a Gaussian|bounded, and $\varphi'(g)$ has a symmetric law]]. We write

$$a=\kappa\,\lvert\alpha_\kappa\beta_\kappa\rvert>0,\qquad\nu^2=\mathbb{E}\,\varphi'(g)^2 .$$

The network $f(x)=\sum_{i=1}^m\varphi(\langle w_i,x\rangle)$ is trained by [[Spherical online SGD|one-pass SGD on the sphere]] with the [[Correlation loss]] $1-y f(x)$. All neurons see the same fresh example $(x,y)$ in every step:

$$w_i\ \leftarrow\ \frac{w_i+\eta\,y\,\varphi'(h_i)(x-h_iw_i)}{\lVert w_i+\eta\,y\,\varphi'(h_i)(x-h_iw_i)\rVert},\qquad h_i=\langle w_i,x\rangle.\tag{1}$$

The weights start [[Uniform initialization on the sphere|independent and uniform on the unit sphere]]. The overlap of neuron $i$ after $k$ steps is $s_i(k)=\langle w_i,w^\star\rangle$. It starts at the order $d^{-1/2}$. Put

$$N^\star=\frac{2\nu^2}{a^2}\,C_\kappa\,\frac{d^{\kappa-1}}{(\log m)^{\kappa-2}},\qquad C_\kappa=\frac{(\kappa-2)^{\kappa-2}}{(\kappa-1)^{\kappa-1}}\Bigl(\frac{\pi}{2(\kappa-1)\sin\frac{\pi}{\kappa-1}}\Bigr)^{\kappa-1}.\tag{2}$$

For $\kappa=3$ this is $N^\star=\frac{\pi^2\nu^2}{32a^2}\,\frac{d^2}{\log m}$.

**1. Learning rates fixed before training.** Let $d\to\infty$ with $m\ge d^{c_0}$ for a fixed $c_0>0$ and $\log m=o(d)$. For every $\varepsilon\in(0,1)$ there is a constant $z_\circ$ that depends on $\varepsilon$, $c_0$, $\kappa$, $a$ and $\varphi$, such that for all [[Learning rates fixed before training|learning rates fixed before training]], of any size and sign and also different for each neuron, and for all $N\le(1-\varepsilon)N^\star$

$$\mathbb{P}\Bigl(\max_{i\le m}\,\max_{k\le N}\ \lvert s_i(k)\rvert\ge z_\circ\sqrt{\tfrac{\log m}d}\Bigr)\to0,\tag{3}$$

uniformly in the learning rates. So with at most $(1-\varepsilon)N^\star$ examples, for any fixed $\varepsilon>0$, no neuron gets beyond the order $\sqrt{\log m/d}$, which the best neuron of a random start has already.

**2. Learning rates that may look at everything.** Let $m\ge1$ be arbitrary with $\log m=o(d)$. Let the learning rate of each step depend in any way on all that happened before this step, on $w^\star$ and on the neuron. Then (3) holds with $\log m+(\kappa-1)\log d$ in place of $\log m$, both in $N^\star$ and in the threshold.

The count in part 1 is attained by an explicit schedule if also $\log m=o(d^{1/3})$. This is a theorem of its own, which builds on this one.

> [!notation]
> - $w^\star$ — the hidden direction, a unit vector.
> - $\bar y$ — the mean of the label as a function of the coordinate of the input along the hidden direction.
> - $g$ — a standard Gaussian variable.
> - $h_j$ — the normalized Hermite polynomials. $h_i=\langle w_i,x\rangle$, or $h$ for one neuron, is the input of a neuron.
> - $\alpha_j$, $\beta_j$ — the Hermite coefficients of $\bar y$ and of the activation.
> - $\kappa$ — the information exponent.
> - $a$ — the strength of the signal.
> - $\nu$ — the root of the mean square of the derivative of the activation, which is the strength of the noise.
> - $s_i(k)$ — the overlap of neuron $i$ with the hidden direction after $k$ steps, and $s$ that of one neuron.
> - $N$ — a number of steps, which is a number of examples. $N^\star$ is the sharp count.
> - $C_\kappa$ — the constant in the count. $C$ and $C_1$ are constants that do not depend on $d$, $m$ or the learning rates.
> - $c_0$, $\varepsilon$, $\varepsilon_1$ — positive numbers.
> - $z_\circ$ — the level that no neuron reaches, in units of $\sqrt{\log m/d}$.

## Proof

Let $\Lambda=\log m$ in part 1 and $\Lambda=\log m+(\kappa-1)\log d$ in part 2. We measure an overlap by $u=\sqrt d\,s$ and $z=u/\sqrt\Lambda$, time by $\tau_k=k\Delta$ with $\Delta=d^{1-\kappa}\Lambda^{\kappa-2}$, and a learning rate by $r=\lvert\eta\rvert\sqrt d$ and $c=r/\sqrt\Delta$. Let $A=\frac{a^2}{2\nu^2}$. Then $N^\star\Delta=T^\star$ with $T^\star=C_\kappa/A$, and

$$\lvert s\rvert^{\kappa-1}\lvert u\rvert\,r=\Lambda\Delta\,c\,\lvert z\rvert^\kappa,\qquad r^2u^2=\Lambda\Delta\,c^2z^2,\qquad\Lambda\Delta=(\Lambda/d)^{\kappa-1}\to0 .$$

It is enough to treat $s_i$ in place of $\lvert s_i\rvert$. For the direction $-w^\star$ the mean of the label is $\bar y(-v)$ at the coordinate $v$, which only changes signs of the $\alpha_j$, and the proof does not use them.

**The geometry of a step.** Write $x=hw+x_\perp$ for one neuron $w$. Let $\omega$ be the component of $x_\perp/\lVert x_\perp\rVert$ along the unit vector in the direction of $w^\star-sw$, and $q=\lVert x_\perp\rVert\,\omega$. Then $h$, $\lVert x_\perp\rVert$ and $\omega$ are independent, $\omega$ is a coordinate of a uniform point of $\mathbb{S}^{d-2}$, $q\sim\mathcal{N}(0,1)$, and $\langle w^\star,x\rangle=sh+\sqrt{1-s^2}\,q$. With $\tan\zeta=\lvert\eta\,\varphi'(h)\rvert\lVert x_\perp\rVert$, $0\le\zeta<\frac{\pi}2$, and the sign $\xi$ of $\eta\,y\,\varphi'(h)$, the step (1) is

$$u^+=u\cos\zeta+\sqrt{d-u^2}\,\sin\zeta\;\xi\,\omega.\tag{4}$$

If $\xi$ were an independent fair sign, this would be a rotation by the angle $\zeta$ along a random great circle. Only the law of $\xi$ carries the signal.

**A test function.** For $\mu>0$ and $\delta\in(0,\frac12]$ let

$$P_\mu(z)=\int_0^{\max(z,0)}\frac{v\,\mathrm{d}v}{1+\delta+Av^{2\kappa-2}/\mu},\qquad G_\mu(u)=\exp\bigl(\Lambda P_\mu(u/\sqrt\Lambda)\bigr).$$

As a function of $\frac{z^2}2$ on the half line $z\ge0$, $P_\mu$ is concave with the slope $\rho(z)=(1+\delta+Az^{2\kappa-2}/\mu)^{-1}\le\frac1{1+\delta}$. So for $u>0$, with $\rho=\rho(u/\sqrt\Lambda)$,

$$\frac{G_\mu(u^+)}{G_\mu(u)}\le\Gamma,\qquad\Gamma=\exp\bigl(\tfrac\rho2\,((u^+)^2-u^2)\bigr).\tag{5}$$

This holds also for $u^+\le0$, because $P_\mu(0)-P_\mu(z)\le-\rho\frac{z^2}2$.

For $\delta=0$ we have $P_\mu(\infty)=(\mu/A)^{1/(\kappa-1)}\gamma_\kappa$ with $\gamma_\kappa=\frac{\pi}{2(\kappa-1)\sin(\pi/(\kappa-1))}$. The largest value of $(P_\mu(\infty)-1)/\mu$ over $\mu>0$ is reached where $P_\mu(\infty)=\frac{\kappa-1}{\kappa-2}$, and it is $\frac1{(\kappa-2)\mu}=\frac{\gamma_\kappa^{\kappa-1}}A\,\frac{(\kappa-2)^{\kappa-2}}{(\kappa-1)^{\kappa-1}}=T^\star$.

**Lemma (one step).** Fix $\mu$, $\delta$, $z_\circ$ and $\delta_1>0$. There are constants $U$, $C$, $C_1$ and $\chi_\circ>0$, such that for large $d$ and all $\eta\in\mathbb{R}$, with $G=G_\mu$:

- (a) $\mathbb{E}[G(u^+)\mid u]\le(1+(1+\delta_1)\mu\Lambda\Delta)\,G(u)$ for $U\le u\le z_\circ\sqrt\Lambda$;
- (b) $\mathbb{E}[G(u^+)\mid u]\le G(u)+C(\min(r^2,1)+\Delta)$ for $u\le U$;
- (c) if $c\ge C_1$, then $\mathbb{E}[G(u^+)\mid u]\le(1-\chi)\,G(u)+C\chi$ with $\chi=\chi_\circ\min(r^2,1)$ for all $u\le z_\circ\sqrt\Lambda$.

*Proof.* Split $\mathbb{E}\,\Gamma$ into the parts that are even and odd in $\xi$. Constants $C$ may change from line to line.

*The even part.* It is $\mathbb{E}\,\Gamma$ for an independent fair sign $\xi$, because $\Gamma|_{\xi=1}+\Gamma|_{\xi=-1}$ does not involve $y$. The density of $\omega$ is proportional to $(1-\omega^2)^{(d-4)/2}\le\mathrm{e}^{-(d-4)\omega^2/2}$. So the mean of a nonnegative function of $\sqrt d\,\omega$ is at most $1+C/d$ times its mean under $\mathcal{N}(0,\frac d{d-4})$. A Gaussian integral gives, with $\rho'=\rho\frac d{d-4}$,

$$\mathbb{E}_\omega\Gamma\le\Bigl(1+\frac Cd\Bigr)\exp\Bigl(-\frac{\rho'\sin^2\zeta}{2(1-\rho'\sin^2\zeta)}\Bigl(\frac{\rho}{\rho'}(1-\rho')u^2-1\Bigr)\Bigr).\tag{6}$$

Here $1-\rho'\ge\frac\delta2$ for large $d$. For small angles we expand. Let $r_0$ be a small constant, and $r\le r_0$, $ru\le r_0$. The exponent of $\Gamma$ is $E_0+E_1$ with $E_0=\frac\rho2\sin^2\zeta\,((d-u^2)\omega^2-u^2)$ and $E_1=\rho u\sqrt{d-u^2}\sin\zeta\cos\zeta\,\xi\omega$. The even part is the mean of $\mathrm{e}^{E_0}\cosh E_1$. With $\mathbb{E}\sin^2\zeta=r^2\nu^2(1+O(r^2+\frac1d))$ and $\mathbb{E}\,\omega^2=\frac1{d-1}$, for $u\ge1$,

$$\text{even part}\le1-\tfrac\rho2\nu^2r^2\bigl((1-\rho)u^2-1\bigr)+C\bigl(r_0+\tfrac1d\bigr)\rho\,r^2u^2 .\tag{7}$$

*The odd part.* It is $\mathbb{E}[\bar y(\langle w^\star,x\rangle)\,J]$, where $J$ is half the difference of $\Gamma$ at $\xi=\operatorname{sgn}(\eta\varphi'(h))$ and at $\xi=-\operatorname{sgn}(\eta\varphi'(h))$. $J$ changes its sign with $\varphi'(h)$. The law of $\varphi'(h)$ is symmetric and independent of $x_\perp$. So $\mathbb{E}[J\mid x_\perp]=0$. For small angles $J=\rho u\,\eta\sqrt d\sqrt{1-s^2}\,\varphi'(h)q+J_1$, where the root of the mean of $J_1^2$ is at most $C\rho\,r_0r^2u^2$ for $u\ge1$, and $J_1$ is odd in the same sense. Let $\psi(s)=\sum_j\alpha_j\beta_js^j$. By the addition formula of the Hermite polynomials

$$\mathbb{E}\bigl[\bar y(sh+\sqrt{1-s^2}\,q)\,\varphi'(h)\,q\bigr]=\sqrt{1-s^2}\,\psi'(s),\qquad\lvert\psi'(s)\rvert\le a\lvert s\rvert^{\kappa-1}(1+C\lvert s\rvert)\ \text{ for }\lvert s\rvert\le\tfrac12.$$

In the mean of $\bar y\,J_1$ we may subtract from $\bar y(\langle w^\star,x\rangle)$ its mean given $q$. The $L_2$ distance of the two is at most $\varpi(s)=(\sum_j\alpha_j^2(1-(1-s^2)^j))^{1/2}$, which tends to zero with $s$. So for small angles and $u\ge1$

$$\lvert\text{odd part}\rvert\le\rho\,ru\,as^{\kappa-1}(1+Cs)+C\varpi(s)\rho\,r^2u^2 .\tag{8}$$

For all angles, fix an exponent $\varrho\in(1,\min(2,1+\delta))$. Then (6) holds in the same form for $\Gamma^\varrho$ with $\varrho\rho$ in place of $\rho$ in the Gaussian integral, and bounds its mean by a constant. By Hölder's inequality and $\lvert\bar y-\mathbb{E}[\bar y\mid q]\rvert\le2$, the odd part is at most $C\varpi(s)^{2(\varrho-1)/\varrho}$ in absolute value. This tends to zero uniformly in $\eta$ and in $u\in[1,z_\circ\sqrt\Lambda]$, where $s\le z_\circ\sqrt{\Lambda/d}\to0$.

*(a)* If $ru\le r_0$, add (7) and (8):

$$\mathbb{E}\,\Gamma-1\le\Lambda\Delta\Bigl[(1+o(1))\,ac\,\rho z^\kappa-\tfrac12\nu^2c^2\rho z^2(1-\rho-\delta_2)\Bigr].\tag{9}$$

Here $\delta_2$ collects $Cr_0$, $o(1)$ and $1/U^2$ and is as small as we like. The largest value of the bracket over $c$ is $(1+o(1))\,Az^{2\kappa-2}\frac{\rho}{1-\rho-\delta_2}$. From $\frac1\rho=1+\delta+Az^{2\kappa-2}/\mu$ we get $\frac{\rho}{1-\rho-\delta_2}=\frac1{(1-\delta_2)/\rho-1}\le\frac{\mu}{(1-\delta_2)Az^{2\kappa-2}}$ as soon as $(1-\delta_2)(1+\delta)\ge1$. So the bracket is at most $(1+\delta_1)\mu$. If $ru>r_0$, then with a positive probability $\lvert\varphi'(h)\rvert$ is above a positive constant and $\lVert x_\perp\rVert^2\ge\frac d2$. Then $u^2\sin^2\zeta$ is at least a constant times $\min(r_0^2,U^2)$, and for large $U$ (6) shows that the even part is at most $1-\delta_3$ with a constant $\delta_3>0$, since $\rho\ge\rho(z_\circ)>0$. The odd part tends to zero. So $\mathbb{E}\,\Gamma\le1$.

*(b)* For $u\le0$ we have $u^+\le\sqrt d\sin\zeta\,\lvert\omega\rvert$ and $G(u)=1$. By convexity $G(u^+)-1\le\sin^2\zeta\,\bigl(\exp(\frac{d\omega^2}{2(1+\delta)})-1\bigr)$. The mean of this is at most $C\min(r^2,1)$. For $0<u\le U$ the even part is at most the mean of $\exp(\frac\rho2d\omega^2\sin^2\zeta)\cosh(\rho U\sqrt d\,\lvert\omega\rvert\sin\zeta)$. This is a power series in $\sin^2\zeta$ with coefficients that are not negative, so it is at most $1+\sin^2\zeta$ times an integrable variable. For small $r$ the odd part is at most $C(r\,\lvert s\rvert^{\kappa-1}+r^3)\le C(r^2+\lvert s\rvert^{2\kappa-2})\le C'(r^2+\Delta)$, because $\lvert s\rvert\le Ud^{-1/2}$ and $\Lambda\ge1$. For other $r$ it is at most a constant.

*(c)* Let $U\le u\le z_\circ\sqrt\Lambda$. If $ru\le r_0$ and $c\ge C_1(z_\circ)$, the first term in the bracket of (9) is at most half the second, so $\mathbb{E}\,\Gamma\le1-C^{-1}r^2u^2$. If $ru>r_0$, then $\mathbb{E}\,\Gamma\le1-\frac{\delta_3}2$. For $u\le U$ use (b) with $G(u)\le C$ and $\Delta\le r^2/C_1^2$, $\Delta\le1$. $\square$

**Proof of part 1.** Fix $N\le(1-\varepsilon)N^\star$, one neuron and its learning rates. The constants are chosen in this order: $\mu_1$ is the maximizer above. $\delta$, $\delta_1$ and $\varepsilon_1$ are so small that $P_{\mu_1}(\infty)-1-(1+\delta_1)\mu_1\tau_N\ge5\varepsilon_1$. $\mu_2>\mu_1$ is so large that $P_{\mu_2}(\infty)\ge4+\frac{\kappa-1}{c_0}$, and $\delta_1\le1$. $z_\circ$ is so large that $P_{\mu_i}(z_\circ)\ge P_{\mu_i}(\infty)-\varepsilon_1$ for both. Then come the constants of the lemma, and then $d$ is large. Write $G_i=G_{\mu_i}$ and $\hat G_i=G_i(z_\circ\sqrt\Lambda)$ for $i=1,2$. Let $Q_k(u)$ be the probability that $u(j)\ge z_\circ\sqrt\Lambda$ for some $j\in\{k,\ldots,N\}$, given $u(k)=u$. We construct numbers with

$$Q_k(u)\le A_k+D_kG_1(u)+E_kG_2(u)\quad\text{for all }u,\qquad E_k\ge1/\hat G_2.\tag{10}$$

For $k=N$ take $A_N=D_N=0$ and $E_N=1/\hat G_2$. For $u\ge z_\circ\sqrt\Lambda$ (10) always holds, because $Q_k\le1\le E_kG_2(u)$. For $u<z_\circ\sqrt\Lambda$ we have $Q_k(u)=\mathbb{E}[Q_{k+1}(u^+)]$, and the lemma gives (10) at $k$ with

- $E_k=(1+2\mu_2\Lambda\Delta)E_{k+1}$, and $CE_{k+1}$ added to $A$;
- if $c_{k+1}<C_1$, a moderate step: $D_k=(1+(1+\delta_1)\mu_1\Lambda\Delta)D_{k+1}$, and $C\Delta D_{k+1}$ added to $A$;
- if $c_{k+1}\ge C_1$, a large step: $D_k=(1-\chi_{k+1})D_{k+1}$, and $C\chi_{k+1}D_{k+1}$ added to $A$.

Cut the steps into a bounded number of blocks of duration at most $\varepsilon_1/(2\mu_2)$. Within a block $E$ grows to at most $m^{\varepsilon_1}/\hat G_2$. Since $P_{\mu_2}'\ge P_{\mu_1}'$, we have $G_2/\hat G_2\le G_1/\hat G_1$ for all $u\le z_\circ\sqrt\Lambda$. So at each boundary between blocks we may add $m^{\varepsilon_1}/\hat G_1$ to $D_k$ and set $E_k$ back to $1/\hat G_2$.

Let $\tilde D_k=D_k\exp(-(1+\delta_1)\mu_1\Lambda(\tau_N-\tau_k))$. Going backwards in $k$, it grows only by the bounded number of additions, each at most $m^{\varepsilon_1}/\hat G_1$, and it falls by at least $\chi_{k+1}\tilde D_{k+1}$ at a large step. So $\tilde D_k$, the sum of $\chi_{k+1}\tilde D_{k+1}$ over the large steps and the sum of $\Delta\tilde D_{k+1}$ over the moderate steps are all at most $Cm^{\varepsilon_1}/\hat G_1$. Hence

$$\begin{aligned}A_0+D_0+E_0&\le C\,m^{\varepsilon_1+(1+\delta_1)\mu_1\tau_N-P_{\mu_1}(z_\circ)}+C(N+1)\,m^{\varepsilon_1-P_{\mu_2}(z_\circ)}\\&\le C\,m^{-1-3\varepsilon_1}+C\,d^{\kappa-1}m^{-2-(\kappa-1)/c_0}\le C'm^{-1-3\varepsilon_1}+C'm^{-2} .\end{aligned}$$

Only the last step uses $m\ge d^{c_0}$. At the start $\mathbb{E}\,G_i(u(0))\le\mathbb{E}\exp(\frac{u(0)^2}{2(1+\delta)})\le C$. So one neuron reaches the level with a probability at most $C(m^{-1-3\varepsilon_1}+m^{-2})$. The sum over the $m$ neurons tends to zero, however they depend on each other. $\square$

**Proof of part 2.** The lemma holds given the past for a learning rate that is a function of the past, of $w^\star$ and of the neuron, because the example is independent of them. Let $\varsigma$ be the first step at which $u\ge z_\circ\sqrt\Lambda$. By (a) and (b), and because $G_1$ does not decrease, the process $G_1(u(k))\exp(-(1+\delta_1)\mu_1\Lambda\tau_k)-Ck$, stopped at $\varsigma$, is a supermartingale. So

$$\mathbb{P}(\varsigma\le N)\le C(N+1)\,\mathrm{e}^{(1+\delta_1)\mu_1\Lambda\tau_N}/\hat G_1\le C(N+1)\,\mathrm{e}^{-(1+3\varepsilon_1)\Lambda}.$$

Multiply by $m$ and use $m(N+1)\le C\,m\,d^{\kappa-1}=C\,\mathrm{e}^\Lambda$. $\square$

> [!notation]
> - $\Lambda$ — $\log m$ in part 1 and $\log m+(\kappa-1)\log d$ in part 2.
> - $u$ — the overlap times $\sqrt d$. $u^+$ is its value after one more step.
> - $z$ — the overlap times $\sqrt{d/\Lambda}$.
> - $\Delta$ — the time that one step stands for.
> - $\tau_k$ — the time after $k$ steps.
> - $T^\star$ — the time that stands for $N^\star$.
> - $r$ — the size of the learning rate times $\sqrt d$.
> - $c$ — $r$ divided by $\sqrt\Delta$.
> - $A$ — half the squared ratio of signal and noise. $A_k$ is a coefficient of the bound (10).
> - $x_\perp$ — the part of the input that is orthogonal to the weights of the neuron.
> - $\omega$ — the coordinate of the direction of $x_\perp$ along the hidden direction.
> - $q$ — the coordinate of $x_\perp$ itself.
> - $\zeta$ — the angle by which a step turns the weights.
> - $\xi$ — the sign of a step.
> - $\operatorname{sgn}$ — the sign of a number.
> - $\mu$ — a parameter of the test function. $\mu_1$ and $\mu_2$ are the two values that are used.
> - $P_\mu$ — the exponent of the test function.
> - $G$ — the test function, with the index of its parameter.
> - $\hat G_i$ — the value of $G_i$ at the level $z_\circ$.
> - $\rho$ — the slope of the exponent as a function of $z^2/2$, and $\rho'=\rho\,d/(d-4)$.
> - $\Gamma$ — a bound on the growth of the test function in one step.
> - $E$ — with the indices 0 and 1, the two parts of its exponent. With the index $k$, a coefficient of the bound (10).
> - $D_k$ — a coefficient of the bound (10).
> - $\tilde D_k$ — this coefficient without its regular growth.
> - $\gamma_\kappa$ — a constant.
> - $J$ — the odd part of $\Gamma$, and $J_1$ its remainder.
> - $\psi$ — the mean output of a neuron times the label, as a function of the overlap.
> - $\varpi$ — a function that tends to zero with the overlap.
> - $\varrho$ — an exponent in Hölder's inequality.
> - $\delta$ — a small constant. So are $\delta_1$, $\delta_2$ and $\delta_3$.
> - $U$ — a large constant.
> - $\chi$ — the rate at which a large step pulls the test function back, with the constant $\chi_\circ$.
> - $Q_k(u)$ — the probability of reaching the level from step $k$ on.
> - $\varsigma$ — the first step at which the level is reached.
> - $v$ — a variable of integration or of a function.

## Remarks

- **What is new.** We searched for these statements and did not find them: the constant in (2) and a lower bound that holds for every schedule of learning rates. The power law itself is known in substance. [[wu2024sharp]] prove it, with different constants in the two bounds, for the iterations of tensor power iteration in place of neurons ([[Tensor power iteration from a random start takes a time that is exponential in an inverse power of a weak signal]]). [[damian2023smoothing]] derive the growth $\dot s\approx s^{2\kappa-3}/d$ at the best learning rate by a heuristic, and started from the best of $m$ random overlaps this equation gives the same power of $\log m$. [[barzilai2026limitations]] prove a lower bound for a wide network trained on one stream at a constant and small learning rate, up to powers of logarithms ([[Plain SGD on the correlation loss makes no progress for about d to the information exponent minus one steps, at any polynomial width]]).
- **Width is a weak resource.** For $\kappa=3$, half the examples need the square of the width. In general, a factor $\lambda_0<1$ in the number of examples needs the width $m^{\lambda_0^{-1/(\kappa-2)}}$.
- **No activation helps much.** $\nu^2=\sum_jj\beta_j^2\ge\kappa\beta_\kappa^2$, so $a^2/\nu^2\le\kappa\alpha_\kappa^2$ and $N^\star\ge\frac{2C_\kappa}{\kappa\alpha_\kappa^2}\,\frac{d^{\kappa-1}}{(\log m)^{\kappa-2}}$ for every activation in the setting.
- **Why the labels are signs.** The square of the label is one, so the step (4) depends on the label only through a sign. With other labels a large step is a nonlinear function of the label, and such functions can have a smaller information exponent. The proof does not cover them.
- **Part 2 is a lower bound only.** Whether a rule that watches the neurons can reach it is open. Such a rule can do more than a fixed schedule: it can throw back a neuron whose overlap is not promising to a random overlap by one large step, and so use each neuron many times.
- **The condition $m\ge d^{c_0}$** in part 1 is used, apart from $m\to\infty$, only to beat the number of steps in a sum over all steps. We do not know whether $m\to\infty$ is enough. For a few neurons there is no sharp count, because the learning time is random at leading order.
- **At moderate sizes** the count is a guide and not a bound. The corrections are of the relative order $\log\log m/\log m$ and $\log m/d$ as far as computations show, with opposite signs.
- **For simulated annealing** there is a related question: [[catoni1991applications]] finds the shape of the initial part of the best cooling schedules for a given number of steps. For planted tensors [[das2026averaged]] ask whether annealing alone can reach the threshold of the best known methods. For one-pass SGD part 1 gives a negative answer to a similar question. At every width with $\log m=o(\sqrt d)$, so at every polynomial width, $N^\star$ is larger than $d^{\kappa/2}$ by the order $(\sqrt d/\log m)^{\kappa-2}$, and $d^{\kappa/2}$ is the number of examples that corresponds to this threshold.

> [!notation]
> - $\lambda_0$ — a factor in the number of examples.
