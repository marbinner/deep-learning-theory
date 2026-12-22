---
type: result
summary: "The limit equations of online SGD for losses of finitely many projections are the same for all noise with independent coordinates of mean zero and variance one, if start and means are spread over the coordinates."
rigor: proved
kind: theorem
provenance: published
source: "[[gheissari2025universality]]"
locator: "Theorem 1.3"
assumes: ["[[Class means plus independent noise coordinates with many moments]]", "[[Smooth loss of a fixed number of input projections]]", "[[Weights, teachers and class means spread over the coordinates]]", "[[One-pass SGD]]", "[[Learning rate of order one over the input dimension]]", "[[A number of online steps of order one over the learning rate]]"]
uses: ["[[Asymptotically closable summary statistics]]"]
frameworks: ["[[Gaussian equivalence]]", "[[High-dimensional asymptotics]]"]
models: ["[[Two-layer network]]", "[[Multi-index models]]", "[[Single-index models]]", "[[Gaussian mixture classification]]"]
about: ["[[Effective dynamics of summary statistics]]"]
quantity: ["[[Order parameters of a teacher-student model]]"]
review: draft
---

Train by online SGD with $\eta d \to c_\eta \ge 0$ on a loss of finitely many projections of the input. Let $u$ collect the inner products of the weight vectors with each other, with the class means and with the teacher vectors, together with the remaining trained scalars. Suppose that every coordinate of the initial weights, of the teachers and of the class means is at most $d^{-1/2+\zeta}$ for some $\zeta < 1/8$, and that $u$ converges at the start.

Then the path of $u$, in the time $t = \eta \times$ steps, converges in law to the solution of an ordinary differential equation

$$\frac{\mathrm{d}u}{\mathrm{d}t} = \Psi(u) ,$$

on every bounded time interval on which the solution exists. The function $\Psi$ is the one for Gaussian noise. It does not depend on the distribution of the noise coordinates.

```quote
Let $\Theta_{\ell}=(\bm{\theta}_{\ell},w_{\ell})$ be SGD initialized from $\Theta_{0}\in{\mathscr{D}}_{\zeta}$ with step-size $\delta$ such that $d\delta\to c_{\textsc{lr}}$.
[...]
Here $\mathbf{h}$ is as in (2.2) and does not depend on $\nu$.
```

> [!notation]
> - $u$ — the vector of summary statistics: inner products of weights, teachers and class means, and the remaining trained scalars.
> - $\Psi$ — the effective drift of the summary statistics.

## Proof

Sections 2 to 5 of the source. For Gaussian noise the closed equation follows from [[Closed summary statistics of online SGD converge to a stochastic differential equation]]. For other noise, the source shows by a Grönwall argument that the weights stay spread over the coordinates for order $d$ steps. The projections are then nearly Gaussian by a quantitative central limit theorem, so the drift is nearly the Gaussian one.

## Remarks

- **How long it covers.** $O(d)$ steps. [[Projections of non-Gaussian inputs stay close to Gaussian ones along online SGD up to order d log d steps]] goes a little further, without an equation.
- **The spread is needed.** [[A start on a coordinate axis makes the limit of online SGD depend on the fourth moment of the inputs]] is the counterexample.
- **Only the limit of order one is universal.** The fluctuations of size $1/\sqrt d$ are not: see [[Fluctuations of online SGD around an uninformative point depend on the third moment of the inputs]].
- For learning rates of smaller order than $1/d$ the limit is also the same for all noise distributions, even though the population risk itself is not (Section 1.2.4).
- The noise coordinates must be independent. The source uses this in an essential way and calls it an important question to relax this (Section 1.4). Original work of this wiki does so for [[Online SGD on sign-symmetric inputs with dependent coordinates keeps its overlaps near the solution of a closed equation|inputs whose law does not change under flips of signs and whose squared coordinates have contrasts of bounded variance]], for losses with a bounded gradient in the projections.
