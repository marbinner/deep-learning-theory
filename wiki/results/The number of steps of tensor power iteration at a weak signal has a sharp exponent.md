---
type: result
summary: "Tensor power iteration with a slightly too weak signal needs a number of steps whose logarithm is, to leading order, an inverse power of the signal times a constant: the least cost of a path of kicks to an unstable point."
rigor: proved
kind: theorem
provenance: original
author: "Claude Opus 5.6"
date: "2026-12-22"
experiment: steps-of-weak-tensor-iteration
assumes: ["[[Dimension tending to infinity]]", "[[Uniform initialization on the sphere]]"]
uses: ["[[Tensor power iteration from a random start takes a time that is exponential in an inverse power of a weak signal]]"]
independent-of: [architecture]
models: ["[[Tensor PCA]]"]
about: ["[[Computational cost of weak recovery]]"]
review: draft
---

The setting is that of [[Tensor power iteration from a random start takes a time that is exponential in an inverse power of a weak signal]]. One tensor $\beta\,(v^\star)^{\otimes\kappa}+Z$ of order $\kappa\ge3$ is given, with $\beta>0$, a unit vector $v^\star\in\mathbb{R}^d$ and independent standard Gaussian entries in $Z$. Power iteration starts from [[Uniform initialization on the sphere|a uniform point of the sphere]]. The unit vector after $t$ steps is $v_t$, and $T$ is the first step with $\lvert\langle v_T,v^\star\rangle\rvert\ge1-\delta$ for a fixed $\delta\in(0,1)$. Let

$$\gamma_d=\beta\,d^{-(\kappa-1)/2},\qquad\Lambda_d=\gamma_d^{-2/(\kappa-2)},$$

and let $A_\kappa$ be the least cost of a path of kicks $\zeta_j$ that starts at zero and gets to one,

$$A_\kappa=\inf\Bigl\{\tfrac12\sum_{j=0}^J\zeta_j^2\;:\;J\ge0,\;s_0=\zeta_0,\;s_j=s_{j-1}^{\kappa-1}+\zeta_j,\;s_J\ge1\Bigr\}.\tag{1}$$

**1. A sharp exponent.** Let $\gamma_d\to0$ and $\gamma_d(\log d)^{(\kappa-2)/2}\to\infty$. For every $\varepsilon\in(0,1)$, with probability tending to one,

$$\exp\bigl((1-\varepsilon)A_\kappa\Lambda_d\bigr)\le T\le\exp\bigl((1+\varepsilon)A_\kappa\Lambda_d\bigr)+(1+\varepsilon)\frac{\log\log d}{\log(\kappa-1)}.\tag{2}$$

So $\frac{\log T}{\Lambda_d}\to A_\kappa$ in probability whenever $\Lambda_d$ is large compared with $\log\log\log d$.

**2. Where the time becomes polynomial.** Let $\gamma_d=\varrho\,(\log d)^{-(\kappa-2)/2}$ with a constant $\varrho>0$, and let $\tau=A_\kappa\,\varrho^{-2/(\kappa-2)}$. If $\tau<\frac1{2(\kappa-1)}$, then $T=d^{\,\tau+o(1)}$ in probability. If $\tau\ge\frac1{2(\kappa-1)}$, or if $\gamma_d(\log d)^{(\kappa-2)/2}\to0$, then $T\ge d^{\,\frac1{2(\kappa-1)}-o(1)}$ with probability tending to one.

**3. The constant.** For every $\kappa\ge3$

$$0<A_\kappa<\tfrac12,\qquad A_\kappa\to\tfrac12\ \text{ for }\kappa\to\infty .$$

Numerically $A_3\approx0.3179$, $A_4\approx0.4242$ and $A_5\approx0.4601$.

> [!notation]
> - $\kappa$ — the order of the tensor.
> - $Z$ — the noise tensor.
> - $\beta$ — the strength of the signal. $\gamma_d$ is its size against the noise at a random start.
> - $T$ — the number of steps.
> - $\Lambda_d$ — the scale of the logarithm of the time.
> - $A_\kappa$ — the constant of the exponent.
> - $\zeta_j$ — the kicks along a path.
> - $s_j$ — the positions on the path.
> - $J$ — the index of the last position of the path, which has $J+1$ kicks.
> - $\varrho$ — the strength of the signal at the edge of polynomial time.
> - $\tau$ — the exponent of the time there.

