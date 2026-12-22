---
type: result
summary: "One explicit learning rate schedule, which falls at first and rises at the end, lets a wide network find a hidden direction by one-pass SGD in the least number of fresh examples that any fixed schedule allows, up to a factor close to one."
rigor: proved
kind: theorem
provenance: original
author: "Claude Opus 5.6"
date: "2026-12-22"
experiment: search-by-width
assumes: ["[[Isotropic Gaussian covariates]]", "[[Labels of plus or minus one whose mean depends on one direction]]", "[[Bounded derivative of the activation with a symmetric law under a Gaussian]]", "[[Uniform initialization on the sphere]]", "[[Correlation loss]]", "[[Spherical online SGD]]", "[[Learning rates fixed before training]]", "[[Dimension tending to infinity]]"]
proof-uses: ["[[No learning rate schedule lets a wide network find a hidden direction in fewer fresh examples than a sharp count]]"]
about: ["[[Computational cost of weak recovery]]", "[[Information exponent]]", "[[Online learning dynamics in teacher-student models]]"]
models: ["[[Two-layer network]]", "[[Single-index models]]"]
review: draft
---

The setting is that of [[No learning rate schedule lets a wide network find a hidden direction in fewer fresh examples than a sharp count]]: $m$ neurons that start [[Uniform initialization on the sphere|uniformly on the sphere]] and are trained by [[Spherical online SGD|one-pass SGD on the sphere]] with the [[Correlation loss]], all on the same [[Isotropic Gaussian covariates|Gaussian inputs]], with [[Labels of plus or minus one whose mean depends on one direction|labels of plus or minus one whose mean depends on $\langle w^\star,x\rangle$]] and [[Bounded derivative of the activation with a symmetric law under a Gaussian|an activation whose derivative is bounded and has a symmetric law]]. The [[Information exponent (definition)|information exponent]] is $\kappa\ge3$. The signal $a$, the noise $\nu$ and the count

$$N^\star=\frac{2\nu^2}{a^2}\,\frac{(\kappa-2)^{\kappa-2}}{(\kappa-1)^{\kappa-1}}\Bigl(\frac{\pi}{2(\kappa-1)\sin\frac{\pi}{\kappa-1}}\Bigr)^{\kappa-1}\frac{d^{\kappa-1}}{(\log m)^{\kappa-2}}$$

are defined there. Here $\alpha_\kappa\beta_\kappa>0$ for the two Hermite coefficients that make up $a$. (With the other sign and an odd $\kappa$ the neurons find $-w^\star$.) Let $\psi(s)$ be the mean of the label times the output of a neuron with the overlap $s$. Then $\psi'(s)=as^{\kappa-1}(1+O(s))$.

**Theorem.** Let $d\to\infty$ and $m\to\infty$ with $\log m=o(d^{1/3})$. There is a constant $s_\circ>0$ that depends only on $\psi$, and for every $\varepsilon\in(0,1)$ there are [[Learning rates fixed before training|learning rates fixed before training]], the same for all neurons, such that after $N=\lceil(1+\varepsilon)N^\star\rceil$ examples

$$\mathbb{P}\bigl(\max_{i\le m}s_i(N)\ge s_\circ\bigr)\to1 .\tag{1}$$

If $\psi'>0$ on $(0,1)$, then $s_\circ$ can be any number below one.

**The schedule.** Put $J(q)=\int_0^q\frac{v^{2\kappa-1}}{(1+v^{2\kappa-2})^2}\,\mathrm{d}v$ and $N'=(1+\frac\varepsilon2)N^\star$. There are an offset $\omega\ge0$ and a number of steps $N_1$, such that for $k\le N_1$ the learning rate is $\eta_{k+\omega}$ from

