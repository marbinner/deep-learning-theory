---
type: result
summary: "From a random start and with a signal above its threshold, the squared overlap of online SGD with a planted matrix follows a logistic curve whose random delay is a logarithm of the dimension minus that of a chi-squared variable."
rigor: proved
kind: theorem
provenance: original
author: "Claude Opus 5.6"
date: "2026-12-22"
experiment: planted-matrix-delay
assumes: ["[[A fresh noisy copy of the planted tensor at every step]]", "[[Gaussian weight vectors of about unit length]]", "[[One-pass SGD]]", "[[Learning rate of order one over the input dimension]]", "[[Squared loss]]", "[[Dimension tending to infinity]]"]
proof-uses: ["[[A process with small steps leaves an unstable point along a curve that a random amplitude selects]]"]
quantity: ["[[Order parameter]]"]
models: ["[[Tensor PCA]]"]
about: ["[[Effective dynamics of summary statistics]]", "[[Computational cost of weak recovery]]"]
review: draft
---

At every step SGD reads [[A fresh noisy copy of the planted tensor at every step|a fresh copy]] $M_t=\beta v^\star v^{\star\top}+Z_t$ of a planted matrix and takes a step on $\lVert M_t-\theta\theta^\top\rVert^2$ with the learning rate $\eta=c_\eta/d$. The start is random, $\theta_0\sim\mathcal{N}(0,I_d/d)$. Let $0<c_\eta<\beta$ and $g=\beta-c_\eta$. Let $s=\theta^\top v^\star$ be the overlap, and $r$ the squared length of the part of $\theta$ that is orthogonal to $v^\star$. Then there are random variables $\chi_d$ that converge in law to a $\chi^2$ variable with one degree of freedom, such that after $t/\eta$ steps

$$s^2=\frac{g}{1+\dfrac{g^2}{c_\eta\beta}\,\dfrac{d}{\chi_d}\,\mathrm{e}^{-8gt}}+o(1),\qquad r=\frac{c_\eta}{1-(1-c_\eta)\,\mathrm{e}^{-8c_\eta t}}+o(1)\tag{1}$$

in probability, uniformly for $t\le d^a$ with any $a>0$. In particular:

- **The time.** The first step at which $s^2$ is at least half of its final value $g$ is

$$\frac{d}{8c_\eta(\beta-c_\eta)}\Bigl[\log d+\log\frac{(\beta-c_\eta)^2}{c_\eta\beta}-\log\chi_d+o(1)\Bigr].\tag{2}$$

- **The best learning rate.** The leading term is smallest for $c_\eta=\beta/2$, where it is $\frac{1}{2\beta^2}d\log d$ steps.
- **The end.** The squared cosine between $\theta$ and $v^\star$ goes to $1-c_\eta/\beta$ and stays there for any polynomial number of steps. At the learning rate of the fastest escape it is $\frac12$.

```figure
id: planted-matrix-random-delay
title: Squared cosine between the weights and a planted matrix for three runs of online SGD and for the average over runs
about: The formula (1) of the theorem without its error terms, as the squared cosine s²/(s² + r), for the signal β, the step-size constant c and the dimension d that the reader sets. The three runs have the random number χ at which a quarter, half and three quarters of all runs are earlier, which is 1.323, 0.455 and 0.102. The average over all runs is a sum over 120 values of the Gaussian variable whose square is χ. Drawn for 0 to 2d steps.
x: online steps divided by *d* | 0 .. 2
y: squared cosine with the planted vector | 0 .. 1
control: s | signal *β* | 1.2 .. 4 step 0.1 | 2
control: c | step-size constant *c* | 0.2 .. 1 step 0.1 | 1
control: q | *d*, as a power of two | 5 .. 25 step 1 | 10
let: g = s - c
let: a = g^2 / (c * s) * 2^q * exp(-8 * g * c * x)
let: r = c / (1 - (1 - c) * exp(-8 * c^2 * x))
series: a run with a quarter before it | g / (g + r * (1 + a / 1.323))
series: the run in the middle | g / (g + r * (1 + a / 0.455))
series: a run with a quarter after it | g / (g + r * (1 + a / 0.102))
series: average over all runs | sum(i, 1, 120, 0.04 * exp(-(0.04 * i - 0.02)^2 / 2) * sqrt(2 / pi) * g / (g + r * (1 + a / (0.04 * i - 0.02)^2))) | grey
```

> [!notation]
> - $\theta_0$ — the weights before the first step.
> - $s$ — the overlap of the weights with the planted vector.
> - $r$ — the squared length of the part of the weights that is orthogonal to the planted vector.
> - $g$ — the signal-to-noise ratio of one copy minus the step-size constant.
> - $\chi_d$ — the random number of a run that sets its delay.
> - $a$ — a positive number.

