---
type: result
summary: "For one-pass SGD on a two-layer network, the expected distance of the overlaps from their limit equations is at most the square root of the learning rate over width times dimension, times the log of the width and an exponential of time."
rigor: proved
kind: theorem
provenance: published
source: "[[veiga2022phase]]"
locator: "Theorem 3.1, Section 3; Appendix A; restated in [[arnaboldi2023highdimensional]], Theorem 3.1"
assumes: ["[[Gaussian inputs with the covariance scaled by the input dimension]]", "[[Two-layer teacher that averages units with the activation of its student]]", "[[Average of Lipschitz units whose equations for the overlaps are Lipschitz]]", "[[Squared loss]]", "[[One-pass SGD]]"]
independent-of: [initialization, regime]
quantity: ["[[Order parameters of a teacher-student model]]"]
frameworks: ["[[High-dimensional asymptotics]]"]
models: ["[[Two-layer network]]", "[[Teacher-student setup]]"]
about: ["[[Effective dynamics of summary statistics]]", "[[Online learning dynamics in teacher-student models]]", "[[Mean-field limit]]"]
review: draft
---

Train a [[Average of Lipschitz units whose equations for the overlaps are Lipschitz|two-layer network of width $m$]] on the labels of a [[Two-layer teacher that averages units with the activation of its student|two-layer teacher]] by [[One-pass SGD|one-pass SGD]] on half the squared error, with inputs $x \sim \mathcal{N}(0, I_d/d)$. Let $U_k$ be the matrix of all overlaps after $k$ steps: $w_j^\top w_{j'}/d$ between two units of the network, $w_j^\top w_i^\star/d$ between a unit and a teacher unit $i$, and the fixed overlaps of the teacher. The risk is a function of $U_k$.

One step moves the training time by $\eta/(md)$, so that the time after $k$ steps is $k \eta/(md)$. Let $\bar U(t)$ be the solution of the limit equations from the same start. These are the equations of gradient flow for the overlaps, plus $\eta/m$ times a term that comes from the noise of single examples. Suppose that $\eta/m$ is at most a constant. Then there is a constant $C > 0$ such that for every time horizon $T$ and every number of steps $k$ up to it

$$\mathbb{E}\, \Bigl\lVert U_k - \bar U\Bigl(\frac{k \eta}{m d}\Bigr) \Bigr\rVert_{\infty} \le \mathrm{e}^{C T} \log(m) \sqrt{\frac{\eta}{m d}}, \qquad \frac{k \eta}{m d} \le T,$$

where the norm is the largest absolute entry. According to the source, the constant depends on the bound on $\eta/m$ and on the two Lipschitz constants.

- **No limit is taken.** The error is small as soon as $\eta/(md)$ is small. A small learning rate, a high dimension and a large width each do this.
- **The bound is of use for a time that is logarithmic only.** Without the factor $\log m$, its right-hand side reaches one at $T = \frac{1}{2C} \log(md/\eta)$. For a learning rate of the order of the width this is a time of order $\log d$, or of order $d \log d$ steps. Later the bound says nothing.

```quote
Then, there exists a constant $C>0$ (depending on $c,L,L^{\prime}$) such that for any $0\leq\nu\leq\lfloor\tau/\delta t\rfloor$, the following inequality holds:
```

```figure
id: sgd-limit-equations-error-bound
title: Bound on the distance between SGD and its limit equations against training time
about: The right-hand side of the theorem without its factor log m, exp(C T) · sqrt(η/(m d)), against the training time in units of 1/C, for a ratio m d/η that the reader sets. Overlaps are of order one, so a bound above one says nothing. The vertical line is the time ln(m d/η)/2 at which the bound reaches one. The curve is the bound and not a measured error. Drawn for times from 0 to 16.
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
> - $T$ — the time horizon, in units of $md/\eta$ steps.
> - $C$ — a constant that does not depend on the time, the dimension or the width.

## Proof

In the source, Appendix A. One step of the overlaps is one step of the limit equations, plus a term of mean zero and a small remainder. The terms of mean zero add up like a random walk, which gives the square root. The differences between the two paths can grow at the rate of the Lipschitz constant of the equations, which gives the exponential. The proof also shows that the lengths of the weight vectors stay bounded in the mean up to the horizon. The largest of $m$ such lengths brings in the factor $\log m$.

## Remarks

- **A stronger form is printed later without a proof.** [[arnaboldi2023highdimensional]] quote the theorem with the bound $\mathrm{e}^{Ct} \sqrt{\eta/(md)}$ at every time $t$, without the expectation and without $\log m$. They assume that the weight vectors stay bounded during the run, and that the activation is bounded with two bounded derivatives. They refer to the source for the proof, and the source proves the form above. A bound for every run cannot hold as it is printed, since a single example with a large input or a large noise can move the overlaps arbitrarily far.
- **What the later paper adds** is the first of the two points above: the bound can be read as a statement on small learning rates and on large widths, and not on high dimension alone.
- **What else the constant contains.** The proof also treats as constants the noise level and the squared lengths, divided by $d$, of the teacher's weight vectors and of the network's at the start. The theorem does not list them.
- **Larger learning rates.** If $\eta/m$ grows with the dimension, one step has to count for a time of $\eta^2/(m^2 d)$. The square root in the bound is then that of this larger step.
- **Why the logarithm matters.** Take a random start, where the overlaps with the teacher are of order $1/\sqrt d$, and a target of information exponent two. SGD then needs [[Online SGD recovers a rank-one parameter at a sample size set by the information exponent|of the order of $d \log d$ steps or more]] to find the direction. At a learning rate of the order of the width, the bound still covers a small constant times $\log d$ units of time. Whether it reaches the time of escape depends on the constant $C$, which the source does not compute. For larger information exponents the time to escape is a power of $d$, and the bound does not reach it.
- **Neighbouring theorems.** [[The learning dynamics of a finite-width student follow closed ODEs in the large input dimension]] has the same rate $1/\sqrt d$ for a fixed width and a fixed horizon, with a constant that depends on the horizon in a way that is not given. The bound of [[SGD converges to the distributional dynamics of a two-layer network]] for wide networks has the same exponential.
- **Bounds that hold for all time** need more than smooth equations. [[A finite two-layer network stays close to its mean-field limit at all times when the loss of the limit decays fast enough]] is one, for gradient flow and a large width.
- The equations contain neither the dimension nor any other size, apart from the factor $\eta/m$. The dimension enters through the start ([[arnaboldi2023highdimensional]], Section 3.2).
- The source writes the learning rate as `\gamma`, the width as `p`, the overlap matrix as `\Omega`, the step as `\nu` and the horizon as `\tau`. It draws the inputs with variance one and divides their projections by $\sqrt d$, which is the same model.
