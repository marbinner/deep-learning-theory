---
type: result
summary: The error of a pointwise evaluation by an Euler scheme and M-path Monte Carlo splits into a time integration error and a Monte Carlo error of order M to the minus one half, at a cost of order the fourth power of the inverse precision.
rigor: proved
kind: theorem
provenance: published
source: "[[billaudfriess2019stochastic]]"
locator: "Section 2.1, Eqs. (5)-(7), discussion after Remark 2.2"
about: ["[[Approximation of solutions of partial differential equations]]"]
review: draft
---

Let $u$ be the solution of the elliptic equation of [[A Feynman-Kac representation writes the solution of an elliptic PDE as an expectation over the paths of a diffusion]] under $(H1)$–$(H4)$ of that note, together with the exterior cone condition $(H5)$ that the source adds before stating the rates. Approximate the diffusion $u^{x}$ of that note by the Euler–Maruyama scheme with step $\Delta t$: with $t_{n} = n\,\Delta t$, the piecewise constant process $\hat{u}^{x,\Delta t}$ that equals $\hat{u}^{x,\Delta t}_{n}$ on $[t_{n}, t_{n+1})$, where

$$\hat{u}^{x,\Delta t}_{n+1} = \hat{u}^{x,\Delta t}_{n} + \Delta t\, a(\hat{u}^{x,\Delta t}_{n}) + g(\hat{u}^{x,\Delta t}_{n})\, \Delta Z_{n}, \qquad \hat{u}^{x,\Delta t}_{0} = x,$$

with $\Delta Z_{n}$ an increment of the $d$-dimensional [[Standard Brownian motion]]. Let $M$ be the number of independent samples of this scheme and $u_{\Delta t,M}(x)$ the empirical mean of the Feynman–Kac functional $F$ over those samples. Then the error splits into two terms,

$$u(x) - u_{\Delta t,M}(x) = \varepsilon_{\Delta t} + \varepsilon_{MC}, \qquad \varepsilon_{\Delta t} = u(x) - \mathbb{E}\big[F(u, \hat{u}^{x,\Delta t})\big],$$

the **time integration error** $\varepsilon_{\Delta t}$ of the scheme and the **Monte Carlo estimation error** $\varepsilon_{MC}$ of the average, and under $(H1)$–$(H5)$: $\varepsilon_{\Delta t}$ converges to zero, at the rate $O(\Delta t^{1/2})$ under differentiability assumptions on the boundary and $O(\Delta t)$ with suitable boundary corrections; $\varepsilon_{MC}$ is a random variable with zero mean whose standard deviation converges as $O(M^{-1/2})$; the computational cost of one pointwise evaluation is $O(M\, \Delta t^{-1})$ in expectation for $\Delta t$ sufficiently small, because the expected exit time of the scheme is bounded uniformly in $\Delta t$ for $\Delta t$ sufficiently small; and the cost of achieving a root-mean-square precision $\varepsilon$ behaves as $O(\varepsilon^{-4})$, or $O(\varepsilon^{-3})$ when the time integration error converges at the corrected rate.

```figure
id: monte-carlo-pde-error-rates
title: Error and cost of one pointwise evaluation of a Feynman-Kac expectation against the number of paths *M*
about: Three of the rates the theorem states, drawn as the straight lines they are on logarithmic axes. The Monte Carlo error of the mean of M paths falls as M^(-1/2). The time integration error of the Euler-Maruyama scheme is drawn at the rate with the boundary corrections, Delta t, with the step tied to the samples by Delta t = c/sqrt(M), which the control c moves. The cost of one pointwise evaluation at precision eps is drawn with the corrections, eps^(-3), with eps taken as the Monte Carlo error, so that it rises as M^(3/2). Without the corrections the statement gives Delta t^(1/2) for the time error and eps^(-4) for the cost; those two lines are not drawn. The exponents are the ones the statement states, the constants are set to one, and nothing is simulated. The paths axis runs from 1 to 100,000.
x: paths *M* | 1 .. 1e5 | log
y: error or cost | 1e-4 .. 1e8 | log
control: c | step scale, Delta t = *c*/sqrt(*M*) | 0.05 .. 5 step 0.05 | 0.5
series: Monte Carlo error | x^(-0.5)
series: time error, corrected rate | c / sqrt(x)
series: cost with boundary corrections, eps = *M*^(-1/2) | x^(1.5) | grey
```