## Proof

**The reduction** is due to [[wu2024sharp]]. Let $a_{t+1}=\beta\langle v_t,v^\star\rangle^{\kappa-1}$, which is the signal in the iterate $t+1$ before it is normalized, and $a_0=0$. Their Lemma 3.1 and Proposition 3.1 give

$$a_{t+1}=\gamma_d\,\chi_t\,(a_t+\varpi_t+\varsigma_t\,g_t)^{\kappa-1}$$

with independent standard Gaussian variables $g_0,g_1,\ldots$, where $a_t$, $\varpi_t$ and $\varsigma_t$ are functions of what is known before $g_t$. The factor $\chi_t$ comes from the norm of the iterate and depends on $g_t$ too, although the proposition says otherwise. We use only its bound. There is an $\varepsilon_\kappa\in(\frac14,\frac12)$ such that, except with a probability of at most $\exp(-C^{-1}\sqrt d)$,

$$\lvert \chi_t-1\rvert,\ \lvert \varpi_t\rvert,\ \lvert \varsigma_t-1\rvert\ \le\ e_d:=C\,d^{-1/(3\kappa)}\qquad\text{for all }t<\min(T_\circ,\,d^{1/(2\kappa-2)}),\tag{3}$$

where $T_\circ$ is the first $t$ with $\lvert a_t\rvert\ge d^{\varepsilon_\kappa}$. This holds for every $\gamma_d$. (The source states the rate $d^{-1/6}$. For the factor $\chi_t$ its proof gives this for $\kappa=3$ only, because $\lvert\chi_t-1\rvert$ can be of the order $d^{2\varepsilon_\kappa-1}=d^{-5/(6\kappa-6)}$. The same proof gives the rate above for all $\kappa$, and we need only that $e_d\to0$.) With probability tending to one all $\lvert g_t\rvert$ with $t<d^{1/(2\kappa-2)}$ are at most $\sqrt{2\log d}$. Then the overlap before both of these times is at most of the order $d^{\varepsilon_\kappa-1/2}\sqrt{\log d}$, so $T\ge\min(T_\circ,d^{1/(2\kappa-2)})$ for large $d$. If $\gamma_d$ is at least a power of $\frac1{\log d}$ and $T_\circ<d^{1/(2\kappa-2)}$, then also $T\le T_\circ+1$ with probability tending to one. This is their Lemma 3.4. They state it for $\gamma_d(\log d)^{(\kappa-2)/2}\to\infty$, but apart from $T_\circ<d^{1/(2\kappa-2)}$ the proof uses only that $\gamma_d\,d^{(6\kappa-11)/12}$, the order of the signal after the step $T_\circ$, is larger than $d^{1/2+1/24}$. So we have to find $T_\circ$. Let

$$\xi_t=\Lambda_d^{-1/2}\lvert a_t+\varpi_t+\varsigma_tg_t\rvert,\qquad \omega_t=\Lambda_d^{-1/2}\lvert g_t\rvert .$$

Because $\gamma_d\Lambda_d^{(\kappa-2)/2}=1$, (3) gives

$$\Lambda_d^{-1/2}\lvert a_{t+1}\rvert=\chi_t\,\xi_t^{\kappa-1},\qquad \xi_{t+1}\le(1+e_d)\,\xi_t^{\kappa-1}+(1+e_d)\,\omega_{t+1}+e_d .\tag{4}$$

**Two facts about (1).** The kicks can be taken nonnegative. For let $s_j'$ be the path with the kicks $\lvert\zeta_j\rvert$, which has the same cost. Then $\lvert s_j\rvert\le\lvert s_{j-1}\rvert^{\kappa-1}+\lvert\zeta_j\rvert\le s_j'$ by induction, for even and for odd $\kappa$. In the same way a nonnegative sequence with $s_0\le\zeta_0$, $s_j\le s_{j-1}^{\kappa-1}+\zeta_j$ and $\zeta_j\ge0$ stays below the path with the same kicks. So if it gets to one, its cost is at least $A_\kappa$.

