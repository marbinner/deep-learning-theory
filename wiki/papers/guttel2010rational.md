---
type: paper
title: "Rational Krylov Methods for Operator Functions"
authors: [Stefan Güttel]
year: 2010
venue: "Doctoral thesis, Technische Universität Bergakademie Freiberg (MIMS EPrint 2017.39)"
url: "https://eprints.maths.manchester.ac.uk/2586/"
summary: "A thesis on linear spaces built from a matrix and one vector by solving shifted linear systems. One section describes a single space that approximates the solution of a linear equation at every time, with an error that falls exponentially."
review: draft
---

## What it shows

The solution of the linear equation $\dot u=Mu$ that starts at $v$ is $u(\tau)=\exp(\tau M)v$. A rational Krylov space of dimension $k$ (`m` in the thesis) approximates it without computing the exponential of the large matrix. The space is spanned by $v$ multiplied by rational functions of $M$ with prescribed poles, and each pole costs the solution of one linear system. The small problem inside the space gives the approximation, which the thesis calls the Rayleigh–Ritz approximation.

- **Nearly the best that is possible (Theorem 4.10).** If $M$ is self-adjoint, the error of the approximation is at most $2\lVert v\rVert$ times the error of the best rational function with these poles, on any interval that contains the spectrum of $M$.
- **One space for all times (Section 7.6.2).** The section describes a method of Druskin, Knizhnerman and Zaslavsky (2009). Let the spectrum lie in $[-b_0,-a_0]$ with $0<a_0<b_0$. The poles depend on this interval and not on the time. For every time $\tau$,

$$\limsup_{k\to\infty}\lVert u(\tau)-u_k(\tau)\rVert^{1/k}\le\frac1\varrho .$$

So the error falls about like $\varrho^{-k}$. The rate is (Eq. 7.20)

$$\varrho=\exp\Bigl(\frac\pi4\,\frac{Q(1-\kappa)}{Q(\kappa)}\Bigr),\qquad \kappa=\Bigl(\frac{1-\sqrt{b_0/a_0}}{1+\sqrt{b_0/a_0}}\Bigr)^4 .$$

- **Why it works.** The exponential is an integral of $(\nu I-M)^{-1}$ over the imaginary axis, with a factor that contains the time. So it is enough to approximate this inverse for all $\nu$ on the axis, and there the time does not appear. This is a problem of Zolotarev about rational functions that are small on the spectrum and large on the axis.
- **Real poles.** In this argument the poles lie on the imaginary axis. The thesis quotes Le Bailly and Thiran (2000) for rational functions with real poles in $[a_0,b_0]$ that reach the same rate in Zolotarev's problem. Real poles are cheaper to compute with.
- **An example (Section 9.1).** For a discretized Maxwell equation the spectrum lies in $[-10^8,-1]$, and the formula gives $\varrho=1.28$.

> [!notation]
> - $M$ — the matrix or linear operator of the equation, `A` in the thesis.
> - $v$ — the start of the solution, `b` in the thesis.
> - $u$ — the solution of the equation. $u_k(\tau)$ is its approximation at time $\tau$ in the space of dimension $k$.
> - $\tau$ — the time in the equation.
> - $a_0$, $b_0$ — the ends of an interval of positive numbers whose negatives contain the spectrum.
> - $\varrho$ — the factor by which the error falls with each dimension, `R` in the thesis.
> - $\kappa$ — a number between zero and one that depends on $b_0/a_0$ only.
> - $Q(s)$ — the complete elliptic integral $\int_0^1\bigl((1-z^2)(1-sz^2)\bigr)^{-1/2}\,\mathrm{d}z$, `K` in the thesis.
> - $s$, $z$ — real numbers between zero and one.
> - $\nu$ — a complex number on the imaginary axis.

## Limits

- The section is a sketch, as the thesis says itself. The source of the method is V. Druskin, L. Knizhnerman and M. Zaslavsky, "Solution of large scale evolutionary problems using rational Krylov subspaces with optimized shifts", SIAM Journal on Scientific Computing 31 (2009), 3760–3780. It was not read for this note.
- The bound is a limit for growing dimension at a fixed time. It has no constant and no statement that is uniform in the time.
- The rate depends on the interval that contains the spectrum. It is good only if $b_0/a_0$ is moderate, and zero must not be in the interval.
- The equation is linear, and $M$ does not change in time. The spectrum is real and negative.
- The theorem bounds the error from above. It does not say that no smaller space would do.
- Nothing in the thesis is about training or neural networks.

Read for this note: the copy of the thesis at the University of Manchester, Theorem 4.10, Sections 7.2, 7.6.2 and 9.1. The rest was not read.