$$\eta_k=\sqrt{\frac{2J(\infty)}{\nu^2N'd}}\;\frac{1+q_k^{2\kappa-2}}{q_k^{\,\kappa}},\qquad J(q_k)=\frac k{N'}\,J(\infty).\tag{2}$$

The shares $\omega/N$ and $1-N_1/N$ tend to zero with $\varepsilon$. After $N_1$ the learning rate first drops by a constant factor and then rises in stages, by the factor $2^{\kappa-2}$ from one to the next, up to the order $\frac1d$, while the overlap of the winning neuron climbs to a constant. After that it is of the order $\frac1d$ or zero. For a given number of examples the schedule (2) depends neither on the width nor on the strength of the signal. For small $k/N'$ it is close to the first, and for $k$ close to $N'$ to the second of

$$\frac1{\nu\sqrt{\kappa\,d\,k}},\qquad\frac1{\nu\sqrt{(\kappa-2)\,d\,(N'-k)}}.\tag{3}$$

So $N^\star$ is the least number of examples, up to a factor $1+o(1)$, for all widths with $m\ge d^{c_0}$ for some $c_0>0$ and $\log m=o(d^{1/3})$.

For $\kappa=3$ the schedule has the closed form

$$\eta_k=\frac{\sqrt\pi}{2\nu\sqrt{N'd}}\,\frac1{\sqrt{\sin^3\vartheta_k\,\cos\vartheta_k}},\qquad2\vartheta_k-\sin2\vartheta_k=\frac{\pi k}{N'},\qquad0<\vartheta_k<\frac{\pi}2 .\tag{4}$$

```figure
id: search-learning-rate
title: The learning rate that finds a hidden direction in the least number of fresh examples
about: The schedule (4) of the theorem for the information exponent 3, as the learning rate times ν√(N′d), over the share k/N′ of the examples from 0.2 to 99.8 percent. The angle ϑ is found by solving the equation in (4) at each point. The grey curves are the two limits (3), 1/√(3x) for a small share x and 1/√(1 − x) for a share near one.
x: share of the examples | 0.002 .. 0.998
y: learning rate times *ν*√(*N*′*d*) | 0 .. 8
let: v = root(t, 0.0001, 1.5707, 2 * t - sin(2 * t) - pi * x)
series: the best schedule | sqrt(pi) / 2 / sqrt(sin(v)^3 * cos(v))
series: limit at the start | 1 / sqrt(3 * x) | grey
series: limit at the end | 1 / sqrt(1 - x) | grey
```

> [!notation]
> - $w^\star$ — the hidden direction, a unit vector.
> - $\kappa$ — the information exponent.
> - $a$ — the strength of the signal.
> - $\nu$ — the root of the mean square of the derivative of the activation, which is the strength of the noise.
> - $\alpha_\kappa$ — the Hermite coefficient of degree $\kappa$ of the mean label.
> - $\beta_\kappa$ — that of the activation.
> - $s_i(k)$ — the overlap of neuron $i$ with the hidden direction after $k$ steps. $s$ is that of one neuron.
> - $\psi$ — the mean of the label times the output of a neuron, as a function of the overlap.
> - $s_\circ$ — the overlap that the winning neuron reaches.
> - $N$ — the number of steps, which is the number of examples. $N^\star$ is the sharp count, $N'$ is a little larger, and $N_1$ is the number of steps before the last climb.
> - $\varepsilon$ — a small positive number.
> - $c_0$ — a positive number.
> - $J$ — an integral that gives the time as a function of the position on the best path.
> - $q$ — the position on the best path. $q_k$ is that after $k$ steps.
> - $\omega$ — the number of steps that are left out at the start of the schedule.
> - $\vartheta_k$ — an angle that grows from $0$ to $\frac{\pi}2$ during the run.
> - $v$ — a variable of integration.

## Proof

**Units.** Let $\Lambda=\log m$, $\Delta=d^{1-\kappa}\Lambda^{\kappa-2}$ and $A=\frac{a^2}{2\nu^2}$. We measure the overlap of a neuron by $u=\sqrt d\,s$ and $z=u/\sqrt\Lambda$, time by $\tau=k\Delta$ and the learning rate by $c=\eta\sqrt{d/\Delta}$. So $N^\star$ stands for a time $T^\star$, and $N'$ for $T'=(1+\frac\varepsilon2)T^\star$. For $\lvert z\rvert\le C$ and $c\le C$ the change $\zeta$ of $z$ in one step has

$$\mathbb{E}\,\zeta=\Delta\,(D(z,c)+o(1)),\quad\mathbb{E}\,\zeta^2=\Delta\,\tfrac{\nu^2c^2+o(1)}\Lambda,\quad\mathbb{E}\,\lvert\zeta\rvert^3\mathrm{e}^{C\Lambda\lvert\zeta\rvert}\le C(\Delta/\Lambda)^{3/2},\tag{5}$$

with the drift $D(z,c)=a\,c\,z^{\kappa-1}-\frac12\nu^2c^2z$. The first part of the drift is the signal. The second part comes from the division by the length in every step.

**Step 1, the best path.** For $\mu>0$ put $P(z)=\int_0^z\frac{v\,\mathrm{d}v}{1+Av^{2\kappa-2}/\mu}$. Then for all $z>0$

$$\max_c\Bigl[D(z,c)\,P'(z)+\tfrac12\nu^2c^2P'(z)^2\Bigr]=\mu,\quad\text{reached at}\quad c(z)=\frac{a}{\nu^2}\,\frac{1+Az^{2\kappa-2}/\mu}{(A/\mu)\,z^\kappa}.\tag{6}$$

Let the path $\bar z(\tau)$ solve $\bar z'=D(\bar z,c)+\nu^2c^2\varpi$ with $c=c(\bar z)$ and $\varpi=P'(\bar z)$. The derivative of (6) in $z$ gives $\varpi'=-\varpi\,\partial_zD(\bar z,c)$. Written out, $\bar z'=(\mu+A\bar z^{2\kappa-2})^2/(A\bar z^{2\kappa-1})$. With $q=(A/\mu)^{1/(2\kappa-2)}\bar z$ this is $\mathrm{d}\tau=\frac{2\nu^2}{a^2}(A/\mu)^{(\kappa-2)/(\kappa-1)}\,\mathrm{d}J(q)$. The path goes from $0$ to $\infty$ in a finite time, and we choose $\mu$ so that this time is $T'$. Then $c=\sqrt{2J(\infty)/(\nu^2T')}\,(1+q^{2\kappa-2})/q^\kappa$, which is (2). From $J(q)\approx\frac{q^{2\kappa}}{2\kappa}$ for small $q$ and $J(\infty)-J(q)\approx\frac{q^{4-2\kappa}}{2\kappa-4}$ for large $q$ follows (3). For $\kappa=3$ the substitution $v^2=\tan\vartheta$ gives $J=\frac18(2\vartheta-\sin2\vartheta)$ and (4).

The cost of the path is $\int\frac12\nu^2c^2\varpi^2\,\mathrm{d}\tau=\int\varpi\,\mathrm{d}\bar z-\mu T'=P(\infty)-\mu T'$. For $T^\star$ in place of $T'$ it is one, by the choice of $T^\star$ as the largest value of $(P(\infty)-1)/\mu$. In general it is $(T'/T^\star)^{-1/(\kappa-2)}$, because $P(\infty)$ is proportional to $\mu^{1/(\kappa-1)}$ and $T'=\frac{P(\infty)}{(\kappa-1)\mu}$. So here it is $1-8\varepsilon_2$ with some $\varepsilon_2>0$.

We use the part of the path from a small $z_a$ to a large $z_b$. It has $N_1$ steps, and the run starts it at step $0$. This gives the offset $\omega$. On this part $c\ge c_{\min}>0$ with $c_{\min}$ independent of $z_a$ and $z_b$, and $c\le c_{\max}(z_a,z_b)$.

**Step 2, a test function that moves with the path.** For $\gamma_0\ge1$ let $\varrho=z-\bar z(\tau)$ and

$$\Phi=\begin{cases}\varpi\varrho-\gamma_0\varrho^2&\text{for }\varrho\le\varrho^\star=\frac{\varpi}{2\gamma_0},\\[2pt]\frac{\varpi^2}{4\gamma_0}&\text{for }\varrho\ge\varrho^\star,\end{cases}\qquad V=\exp\bigl(\Lambda(\Phi-E(\tau))\bigr),$$

where $E(\tau)$ is the cost of the part of the path from the time $\tau$ to the time at which it reaches $z_b$, plus $\varepsilon_3$ times the time between these two. So $E=0$ after $N_1$ steps. *Claim: if $\gamma_0$ is large enough for $z_b$, then for every constant $Z_1$ and large $d$ the mean of $V$ after one step is at least its value before the step, for $\lvert z\rvert\le Z_1$ and wherever $V>m^{-2}$.*

Where $V>m^{-2}$ we have $\varrho\ge-\sqrt{2/\gamma_0}\ge-\sqrt2$. For $\varrho\le\varrho^\star$ apply $\partial_\tau+D\partial_z+\frac{\nu^2c^2}{2\Lambda}\partial_z^2$ to $V$ and divide by $\Lambda V$. The terms that are constant or linear in $\varrho$ cancel by the equations for $\bar z$, $\varpi$ and $E$. What is left is, with $D(z)=D(z,c)$,

$$\begin{aligned}\varepsilon_3&+2\gamma_0^2\nu^2c^2\varrho^2-2\gamma_0\varrho\,(D(z)-D(\bar z))\\&+\varpi\bigl(D(z)-D(\bar z)-\partial_zD(\bar z)\varrho\bigr)-\tfrac{\gamma_0\nu^2c^2}\Lambda .\end{aligned}$$

The part $-\frac12\nu^2c^2z$ of the drift adds $\gamma_0\nu^2c^2\varrho^2$. The part $acz^{\kappa-1}$ adds at least $-C(z_b)\gamma_0c\varrho^2$. As $c\ge c_{\min}$, the sum of the quadratic terms is not negative for large $\gamma_0$, and the whole is at least $\frac{\varepsilon_3}2$ for large $\Lambda$. For $\varrho\ge\varrho^\star$ only $\partial_\tau$ acts. It gives $\varepsilon_3+\varpi^2\bigl(\frac{\nu^2c^2}2-\frac{\partial_zD(\bar z)}{2\gamma_0}\bigr)\ge\varepsilon_3$ for large $\gamma_0$, because $\partial_zD(\bar z)\le(\kappa-1)acz_b^{\kappa-2}$. So the plateau grows with time.

By (5) a step of the chain differs from this by terms of the order $o(\Lambda\Delta)+\Lambda^3(\Delta/\Lambda)^{3/2}=o(\Lambda\Delta)$, since $\Lambda\Delta\to0$. For $\varrho\le\varrho^\star$ we replace $\Phi$ after the step by the parabola, which is below it. For $\varrho\ge\varrho^\star$ the bend costs at most $C\gamma_0\Lambda\,\mathbb{E}\,\zeta^2=O(\Delta)$, which is small against $\varepsilon_3\Lambda\Delta$. This proves the claim. Let $V^+=\max(V-m^{-2},0)$. By the claim and convexity, the mean of $V^+$ after one step is at least $V^+$ before it, for $\lvert z\rvert\le Z_1$.

The constants are chosen in this order: $\varepsilon_3$ with $\varepsilon_3T'\le\varepsilon_2$. Then $z_b$. Then $\gamma_0$, also so large that $\frac{\varpi^2}{4\gamma_0}\le\varepsilon_2$, so that $V\le m^{\varepsilon_2}$. Then $z_a$ with $(1+\gamma_0)z_a^2\le\varepsilon_2$. Then $Z_1$ with $Z_1\ge2z_b+2$ and $Z_1^{\kappa-2}\ge2^\kappa\nu^2c_{\max}/a$. Then $d$ is large.

**Step 3, the average over the neurons.** We stop a neuron at the first step at which $\lvert z\rvert\ge Z_1$. If it stops on the positive side, it keeps the value of $V^+$ on the plateau at the current time. If it stops on the negative side, it has the value zero, as before. Let $M_k$ be the average of $V^+$ over the $m$ neurons after $k$ steps. Then $\mathbb{E}[M_{k+1}\mid\text{past}]\ge M_k$.

*The start.* For $u\in[0,1]$ we have $\varrho=-z_a+o(1)$ and $\varpi\le z_a$, so $\Phi\ge-(1+\gamma_0)z_a^2-o(1)$ and $V\ge m^{-1+8\varepsilon_2-\varepsilon_2-\varepsilon_2-o(1)}$. So the mean $\bar M$ of $V^+$ at the start is at least $m^{-1+4\varepsilon_2}$. The starts are independent and $V^+\le m^{\varepsilon_2}$, so $M_0\ge\frac12\bar M$ with a probability that tends to one.

*Overlaps between neurons.* *With a probability that tends to one, $\lvert\langle w_i,w_j\rangle\rvert\le\bar\rho$ with $\bar\rho=C\sqrt{(\Lambda+\log d)/d}$ for all $k\le N_1$ and all pairs of neurons that are not stopped.* Let $\rho=\langle w_i,w_j\rangle$. At the start this holds with $\frac{\bar\rho}2$, by a union over the pairs. The first-order change of $\rho$ in a step is $\eta y\varphi'(h_i)(h_j-\rho h_i)$ and the same with $i$ and $j$ exchanged. Its mean is $\eta\psi'(s_i)(s_j-\rho s_i)$ and the same exchanged, which adds up to $O(\Lambda/d)$ over the run. The mean of the second-order change is $\eta^2d\,(\mathbb{E}[\varphi'(h_i)\varphi'(h_j)]-\nu^2\rho)$ up to $O(\eta^2+\eta^3d+\eta^4d^2)$, whose sum over the run is $O(\frac1d)$, since $\eta d\to0$ and $\eta^2N_1=O(\frac1d)$. Because $\mathbb{E}\,\varphi'(g)=0$ for a standard Gaussian $g$, $\lvert\mathbb{E}[\varphi'(h_i)\varphi'(h_j)]\rvert\le\nu^2\lvert\rho\rvert$. So this drift never points away from zero. The random part of the change has a variance $O(\eta^2)$, in total $O(\frac1d)$, and exponential moments up to the order $\frac1\eta$. By Freedman's inequality and a union over pairs and steps, the sums of the random parts between any two steps are at most $\frac{\bar\rho}4$ for large $C$. Look at the last step before $k$ at which $\lvert\rho\rvert\le\frac{\bar\rho}2$. After it $\rho$ keeps its sign and the second-order drift does not increase $\lvert\rho\rvert$. So $\lvert\rho\rvert\le\frac{\bar\rho}2+\frac{\bar\rho}4+O(\frac{\Lambda}d)\le\bar\rho$ at step $k$.

*The variance.* Let $\Xi_{k+1}=M_{k+1}-\mathbb{E}[M_{k+1}\mid\text{past}]$. As a function of $u$, $V^+$ has a slope of at most $C\sqrt\Lambda\,(V^++m^{-2})$. The random part of the change of $u_i$ is $\eta\sqrt d\,y\,\varphi'(h_i)e_i$ to leading order, where $e_i$ is the coordinate of the input along the part of $w^\star$ that is orthogonal to $w_i$. For $i\ne j$ the label drops out of the product of two such terms, because $y^2=1$, and $\lvert\mathbb{E}[\varphi'(h_i)e_i\,\varphi'(h_j)e_j]\rvert\le C(\bar\rho+\frac\Lambda d)$: given $\langle w^\star,x\rangle$, the factors have a covariance $O(\bar\rho+\frac\Lambda d)$ and means $O(\sqrt{\Lambda/d})$. The part of $V^+$ after the step that is not linear in the noise is of second order, except at the kink of $V^+$ at $V=m^{-2}$, where it is at most $C\sqrt{\Lambda\Delta}\,m^{-2}$. Together

$$\begin{aligned}\mathbb{E}[\Xi_{k+1}^2\mid\text{past}]\le C\Lambda\Delta\Bigl[&\,m^{-1+\varepsilon_2}(M_k+m^{-2})+m^{-4}\\&+\bigl(\bar\rho+\tfrac\Lambda d+\sqrt{\Lambda\Delta}\bigr)(M_k+m^{-2})^2\Bigr].\end{aligned}$$

As long as $M_k\ge\frac14\bar M\ge\frac14m^{-1+4\varepsilon_2}$, the sum over $k\le N_1$ of $\mathbb{E}[(\Xi_{k+1}/M_k)^2\mid\text{past}]$ is at most $C\Lambda\,(m^{-3\varepsilon_2}+\bar\rho+\frac\Lambda d+\sqrt{\Lambda\Delta})$. This tends to zero because $\Lambda=o(d^{1/3})$. By Doob's inequality the sums $\sum_{l<k}\Xi_{l+1}/M_l$ stay below $\frac18$ in absolute value for all $k$, and the sum of the squares tends to zero. So $M_k\ge M_0\prod_{l<k}(1+\Xi_{l+1}/M_l)\ge\mathrm{e}^{-1/4}M_0>\frac14\bar M$ for all $k\le N_1$, with a probability that tends to one.

*The end.* So after $N_1$ steps some neuron has $V^+>0$. Either it has $z\ge z_b-\sqrt2$, because $E=0$ at the end of the path, or it was stopped on the positive side. In the second case take the first neuron that was stopped there, with the lowest number in a tie. It is known at the step at which it stops, and the later examples are independent of the past. So its later motion is that of a single neuron under the steps of SGD, without a condition. Choose $s_1\in(0,\frac12]$, which depends only on $\psi$, with $\psi'(s)\ge\frac a2s^{\kappa-1}$ for $0<s\le s_1$. While $\frac{Z_1}2\le z$ and $s\le s_1$, the drift of this neuron is upwards by the choice of $Z_1$, and the noise adds only $O(\Lambda^{-1/2})$ to $z$. So it stays above $\frac{Z_1}2\ge z_b$, or $s$ gets above $s_1$. In that case it can come back only through $[\frac{s_1}2,s_1]$. One step cannot jump over this interval. In it the drift is upwards, because $\eta d\to0$, and the noise in $s$ over the whole run has the variance $O(\frac1d)$. So with a probability that tends to one $s\ge\frac{s_1}2$ afterwards.

**Step 4, the last climb.** One known neuron now has $s\ge\varsigma_0=(z_b-\sqrt2)\sqrt{\Lambda/d}$. Let $\varsigma_j=2^j\varsigma_0$ for $j=0,1,\ldots$ as long as $3\varsigma_j\le\frac{s_1}2$. In stage $j$ the learning rate is $\eta=\delta\,\frac{a\,\varsigma_j^{\kappa-2}}{\nu^2d}$ with a small $\delta$ that depends only on $\kappa$. For $\frac{\varsigma_j}2\le s\le s_1$ the drift of $s$ per step is at least

$$\eta\,a\,s\Bigl(\tfrac13s^{\kappa-2}-\delta\varsigma_j^{\kappa-2}\Bigr)\ge C^{-1}\eta\,a\,\varsigma_j^{\kappa-1}.$$

So without noise $s$ grows from $\varsigma_j$ to $3\varsigma_j$ in $C\,\frac{\nu^2d}{a^2}\,\varsigma_j^{4-2\kappa}$ steps, and we give the stage this number of steps. The noise of the stage has a variance $O(\frac1d)$. Except with a probability of at most $2\exp(-C^{-1}\varsigma_j^2d)$ it stays below $\frac{\varsigma_j}2$ between any two steps of the stage. Then a neuron with $s\ge\varsigma_j$ at the start of the stage has $s\ge2\varsigma_j$ at its end: as long as $s\le s_1$ it stays above $\frac{\varsigma_j}2$, the drift of the whole stage adds at least $2\varsigma_j$, and the noise takes at most $\frac{\varsigma_j}2$. If $s$ gets above $s_1$, it stays above $\frac{s_1}2\ge3\varsigma_j$ by the argument of Step 3. The sum of the exceptional probabilities is at most $C\exp(-C^{-1}z_b^2\Lambda)\to0$. All stages together take at most $C\,d\,\varsigma_0^{4-2\kappa}\le Cz_b^{4-2\kappa}\Delta^{-1}$ steps, which is at most $\frac\varepsilon4N^\star$ if $z_b$ was chosen large. For $\varepsilon\to0$ this makes $z_b\to\infty$, and $z_a\to0$ by its choice in Step 2, so $\omega/N'$ and $1-N_1/N'$ tend to zero. At their end $s\ge\frac{s_1}6$, which does not depend on $\varepsilon$. If $\psi'>0$ on $(0,1)$, then $O(d)=o(N^\star)$ further steps at a learning rate of a small constant over $d$ take $s$ to any level below one. Then the learning rate is zero until $N$ examples are used. $\square$

> [!notation]
> - $\Lambda$ — the logarithm of the width.
> - $\Delta$ — the time that one step stands for.
> - $A$ — half the squared ratio of signal and noise.
> - $u$ — the overlap times $\sqrt d$.
> - $z$ — the overlap times $\sqrt{d/\Lambda}$. The part of the best path that is used goes from $z_a$ to $z_b$.
> - $\bar z$ — the best path.
> - $\tau$ — the time.
> - $c$ — the learning rate times $\sqrt{d/\Delta}$.
> - $T$ — a total time. $T^\star$ stands for $N^\star$ and $T'$ for $N'$.
> - $C$ — a constant that does not depend on $d$ or $m$.
> - $\zeta$ — the change of $z$ in one step.
> - $D$ — the drift of $z$.
> - $\mu$ — a parameter that sets the total time of the path.
> - $P$ — the function whose derivative is the slope $\varpi$ of the test function on the path.
> - $\varpi$ — this slope.
> - $\varepsilon_2$ — a small number. So is $\varepsilon_3$.
> - $\varrho$ — the distance of a neuron from the path, in the unit of $z$.
> - $\gamma_0$ — the curvature of the test function.
> - $\Phi$ — the exponent of the test function.
> - $V$ — the test function. $V^+$ is what is above $m^{-2}$.
> - $E$ — the cost of the rest of the path with a small addition.
> - $Z_1$ — the level at which a neuron is stopped.
> - $M_k$ — the average of $V^+$ over the neurons.
> - $\bar M$ — the mean of $V^+$ at the start.
> - $\rho$ — the overlap of two neurons with each other.
> - $\bar\rho$ — a bound on it.
> - $g$ — a standard Gaussian variable.
> - $h_i$ — the input of neuron $i$.
> - $e_i$ — the coordinate of the input along the part of $w^\star$ that is orthogonal to $w_i$.
> - $\Xi_k$ — the random part of the change of the average.
> - $s_1$ — an overlap up to which the signal has its leading form.
> - $\varsigma_j$ — the overlap at the start of stage $j$.
> - $\delta$ — a small constant.

## Remarks

- **What the schedule does.** At the start the learning rate is large, and the noise of single examples drives the overlaps of all neurons up and down. The rate falls like $k^{-1/2}$, so that the noise is not wasted: a large step also shrinks the overlap that a neuron has. In the end one neuron has an overlap that its signal can use, and the rate rises with it. This last part is known: it is the rate with the best ratio of signal to noise at the current overlap, which [[damian2023smoothing]] derive by a heuristic, written as a function of the examples that are left.
- **The noise is the resource.** A run could also use only its best start, the neuron with the largest of $m$ random overlaps, about $\sqrt{2\log m/d}$, and the learning rate that is best for it without noise. This needs $\frac{\nu^2}{a^2(\kappa-2)2^{\kappa-2}}\,\frac{d^{\kappa-1}}{(\log m)^{\kappa-2}}$ examples. That is more than $N^\star$ by the factors $1.62$, $1.91$ and $2.08$ for $\kappa=3,4,5$. The best path starts at $z=0$: on it the winner is a neuron that the examples have pushed up, and not the one that started best. [[ouerfelli2021selective]] made this observation in experiments for tensor power iteration.
- **The exact shape matters little.** For large $\Lambda$ a neuron follows a path $z(\tau)$ with a probability of about $m^{-I_0}$, where $I_0$ is the cost of the path, $\frac{z(0)^2}2+\int\frac{(\dot z-D(z,c))^2}{2\nu^2c^2}\,\mathrm{d}\tau$. So some neuron succeeds if a path with $I_0<1$ goes to infinity in time. By this criterion the best constant learning rate needs only $1.16$ times as many examples as the best schedule for $\kappa=3,4,5$ (computed, see the experiment).
- **An example.** $\kappa=3$, $\bar y(v)=\operatorname{sgn}(v)\operatorname{sgn}(\lvert v\rvert-\sqrt{2\log2})$ and $\varphi'(v)=\operatorname{sgn}(\lvert v\rvert-v_0)$ with the median $v_0\approx0.674$ of the absolute value of a standard Gaussian variable. Then $\nu=1$ and $a\approx0.474$.
- **How far the theorem is from a run.** The constants of the proof are very large. The experiment tests the formula and not the regime of the proof. At $d=100$ the predicted schedule has to be cut off near the end, where it would be larger than the largest useful rate, of the order $\frac1d$.
- **The condition $\log m=o(d^{1/3})$** comes from the bound on the overlaps between neurons. We do not know whether it is needed.

> [!notation]
> - $\bar y$ — the mean of the label as a function of the coordinate of the input along the hidden direction.
> - $\operatorname{sgn}$ — the sign of a number.
> - $v_0$ — the median of the absolute value of a standard Gaussian variable.
