---
type: result
summary: "If a fixed number of statistics of the weights is asymptotically closable, their path under online SGD converges in law to the solution of one autonomous stochastic differential equation."
rigor: proved
kind: theorem
provenance: published
source: "[[benarous2022highdimensional]]"
locator: "Theorem 2.3; Section 2.1"
assumes: ["[[One-pass SGD]]", "[[A number of online steps of order one over the learning rate]]"]
uses: ["[[Asymptotically closable summary statistics]]"]
frameworks: ["[[High-dimensional asymptotics]]"]
about: ["[[Effective dynamics of summary statistics]]"]
review: draft
---

Run online SGD with a constant learning rate $\eta$ and one fresh example at each step. Let $u$ be a fixed number of statistics of the parameters that are [[Asymptotically closable summary statistics|asymptotically closable]] at this learning rate, with effective drift $\Psi$ and effective diffusion $D$. Suppose that the law of $u(\theta_0)$ converges as the dimension grows. Count time in units of $1/\eta$ steps and join the values $u(\theta_{\lfloor t/\eta \rfloor})$ by straight lines.

Then this random path converges in law, on every bounded interval $[0, T]$, to the solution of

$$\mathrm{d}u = \Psi(u)\,\mathrm{d}t + D(u)^{1/2}\,\mathrm{d}\mathcal{W}_t$$

that starts from the limit law of $u(\theta_0)$.

```quote
Suppose that $\mathbf{u}_{n}$ are asymptotically closable with learning rate $\delta_{n}$, effective drift $\mathbf{h}$, and effective volatility $\mathbf{\Sigma}$, and that the pushforward of the initial data has $(\mathbf{u}_{n})_{*}\mu_{n}\to\nu$ weakly for some $\nu\in\mathscr{M}_{1}(\mathbb{R}^{k})$. Then $(\mathbf{u}_{n}(t))_{t}\to(\mathbf{u}_{t})_{t}$ weakly as $n\to\infty$, where $\mathbf{u}_{t}$ solves
```

## Proof

Section 6 of the source. The increments of $u$ over one step are expanded to second order. Their conditional mean gives the drift and their conditional covariance gives the diffusion. The bounds in the definition of closable statistics make the path tight, and every limit point solves the martingale problem of the equation, whose solution is unique because the coefficients are locally Lipschitz.

## Remarks

- **How long it covers.** $T/\eta$ steps for every fixed $T$. With a learning rate of order $1/d$ this is $O(d)$ steps and $O(d)$ examples. The source gives no rate of convergence.
- **At most one critical scale.** Suppose that the two parts of the drift, from the population gradient and from the noise, each have a limit. Then there is at most one order of the learning rate at which the noise of single examples adds to the drift or gives a diffusion. For every smaller order the limit is gradient flow on the population risk, written in the statistics (Section 2.1). For the examples of the source the critical order is $1/d$.
- **Two kinds of limit.** For statistics of order one, such as the overlap and the norm, $D = 0$ in the source's examples, and the limit is an ordinary differential equation. The source calls this ballistic. Near a fixed point, statistics that are multiplied by $\sqrt d$ have a limit with $D \ne 0$, which the source calls diffusive.
- The theorem is conditional: that a given problem has closable statistics is checked case by case. The source does so for matrix and tensor PCA and for two-layer networks on two Gaussian mixtures.
