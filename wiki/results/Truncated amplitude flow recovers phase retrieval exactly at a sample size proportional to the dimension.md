---
type: result
summary: On the phase retrieval problem with Gaussian inputs and a number of measurements on the order of the dimension, truncated amplitude flow recovers the signal exactly, up to its sign, with a rate that does not depend on the dimension.
rigor: proved
kind: theorem
provenance: published
source: "[[wang2021taf]]"
locator: "Theorem 1, Eqs. (24)–(25)"
assumes: ["[[Phase retrieval (definition)]]", "[[Gaussian design for phase retrieval]]", "[[Amplitude-based loss in phase retrieval]]", "[[Fixed signal, no prior in phase retrieval]]", "[[Sample size proportional to the dimension in phase retrieval]]", "[[Orthogonality-promoting initialization in phase retrieval]]", "[[Exact recovery of a signal]]"]
independent-of: [architecture]
shows: ["[[Exact recovery of a signal]]"]
about: ["[[Phase retrieval]]"]
models: ["[[Phase retrieval]]"]
review: draft
---

Let the labels follow a [[Phase retrieval (definition)|phase retrieval]] model with no noise, $y_i = (x_i^\top \theta^\star)^2$, and the inputs of [[Gaussian design for phase retrieval]], $x_i \sim \mathcal{N}(0, I_d)$, and let the signal $\theta^\star \in \mathbb{R}^d$ be any fixed non-zero vector, not drawn from a prior. Let the number of measurements be proportional to the dimension, $n \ge \varrho\, d$ for a numerical constant $\varrho > 0$, and $d$ large enough. Run truncated amplitude flow from the initial estimate of [[Orthogonality-promoting initialization in phase retrieval]]. Then, with probability at least $1 - (n+5)\,\mathrm{e}^{-d/2} - \mathrm{e}^{-c_1 n} - 1/n^2$ for a universal constant $c_1 > 0$, the initialization satisfies

$$\lVert \theta_0 - \theta^\star \rVert \le \rho_0\, \lVert \theta^\star \rVert$$

with $\rho_0 = 1/10$, or any sufficiently small positive constant, and with a step size at most $\eta_0$ and a truncation level $\gamma \ge 1/2$ the iterates $\theta_t$ of the algorithm satisfy

$$\lVert \theta_t - \theta^\star \rVert \le \rho_0\,(1-\nu)^t\, \lVert \theta^\star \rVert, \qquad t = 0, 1, 2, \ldots$$

for some $0 < \nu < 1$: the iterates [[Exact recovery of a signal|exactly recover]] the signal, up to its sign, at a rate that does not depend on the dimension. The bound of the theorem is stated for the distance to the signal itself; the source reads it as a distance to the solution set, the minimum over the two signs, which is what exact recovery is defined up to.

> [!notation]
> - $\rho_0$ — the relative accuracy of the initialization and of every iterate: a sufficiently small positive constant, $\rho_0 = 1/10$ by default.
> - $\nu$ — the geometric contraction rate of the iterates, in $(0, 1)$; the source's analysis gives it as a constant that does not depend on the dimension.
> - $\eta_0$ — the upper bound on the step size of the truncated gradient iterations; the source's default step size satisfies it.
> - $\gamma$ — the truncation level of the index set: the source's default is $0.7$.
> - $\varrho$ — the numerical constant of the sample size: the number of measurements is at least $\varrho$ times the dimension.
> - $c_1$ — a universal constant of the failure probability, not the $\varrho$ of the sample size.