## Proof

We apply [[A process with small steps leaves an unstable point along a curve that a random amplitude selects]] to $z=(s,r)$ on the set $r\ge0$.

**The process.** Let $\varsigma^2=\lVert\theta\rVert^2=s^2+r$ and $\Psi=2(Z_t+Z_t^\top)\theta$. The step is

$$\theta'=\theta+\eta\bigl(4\beta s\,v^\star-4\varsigma^2\theta+\Psi\bigr),$$

and $\Psi$ is Gaussian given $\theta$ with the covariance matrix $8\varsigma^2I_d+8\theta\theta^\top$. So $(s,r)$ is a Markov chain. The mean change of $s$ is $4\eta s(\beta-\varsigma^2)$. The part of $\Psi$ that is orthogonal to $v^\star$ has a mean squared length of $8\varsigma^2(d-1)+8r$, so the mean change of $r$ is $\eta\bigl(-8\varsigma^2r+8c_\eta\varsigma^2\bigr)$ up to $C\eta/d$. The closed equation is

$$\frac{\mathrm{d}s}{\mathrm{d}t}=4s(\beta-s^2-r),\qquad\frac{\mathrm{d}r}{\mathrm{d}t}=-8(s^2+r)(r-c_\eta).$$

The noise of a step has moments of every order that are bounded for bounded $(s,r)$, since $\lVert\Psi\rVert^2/d$ has them, and its covariance matrix converges to a continuous function. The noise of $s$ is $\Psi^\top v^\star$ with the variance $8\varsigma^2+8s^2$. This is (a). For (b), $\sqrt d\,s$ is standard Gaussian at the start and $\sqrt d(r-1)$ converges to an independent Gaussian variable.

**The solution without overlap.** For $s=0$ the equation for $r$ is logistic. From $r=1$ its solution is the second formula in (1), which we call $\bar r_t$, and it goes to $c_\eta$ exponentially fast. At $(0,c_\eta)$ the matrix of derivatives is diagonal with the entries $\mu=4g>0$ for $s$ and $-8c_\eta$ for $r$. This is (c) and (d). All solutions exist for all time, because $\varsigma^2$ falls when it is above $\beta+c_\eta$.

**The curve.** On the line $r=c_\eta$ the velocity of $r$ is zero, so the curves that leave $(0,c_\eta)$ lie on it. There $\frac{\mathrm{d}}{\mathrm{d}t}s^2=8s^2(g-s^2)$, and the solution with $s^2\mathrm{e}^{-2\mu t}\to v^2$ for $t\to-\infty$ is $g/(1+\frac{g}{v^2}\mathrm{e}^{-8gt})$. It ends at $s^2=g$, $r=c_\eta$. There the matrix of derivatives is triangular with the entries $-8g$ and $-8\beta$ on the diagonal. So part 3 of the general theorem applies.

**The amplitude.** Along the solution without overlap $s$ grows at the rate $4(\beta-\bar r_t)$. From $\frac{\mathrm{d}}{\mathrm{d}t}\log\bar r_t=8(c_\eta-\bar r_t)$ we get $\exp\bigl(-8\int_0^t(\beta-\bar r_\tau)\,\mathrm{d}\tau\bigr)=\mathrm{e}^{-8gt}/\bar r_t$. The number $\Xi$ is therefore Gaussian with mean zero and variance

$$\lim_{t\to\infty}\bar r_t\Bigl(1+c_\eta\int_0^\infty\frac{\mathrm{e}^{-8gt}}{\bar r_t}\,8\bar r_t\,\mathrm{d}t\Bigr)=c_\eta\Bigl(1+\frac{c_\eta}{g}\Bigr)=\frac{c_\eta\beta}{g},$$

where the first term is the random start and the second the noise of the steps. With $T_d=\frac{\log d}{2\mu}=\frac{\log d}{8g}$ and $\Xi_d^2=\frac{c_\eta\beta}{g}\chi_d$, part 3 of the general theorem gives (1). Setting the denominator in (1) to two gives (2), and $c_\eta(\beta-c_\eta)$ is largest at $\beta/2$. $\square$

> [!notation]
> - $z$ — the pair of the overlap and the squared length of the rest.
> - $\varsigma$ — the length of the weights.
> - $\Psi$ — the noise of one step.
> - $\bar r_t$ — the squared length at the time $t$ of the solution without overlap.
> - $\mu$ — the growth rate of a small overlap.
> - $\Xi$ — the amplitude with which the overlap leaves zero. $\Xi_d$ is that of one run.
> - $T_d$ — the time at which an overlap of the size of a random one has grown to order one.
> - $\tau$ — a time.
> - $v$ — the size of a small overlap on the curve, carried to time zero.
> - $C$ — a constant that does not depend on the dimension.