**$T$ is not smaller.** Let $\Lambda_d\to\infty$ and let $M_d$ be a number of steps with $M_d\le\exp((1-\varepsilon)A_\kappa\Lambda_d)$ and $M_d\le d^{1/(2\kappa-2)}$. Let $\iota\in(0,\frac14)$ be small and $T_1$ the first $t$ with $\xi_t\ge1-\iota$. Let $r\in(0,1-\iota)$ be small too. Before $T_1$ the signal $\lvert a_t\rvert$ stays below $\Lambda_d^{1/2}$. If $\Lambda_d\le d^{1/4}$, this is less than $d^{\varepsilon_\kappa}$, so $T_1<T_\circ$. (If $\Lambda_d>d^{1/4}$, use $\Lambda=d^{1/4}$ in place of $\Lambda_d$ in $\xi_t$, $\omega_t$ and from here on. Then the factor $\gamma_d\Lambda^{(\kappa-2)/2}\le1$ appears in front of $\xi_t^{\kappa-1}$, so the inequality in (4) still holds. And $M_d\le d^{1/(2\kappa-2)}\le\exp((1-\varepsilon)A_\kappa d^{1/4})$ for large $d$.) *Claim: there is a number $J$ that depends on $\iota$, $r$ and $\kappa$ only, such that for large $d$, if the bounds (3) hold, $T_1=t<M_d$ implies*

$$\sum_{u=\max(0,t-J)}^t\omega_u^2\ \ge\ 2A_\kappa(1-\tfrac\varepsilon2).\tag{5}$$

Let $\mu>0$ be the minimum of $s-s^{\kappa-1}$ on $[r,1-\iota]$. *First case: $t\ge J$ and $\xi_u>r$ for all $u$ from $t-J$ to $t-1$.* Adding (4) over these steps gives

$$(1+o(1))\sum_{u=t-J+1}^t\omega_u\ \ge\ \sum_{u=t-J}^{t-1}(\xi_u-\xi_u^{\kappa-1})+\xi_t-\xi_{t-J}-o(1)\ \ge\ J\mu-1-o(1).$$

So the sum of the $\omega_u^2$ is at least $(J\mu-2)^2/J$, which is more than $1\ge2A_\kappa$ for large $J$. *Second case: $\xi_u\le r$ for some $u$ from $\max(0,t-J)$ to $t-1$, or $t<J$.* Take the last such $u$, or $u=-1$ and $\xi_{-1}=0$ if there is none. The sequence $0,\xi_{u+1},\ldots,\xi_{t-1},\xi_t+\iota$ gets to one. By (4) it satisfies the inequality of the second fact with kicks that are at most $\omega_{u'}(1+o(1))+o(1)$, plus $r^{\kappa-1}$ for the first one and $\iota$ for the last one. So $\sqrt{2A_\kappa}\le(1+o(1))\bigl(\sum \omega_{u'}^2\bigr)^{1/2}+r^{\kappa-1}+\iota+o(1)$, and (5) follows if $r$ and $\iota$ were chosen small enough.

The sum in (5) is $\Lambda_d^{-1}$ times a sum of at most $J+1$ squares of standard Gaussian variables. So for one $t$ the event (5) has a probability of at most $C(1+\Lambda_d)^J\exp(-(1-\frac\varepsilon2)A_\kappa\Lambda_d)$, and

$$\mathbb{P}(T_1<M_d)\le M_d\,C(1+\Lambda_d)^J\exp\bigl(-(1-\tfrac\varepsilon2)A_\kappa\Lambda_d\bigr)+\exp(-C^{-1}\sqrt d)\to0 .$$

If $T_1\ge M_d$, then $\lvert a_t\rvert<d^{\varepsilon_\kappa}$ for all $t\le M_d$, so $T_\circ>M_d$ and $T\ge\min(T_\circ,d^{1/(2\kappa-2)})\ge M_d$. This proves the lower bounds of parts 1 and 2. For the case $\gamma_d(\log d)^{(\kappa-2)/2}\to0$ note that then $\Lambda_d/\log d\to\infty$, so that the only condition is $M_d\le d^{1/(2\kappa-2)}$. The bound $T\ge(1-\varepsilon)\frac{\log\log d}{\log(\kappa-1)}$ is part of the source's theorem and not needed here.

