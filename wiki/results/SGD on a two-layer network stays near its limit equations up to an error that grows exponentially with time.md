---
type: result
summary: "For one-pass SGD on a two-layer network, the overlaps differ from the solution of the limit equations by at most the square root of the learning rate over width times dimension, times an exponential of the training time."
rigor: proved
kind: theorem
provenance: published
source: "[[arnaboldi2023highdimensional]]"
locator: "Theorem 3.1, Section 3.1, quoted there from [[veiga2022phase]], Theorem 3.1"
assumes: ["[[Gaussian inputs with the covariance scaled by the input dimension]]", "[[Two-layer teacher with a bounded activation and Gaussian label noise]]", "[[Average of units with a bounded activation that has two bounded derivatives]]", "[[Weight vectors of bounded length along the run of a two-layer network]]", "[[Squared loss]]", "[[One-pass SGD]]"]
independent-of: [initialization, regime]
quantity: ["[[Order parameters of a teacher-student model]]"]
frameworks: ["[[High-dimensional asymptotics]]"]
models: ["[[Two-layer network]]", "[[Teacher-student setup]]"]
about: ["[[Effective dynamics of summary statistics]]", "[[Online learning dynamics in teacher-student models]]", "[[Mean-field limit]]"]
review: draft
---

Train a two-layer network of width $m$ on the labels of a [[Two-layer teacher with a bounded activation and Gaussian label noise|two-layer teacher]] by [[One-pass SGD|one-pass SGD]] on half the squared error, with inputs $x \sim \mathcal{N}(0, I_d/d)$. Let $U_k$ be the matrix of all overlaps after $k$ steps: $w_j^\top w_{j'}/d$ between two units of the network, $w_j^\top w_i^\star/d$ between a unit and a teacher unit $i$, and the fixed overlaps of the teacher. The risk is a function of $U_k$.

One step moves the training time by $\eta/(md)$, so that $t = k \eta/(md)$ after $k$ steps. Let $\bar U(t)$ be the solution of the limit equations from the same start. These are the equations of gradient flow for the overlaps, plus $\eta/m$ times a term that comes from the noise of single examples. Suppose that $\eta/m$ is bounded, and that [[Weight vectors of bounded length along the run of a two-layer network|the weight vectors stay bounded during the run]]. Then there is a constant $C > 0$ such that for every number of steps $k$

$$\lVert U_k - \bar U(t) \rVert_{\infty} \le \mathrm{e}^{C t} \sqrt{\frac{\eta}{m d}}, \qquad t = \frac{k \eta}{m d},$$

where the norm is the largest absolute entry.

- **No limit is taken.** The error is small as soon as $\eta/(md)$ is small. A small learning rate, a high dimension and a large width each do this.
- **The bound is of use for a time that is logarithmic only.** Its right-hand side reaches one at $t = \frac{1}{2C} \log(md/\eta)$. For a learning rate of the order of the width this is a time of order $\log d$, or of order $d \log d$ steps. Later the bound says nothing.

```quote
Then there exists a constant $C>0$ such that for any $\nu\geq 0$, [...] In particular, when $\gamma/p\ll 1$, equations (SS-ODE) reduce to the following simpler ones: [...] Indeed, Thm. 3.1 is non-asymptotic in $(d,p,\gamma)$, and can thus be applied in any setting where $\nicefrac{{\gamma}}{{pd}}\ll 1$.
```

```figure
id: sgd-limit-equations-error-bound
title: Bound on the distance between SGD and its limit equations against training time
about: The right-hand side of the theorem, exp(C t) · sqrt(η/(m d)), against the training time in units of 1/C, for a ratio m d/η that the reader sets. Overlaps are of order one, so a bound above one says nothing. The vertical line is the time ln(m d/η)/2 at which the bound reaches one. The curve is the bound and not a measured error. Drawn for times from 0 to 16.
x: training time, in units of 1/*C* | 0 .. 16
y: bound on the error | 0.00001 .. 10 | log
control: q | *m d*/*η*, as a power of ten | 2 .. 12 step 1 | 6
let: r = 10^q
series: bound | exp(x) / sqrt(r)
rule: y = 1 | size of the overlaps
rule: x = ln(r) / 2 | the bound reaches one
```

> [!notation]
> - $U_k$ — the matrix of the overlaps after $k$ steps. $\bar U(t)$ is the solution of the limit equations at time $t$.
> - $C$ — a constant that does not depend on the time, the dimension, the width or the learning rate.

## Proof

The source quotes the theorem from [[veiga2022phase]] and does not prove it again. The proof there writes one step of the overlaps as a step of the limit equations plus a term of mean zero. The terms of mean zero add up like a random walk, which gives the square root. The differences between the two paths can grow at the rate of the Lipschitz constant of the equations, which gives the exponential.

## Remarks

- **The theorem in its first form is a little weaker.** In [[veiga2022phase]] the bound is on the expectation of the distance, for a time horizon that is fixed beforehand, and it has an additional factor $\log m$. It assumes that the right-hand side of the equations is Lipschitz.
- **Why the logarithm matters.** Take a random start, where the overlaps with the teacher are of order $1/\sqrt d$, and a target of information exponent two. SGD then needs [[Online SGD recovers a rank-one parameter at a sample size set by the information exponent|of the order of $d \log d$ steps or more]] to find the direction. The bound still covers a small constant times $\log d$ in $t$. Whether it reaches the time of escape depends on the constant $C$, which the source does not compute. For larger information exponents the time to escape is a power of $d$, and the bound does not reach it.
- **Neighbouring theorems.** [[The learning dynamics of a finite-width student follow closed ODEs in the large input dimension]] has the same rate $1/\sqrt d$ for a fixed width and a fixed horizon, with a constant that depends on the horizon in a way that is not given. The bound of [[SGD converges to the distributional dynamics of a two-layer network]] for wide networks has the same exponential.
- **Bounds that hold for all time** need more than smooth equations. [[A finite two-layer network stays close to its mean-field limit at all times when the loss of the limit decays fast enough]] is one, for gradient flow and a large width.
- The equations contain neither the dimension nor any other size, apart from the factor $\eta/m$. The dimension enters through the start (Section 3.2).
- The source writes the learning rate as `\gamma`, the width as `p`, the overlap matrix as `\Omega` and the step as `\nu`.