## Remarks

- **What was known.** [[benarous2022highdimensional]] derives the equations for $s$ and $r$ on bounded times ([[Online SGD on noisy copies of a planted tensor follows two equations with a critical signal strength]]) and the linear diffusion of $\sqrt d\,s$ near the start ([[From a random start the overlap with a planted matrix follows a linear diffusion that turns unstable at a critical signal]]). It says that by putting such diffusions together on many scales "we expect that one could show that for any $\lambda>1$, SGD reaches the stable fixed points at $(\pm m_\star(2),1)$ in $O(n\log n)$ steps (with precise asymptotics, etc.)", where `λ` is the signal, `n` the dimension and the step-size constant is one (Section 3.3). This note proves it with the asymptotics. For the squared error on fresh copies, [[benarous2021online]] gives a number of steps that is enough up to a logarithm (Theorem 1.3). For several planted directions and well separated signal strengths, [[benarous2024stochastic]] proves that all are found (Theorem 1.9).
- **The same law in online PCA.** [[dey2026phase]] proves for [[Online PCA from a random start finds the leading direction at a sharp multiple of d log d samples, with a random overlap in a window around it|online PCA]] that the overlap at each single time in the critical window has the law of such a curve with a delay of the form $-\log\lvert\text{Gaussian}\rvert$ over the growth rate. Its proof compares the run with one logistic curve at each step of the critical window (Lemma 6.6). New here are the model with a planted matrix, a theorem on the path as a whole and up to any power of $d$, and the length $r$ of the rest.
- **The share of the noise.** In the variance of $\Xi$ the random start has the share $1-c_\eta/\beta$ and the noise of the steps the share $c_\eta/\beta$. At the learning rate of the fastest escape they are equal. Near the threshold $c_\eta=\beta$ nearly all of the initial overlap that matters comes from the noise.
- **Speed against accuracy.** A learning rate below $\beta/(2d)$ gives a larger final overlap and a longer escape. Above it both get worse.
- **The experiment** compares the law of (2) and the path (1) with 10,000 runs at $\beta=2$ for each of $c_\eta=1$ and $0.5$ and each of the dimensions 64, 256 and 1024. The table has the share of the runs that have found the matrix at the times before which the law puts a quarter, half and three quarters of them. The standard error of a share is at most 0.005.

| $c_\eta$ | $d$ | a quarter | half | three quarters |
|---|---|---|---|---|
| 1 | 64 | 0.269 | 0.484 | 0.712 |
| 1 | 256 | 0.260 | 0.487 | 0.732 |
| 1 | 1024 | 0.247 | 0.489 | 0.740 |
| 0.5 | 64 | 0.278 | 0.492 | 0.733 |
| 0.5 | 256 | 0.262 | 0.499 | 0.739 |
| 0.5 | 1024 | 0.250 | 0.496 | 0.744 |

- **How far the experiment is from the law.** The shares differ from the law by up to 0.04 for $d=64$ and by about 0.01 for $d=1024$. At $c_\eta=1$ the last deviations are about two standard errors, so they are still visible in this dimension. For small $d$ more runs than the law says are early, and more are late: the times are a little more spread out.
- **The distance from the curve.** For each run we take (1) with the value of $\chi_d$ for which $s^2$ reaches half of $g$ when the run does. This shifts the curve of $s$ in time and leaves $r$ as it is. We take the largest distance between the points $(\lvert s\rvert,r)$ of the formula and of the run until one unit of time after this. The theorem says that it goes to zero and gives no rate. Its mean times $\sqrt d$ is 5.00, 4.77 and 4.80 for $c_\eta=1$ and 2.46, 2.44 and 2.45 for $c_\eta=0.5$, in the three dimensions. So it falls like $d^{-1/2}$ here.
- **Slower for small learning rates.** For $c_\eta<\beta/3$ and $c_\eta\ne1$ the length $r$ comes to rest so slowly that by the remarks of the [[A process with small steps leaves an unstable point along a curve that a random amplitude selects|general theorem]] the error should be of the larger order $d^{-c_\eta/(\beta-c_\eta)}$. (For $c_\eta=1$ the length of a random start is at rest from the beginning.) At $c_\eta=0.5$ this is $d^{-1/3}$, which the dimensions above do not show. At $c_\eta=0.2$ the distance times $\sqrt d$ does grow: it is 1.80 for $d=256$, 2.88 for $4096$ and 6.89 for $65536$, with the standard errors 0.03, 0.04 and 0.3.
- **What is not covered.** One copy for all steps, which is the usual form of [[Tensor PCA]]. Tensors of order three and more, whose rest point without overlap is stable. And signals close to the threshold, where $g$ goes to zero with $d$.