**$T$ is not larger.** Take a path of (1) with $\zeta_j\ge0$ and cost at most $(1+\frac\varepsilon4)A_\kappa$, and add a small number to its last kick, so that $s_J\ge1+2\iota$ and the cost is at most $(1+\frac\varepsilon3)A_\kappa$. Divide the time into blocks of $J+1$ steps. Let $u$ be the first step of a block and $\iota'>0$ small. For $j=0,\ldots,J$ consider the event that $g_{u+j}$ has the sign of $a_{u+j}+\varpi_{u+j}$ (any fixed sign if this is zero) and $\omega_{u+j}\ge\zeta_j+\iota'$. The sign is known before $g_{u+j}$. So, whatever happened before, all of these events occur with a probability of at least

$$\prod_{j=0}^J\mathbb{P}\bigl(g\ge\Lambda_d^{1/2}(\zeta_j+\iota')\bigr)\ \ge\ \exp\bigl(-(1+\tfrac\varepsilon2)A_\kappa\Lambda_d\bigr)$$

for a standard Gaussian $g$, small $\iota'$ and large $d$. If they occur, then $\xi_{u+j}\ge(1-e_d)\xi_{u+j-1}^{\kappa-1}+(1-e_d)(\zeta_j+\iota')-e_d$, and by induction $\xi_{u+j}\ge s_j$ for large $d$. So $\xi\ge1+2\iota$ at the end of the block.

The first $M_d=\exp((1+\frac34\varepsilon)A_\kappa\Lambda_d)$ steps have at least $\frac{M_d}{J+2}$ blocks for large $d$. So all of them fail with a probability of at most $\exp\bigl(-\frac1{J+2}\exp(\frac\varepsilon4A_\kappa\Lambda_d)\bigr)\to0$, as long as $T_\circ$ and $d^{1/(2\kappa-2)}$ are not reached. The end of the first block that succeeds is a stopping time, so the kicks after it are again independent of the past.

From there the noise can hardly stop the growth. Let $q=\kappa-1$, and let $\xi_u\ge1+2\iota$ now at the step $u$. If $\omega_{u+i}\le\iota''(1+\iota)^{q^i}$ for all $i\ge1$ with a small enough $\iota''$, then by induction $\xi_{u+i+1}\ge(1-\iota''')\xi_{u+i}^q$ with a small $\iota'''$, so $\log \xi_{u+i}\ge q^i\log(1+\iota)$, up to the step $T_\circ$. The probability that this fails is at most $\sum_i2\exp\bigl(-\frac12\Lambda_d\iota''^2(1+\iota)^{2q^i}\bigr)\to0$. The signal gets to $d^{\varepsilon_\kappa}$ as soon as $q^i\ge C\log d$, which is after $\frac{\log\log d}{\log q}+C$ steps.

So $T_\circ\le M_d+\frac{\log\log d}{\log q}+C$ with probability tending to one, if this number is less than $d^{1/(2\kappa-2)}$. In part 1 it is, because $\Lambda_d=o(\log d)$. In part 2 it is $d^{(1+\frac34\varepsilon)\tau}$, and for small $\varepsilon$ this is small enough if $\tau<\frac1{2\kappa-2}$.

**Part 3.** One kick $\zeta_0=1$ costs $\frac12$. For two kicks let $s_0^{\kappa-1}=1-\nu$ with a small $\nu>0$. They cost $\frac12\bigl((1-\nu)^{2/(\kappa-1)}+\nu^2\bigr)=\frac12-\frac\nu{\kappa-1}+O(\nu^2)$. So $A_\kappa<\frac12$. For the lower bound let $s_j$ be the first position on a path with $s_j\ge\nu_\kappa:=1-\kappa^{-1/2}$. The position before is less than $\nu_\kappa$, so it adds at most $\nu_\kappa^{\kappa-1}$, and $\zeta_j\ge\nu_\kappa-\nu_\kappa^{\kappa-1}$. This is positive, and it tends to one for $\kappa\to\infty$. The three values come from the numerical minimization of (1), see the experiment, and are not part of the proof. $\square$

> [!notation]
> - $a_t$ — the signal in step $t$.
> - $\chi_t$ — the factor from the norm of the iterate.
> - $\varpi_t$ — the error from the memory of the noise.
> - $\varsigma_t$ — the size of the new noise.
> - $g_t$ — the new Gaussian noise, and $g$ a standard Gaussian variable.
> - $e_d$ — a bound on the three errors.
> - $\varepsilon_\kappa$ — an exponent. $T_\circ$ is the first step at which the signal is at least $d^{\varepsilon_\kappa}$.
> - $\xi_t$ — the position in units in which the unstable point is one.
> - $\omega_t$ — the size of the kick in the same units.
> - $M_d$ — a number of steps.
> - $T_1$ — the first step close to the unstable point.
> - $\iota$ — a small constant, also with primes.
> - $r$ — a position near zero.
> - $\mu$ — how far the map moves down at least between $r$ and $1-\iota$.
> - $u$ — a step.
> - $q$ — the power $\kappa-1$.
> - $\nu$ — a small number. $\nu_\kappa$ is a level close to one.

## Remarks

- **What is new.** Theorem 2.1 of [[wu2024sharp]] has the power of the signal in the exponent and puts the constant between $\frac12\bigl(\frac{(\kappa-2)^{\kappa-2}}{(\kappa-1)^{\kappa-1}}\bigr)^{2/(\kappa-2)}$ and $\frac12$. For $\kappa=3$ these are $0.03$ and $0.5$. The lower one is the cost of the largest single kick that every path needs, the upper one is that of a single kick from zero to one. The truth is in between because several kicks share the work: for $\kappa=3$ the best path visits about $0.43$, $0.69$, $0.83$, $0.92$ and so on, with kicks of $0.43$, $0.50$, $0.36$, $0.22$.
- **What is not new.** The reduction to one number is the source's. That a map with small Gaussian noise follows a given path with a probability whose logarithm is minus half the sum of the squared kicks is known from the theory of large deviations ([[klebaner1996large]], Theorem 2.1 and Example 3.2), and so is the idea that the least such cost sets the time of an exit. For $\kappa=3$ the constant is the value of a problem that was studied before. [[hognas2025exit]] consider the exit from $[-1,1]$ of a chain that repeats a multiple of $x^2$ and adds small noise. Their upper bound from two kicks is $\frac38$ in our case (Example 4.1 on arXiv). New here are the matching lower bound, the value $0.3179$, and the use for power iteration.
- **The wait is for luck, not for growth.** The map $s\mapsto s^{\kappa-1}$ pulls everything below one back to zero, and it forgets the past at once. So the iteration makes one attempt after the other, each of a few steps. This is why the time is exponential in $\Lambda_d$. It also suggests that several starts on the same tensor shorten it only by their number, but this is not proved here.
- **Compare with fresh examples.** For [[One-pass SGD|one-pass SGD]] with small steps the corresponding path is continuous, and the best schedule makes its cost explicit ([[No learning rate schedule lets a wide network find a hidden direction in fewer fresh examples than a sharp count]]). Here every step is of the size of the whole path, and the constant has no closed form that we know of.
- **How large is large.** At $d=80$ and $\gamma_d=0.35$, which is $\Lambda_d\approx8$, the mean time until the overlap is $\frac12$ is $81$ steps on one tensor in the experiment, with a standard error of about $5$ from $400$ tensors, and $74$ with a new tensor in every step. This tests the reduction and not the constant: $\frac{\log T}{\Lambda_d}$ is still about $0.55$, and the time is far beyond the $d^{1/4}\approx3$ steps for which the reduction is proved. The constant is seen in the chain (4) without the errors, which the experiment solves without sampling. The logarithm of its mean time grows with the slope $0.314$ between $\Lambda=30$ and $40$ and $0.316$ between $50$ and $60$.
- **Beyond $d^{1/(2\kappa-2)}$ steps** the reduction of the source is not proved, because the iterates then have used too much of the noise. So part 2 does not show that the time is more than polynomial for weaker signals, which the source conjectures.
