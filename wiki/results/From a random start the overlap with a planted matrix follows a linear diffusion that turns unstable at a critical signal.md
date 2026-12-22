---
type: result
summary: "From a random start the overlap times the square root of the dimension follows a linear diffusion that returns to zero below signal strength one and grows above it."
rigor: proved
kind: proposition
provenance: published
source: "[[benarous2022highdimensional]]"
locator: "Proposition 3.4, Section 3.3"
assumes: ["[[A fresh noisy copy of the planted tensor at every step]]", "[[One-pass SGD]]", "[[Learning rate of order one over the input dimension]]", "[[A number of online steps of order one over the learning rate]]", "[[Squared loss]]"]
proof-uses: ["[[Closed summary statistics of online SGD converge to a stochastic differential equation]]"]
models: ["[[Tensor PCA]]"]
about: ["[[Effective dynamics of summary statistics]]", "[[Computational cost of weak recovery]]"]
quantity: ["[[Order parameter]]"]
review: draft
---

Take online SGD on $\lVert M_t - \theta^{\otimes k} \rVert^2$ with $\eta = 1/d$ and a random start $\theta_0 \sim \mathcal{N}(0, I_d/d)$. Let $\xi = \sqrt d\, \theta^\top v^\star$ be the overlap on the scale of a random start, and let $r$ be the squared norm of the part of $\theta$ that is orthogonal to $v^\star$. On bounded intervals of the time $t = \eta \times$ steps, $(\xi, r)$ converges in law to the solution of

$$\mathrm{d}\xi = 2\xi\bigl(2\beta\,\mathbf{1}_{k=2} - k r^{k-1}\bigr)\mathrm{d}t + 2\bigl(k r^{k-1}\bigr)^{1/2}\mathrm{d}\mathcal{W}_t, \qquad \mathrm{d}r = -4k r^{k-1}(r-1)\,\mathrm{d}t ,$$

with $\xi$ standard Gaussian and $r = 1$ at time zero. For a matrix, $k = 2$, this is

$$\mathrm{d}\xi = 4(\beta-1)\,\xi\,\mathrm{d}t + 2\sqrt2\,\mathrm{d}\mathcal{W}_t .$$

The overlap is pulled back to zero if $\beta < 1$ and pushed away from it if $\beta > 1$. For $k \ge 3$ and a fixed $\beta$ it is always pulled back.

```quote
This is an OU process which is mean-reverting when $\lambda<1$ and mean-repellent when $\lambda>1$.
[...]
Accordingly, when $\lambda$ is kept finite in $n$, the expression for $\tilde{m}$ in (3.2) is always a mean-reverting OU-type process.
```

> [!notation]
> - $\xi$ — the overlap of the weights with the planted vector, multiplied by the square root of the dimension.
> - $r$ — the squared norm of the part of the weights that is orthogonal to the planted vector.
> - $\mathcal{W}_t$ — a standard Brownian motion.

## Proof

Section 7.3 of the source: the general theorem, applied to the statistics $\xi$ and $r$.

## Remarks

- **What is not proved.** The limit covers $T d$ steps, in which $\xi$ stays of order one and the overlap itself of order $1/\sqrt d$. The source expects that for $\beta > 1$ SGD reaches an overlap of order one in $O(d \log d)$ steps, and says that one could show this by joining limits on many scales. It does not prove it. Original work of this wiki does, with the law of the time: [[Online SGD finds a planted matrix along a logistic curve after a random delay with an explicit law]].
- For matrices the source calls the change at $\beta = 1$ a dynamical analogue of the transition of the top eigenvector that is known for a planted matrix (Section 3.3). The value one belongs to $c_\eta = 1$. By the equations for a general constant, the change is at $\beta = c_\eta$.
- For $k \ge 3$ the source also lets $\beta$ grow like $d^{(k-2)/2}$ and reports a transition (Section 3.4). The equation displayed there has a signal term that is linear in $\xi$. The calculation in Section 7.3 gives a term of power $k-1$ in $\xi$, and the two agree only for $k = 2$. This note therefore leaves that case out.