```quote
Let $\bm{x}\in\mathbb{R}^{n}$ be an arbitrary signal vector, and consider (noise-free) measurements $\psi_{i}=|\bm{a}_{i}^{\mathcal{T}}\bm{x}|$, in which $\bm{a}_{i}\mathrel{\overset{i.i.d.}{\scalebox{1.5}[1]{\(\sim\)}}}\mathcal{N}(\bm{0},\bm{I}_{n})$, $1\leq i\leq m$. Then with probability at least $1-(m+5){\rm e}^{-n/2}-{\rm e}^{-c_{0}m}-1/n^{2}$ for some universal constant $c_{0}>0$, the initialization $\bm{z}_{0}$ returned by the orthogonality-promoting method in Algorithm 1 satisfies

$${\rm dist}(\bm{z}_{0},\bm{x})\leq\rho\left\|\bm{x}\right\|\vskip 0.0pt$$ (24)

with $\rho={1}/{10}$ (or any sufficiently small positive constant), provided that $m\geq c_{1}|\accentset{{\cc@style\underline{\mskip 9.5mu}}}{\mathcal{I}}_{0}|\geq c_{2}n$ for some numerical constants $c_{1},\,c_{2}>0$, and sufficiently large $n$. Furthermore, choosing a constant step size $\mu\leq\mu_{0}$ along with a truncation level $\gamma\geq 1/2$, and starting from any initial guess $\bm{z}_{0}$ satisfying (24), successive estimates of the TAF solver (tabulated in Algorithm 1) obey

$${\rm dist}\left(\bm{z}_{t},\bm{x}\right)\leq\rho\left(1-\nu\right)^{t}\left\|\bm{x}\right\|,\quad t=0,\,1,\,2,\,\ldots\vskip 0.0pt$$ (25)

for some $0<\nu<1$, which holds with probability exceeding $1-(m+5){\rm e}^{-n/2}-8{\rm e}^{-c_{0}m}-1/n^{2}$.
```

## Proof

In the source, Section V and Appendix A: the initialization bound is Proposition 1, which bounds the sum of the squared normalized inner products of the signal with the kept inputs and then applies a concentration result to the leading eigenvector; the contraction is Proposition 2, a local error contraction that holds inside the ball of radius $\rho_0 \lVert \theta^\star \rVert$, and the truncation rule is shown in Lemmas 5 and 6 to mis-reject and to miss the corrupted gradient components with a probability that is exponentially small.

## Remarks

- The source writes the signal `x`, the inputs `a_i`, the estimate `z_t`, the dimension `n` and the number of measurements `m`, and takes the distance `dist(z, x)` to be the minimum over the two signs for a real signal; this note writes them $\theta^\star$, $x_i$, $\theta_t$, $d$ and $n$, with the dimension and the number of measurements of the wiki, and states the bound for the distance to the signal, which is what the source's own bound reads as once the sign adaptation is dropped.
- The signal is arbitrary and fixed: the theorem is not a statement about a prior over signals, and unlike the two thresholds of [[Phase retrieval below one half measurement per dimension is information-theoretically impossible]] it is not a statement about the limit in which the dimension grows. It says that for one signal and enough measurements the algorithm converges, at a rate that does not depend on the dimension.
- The two thresholds of that page are about weak recovery in the limit of vanishing noise, with a signal uniform on the sphere; this result is about exact recovery for a fixed signal without noise, above a sample size proportional to the dimension. The two are not about the same quantity, and neither implies the other: one says what no estimator can do below half a measurement per dimension, and the other says what one algorithm does above a constant number of measurements per dimension.
- The truncation rule of Eq. (11) of the source is written with the true amplitudes $\psi_i$ in its index set, which are the data of the noiseless problem; the algorithm as run uses the observed amplitudes. The source states the noisy case as a bound whose proof it says is adapted from those of Theorem 1 and of another paper, without a theorem number of its own (Eq. (26)).
- The result is about a deterministic algorithm on one problem, with a constant step size and a fixed truncation level; it says nothing about stochastic gradient descent on a network, which is what [[Heavy ball momentum enters the benign region of phase retrieval faster than gradient descent]] is about, inside a benign region that its own sample size condition, $n \gtrsim d \log d$, makes strongly convex.

## Regime

The source states the theorem for one dimension large enough, not for a limit in which the dimension grows: the probability bound holds for a $d$ large enough and a number of measurements proportional to it, and no limit is taken. The regime of the statement is therefore that of a fixed, finite problem whose dimension is large, which [[Sample size proportional to the dimension in phase retrieval]] states and which [[Sample size above the dimension in phase retrieval]] states for the heavy ball result of this page; the two thresholds of the page state neither, being limits in which the number of measurements and the dimension grow together with their ratio fixed.