> [!notation]
> - $\hat{u}^{x,\Delta t}$ — the Euler–Maruyama approximation of the diffusion $u^{x}$: a piecewise constant process whose steps are the drift and diffusion coefficient at the current point times the step $\Delta t$ and an increment $\Delta Z_{n}$ of the Brownian motion; the source writes `X^{x,\Delta t}`.
> - $\Delta$ — the step of the Euler–Maruyama scheme and the increments of the Brownian motion, as in $\Delta t$ and $\Delta Z_{n}$; the source writes `\Delta W_{n}` for the increment.
> - $M$ — the number of independent samples of the scheme whose Feynman–Kac functional is averaged.
> - $\varepsilon$ — the errors and the precision of the pointwise evaluation: the time integration error $\varepsilon_{\Delta t}$ (the difference between the solution and the expectation of the functional of the approximated diffusion), the Monte Carlo estimation error $\varepsilon_{MC}$ (the difference between that expectation and its empirical mean over the $M$ samples, a random variable with zero mean), and the root mean squared error $\varepsilon$ asked of the evaluation.
> - $C$ — a constant bounding the expected exit time $\mathbb{E}[\tau^{x,\Delta t}]$ uniformly in $\Delta t$ for small $\Delta t$.
> - $\tau$ — the first exit time of the domain, for the diffusion $u^{x}$ and for the approximated diffusion $u^{x,\Delta t}$.
> - $u$ — the solution of the elliptic equation of [[A Feynman-Kac representation writes the solution of an elliptic PDE as an expectation over the paths of a diffusion]], the function the scheme estimates; the same meaning as in that note, not the state process of [[Ito diffusion]].
> - $a$ — the drift of the diffusion the elliptic equation is associated with; the same meaning as in [[A Feynman-Kac representation writes the solution of an elliptic PDE as an expectation over the paths of a diffusion]], not the drift of [[Ito diffusion]].
> - $g$ — the diffusion coefficient of the same diffusion; the same meaning as in [[A Feynman-Kac representation writes the solution of an elliptic PDE as an expectation over the paths of a diffusion]], not the diffusion coefficient of [[Ito diffusion]].

```quote
Under assumptions $(H{1})$-$(H{5})$, it can be proven [15, §4.1] that the time integration error $\varepsilon_{\Delta t}$ converges to zero. [...] The estimation error $\varepsilon_{MC}$ is a random variable with zero mean and standard deviation converging as $O(M^{-1/2})$. [...] so that the computational complexity for achieving a precision $\epsilon$ (root mean squared error) behaves as $O(\epsilon^{-4})$. [...] The convergence with $\Delta t$ can be improved to $O(\Delta t)$ by suitable boundary corrections [16], therefore yielding a convergence in $O(\epsilon^{-3}).$
```

## Proof

The source states the decomposition and the rates in the paragraph after Eq. (7) and in the footnote on the complexity, and points to [15, §4.1] for the convergence of $\varepsilon_{\Delta t}$ and to [15, Theorem 4.2] for the bound on the expected exit time; the standard deviation of the empirical mean of $M$ independent samples is the standard $O(M^{-1/2})$ of the law of large numbers, and the cost follows from the number of scheme steps per path times the number of paths.

## Remarks

- The source writes the approximated process `X^{x,\Delta t}`, the Brownian increment `\Delta W_{n}` and the precision `\epsilon`; here the process is $\hat{u}^{x,\Delta t}$, because $X$ is the matrix of training inputs throughout the wiki, the increment is $\Delta Z_{n}$, because $W$ is reserved, and the precision is $\varepsilon$, the wiki's spelling of the same letter.
- The rates are the source's: the $O(\Delta t^{1/2})$ rate needs differentiability assumptions on the boundary that $(H1)$–$(H5)$ do not give, and the $O(\Delta t)$ rate needs the boundary corrections of [16]; the statement above keeps all three, as the source states them.
- The bound on the expected exit time, $\sup_{x} \mathbb{E}[\tau^{x,\Delta t}] \le C$ with $C$ independent of $\Delta t$ for small $\Delta t$, is quoted from the proof of [15, Theorem 4.2] and is what makes the cost per path $O(\Delta t^{-1})$ rather than longer.
- The statement is about one pointwise evaluation of the solution. The sequential control variates algorithm of [14, 15], which the source recalls in its Section 2.2, improves the performance of the Monte-Carlo estimation; the source's own contribution is the combination of that algorithm with adaptive sparse interpolation. This note states only the decomposition and the rates it improves on.