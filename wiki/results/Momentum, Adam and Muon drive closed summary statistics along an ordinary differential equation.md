---
type: result
summary: "For online algorithms that average gradient features, such as momentum, Adam and Muon, closable statistics converge to an ordinary differential equation over a number of steps of order one over the learning rate."
rigor: proved
kind: theorem
provenance: published
source: "[[jagannath2026highdimensional]]"
locator: "Theorem 2.6; Assumptions 2.2 to 2.5"
assumes: ["[[Online batches from the data distribution]]", "[[A number of online steps of order one over the learning rate]]"]
uses: ["[[Moving-average online algorithm]]", "[[Asymptotically closable summary statistics]]"]
frameworks: ["[[High-dimensional asymptotics]]"]
about: ["[[Effective dynamics of summary statistics]]"]
review: draft
---

Train by a [[Moving-average online algorithm]] with one fresh example at each step and a learning rate of at most order one over the number of parameters. Let $u$ be a fixed number of statistics of the parameters. Suppose that:

- the statistics and the loss have the bounded derivatives and moments that the source asks for on a set of parameters, and the run stays in this set up to time $T$ with probability tending to one;
- the mean change of $u$, averaged over the stationary law of the moving average at fixed parameters, together with the corrections of order $\eta$ from the curvature of $u$ and from the memory of the average, converges to a locally Lipschitz function $\Psi(u)$.

If the law of $u(\theta_0)$ converges, the path of $u$ in the time $t = \eta \times$ steps converges in law on $[0, T]$, for each fixed $T$, to the solution of

$$\frac{\mathrm{d}u}{\mathrm{d}t} = \Psi(u) .$$

```quote
Suppose Assumptions 2.2–2.5 hold for open sets $A_{n}$ and learning rates $\delta_{n}$, and $\boldsymbol{u}_{n}(\theta_{0})\Rightarrow\nu$. Fix $T>0$. If $(\rho,\psi,B)$ is an adaptive, momentum-based SGD algorithm in the sense of Definition 2.1, the interpolated process $\boldsymbol{u}_{n}$ converges weakly to $\boldsymbol{u}$ in $C([0,T];\mathbb{R}^{k})$, where $\boldsymbol{u}$ is the solution of,
```

> [!notation]
> - $u$ — the vector of summary statistics: a fixed number of functions of the parameters.
> - $\Psi$ — the effective drift: the limit of the mean change of the statistics in one unit of training time, with the moving average in its stationary law.

## Proof

Sections 4 to 7 of the source. The moving average forgets its past in a bounded number of steps, while the parameters move by order one only in order $d$ steps. The state is therefore close to its stationary law at the current parameters. The correction from the correlations between nearby steps is computed by solving a Poisson equation for this fast process.

## Remarks

- **How long it covers.** $T/\eta$ steps and as many fresh examples. This is $O(d)$ if the learning rate is of order $1/d$ and the number of parameters of order $d$. The source gives no rate and no limit for longer times.
- **What it adds.** For plain online SGD this is the case without diffusion of [[Closed summary statistics of online SGD converge to a stochastic differential equation]]. The memory of momentum enters the limit through one extra term, which is of the same order as the noise correction of plain SGD.
- **Which form of the algorithms.** Adam is taken without bias correction and with a fixed positive constant under the square root. Muon acts on a matrix with a fixed number of columns, either with the exact inverse square root of a regularized Gram matrix or with a fixed number of Newton-Schulz steps. The decay rates do not depend on the dimension.
- Only Adam needs the set in the first condition to be smaller than the whole space: no coordinate of the weights may be much larger than the others ([[Weights, teachers and class means spread over the coordinates]]).
