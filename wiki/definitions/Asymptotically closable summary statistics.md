---
type: definition
kind: property
summary: "A fixed number of functions of the parameters whose drift and noise under SGD become functions of themselves alone as the dimension grows."
axis: [data, objective]
source: "[[benarous2022highdimensional]]"
locator: "Definitions 2.1 and 2.2, Theorem 2.3"
uses: ["[[Stochastic gradient descent (definition)]]", "[[Population risk]]"]
review: draft
---

Let online SGD with a constant learning rate $\eta$ read one fresh example at each step. Its **summary statistics** are a fixed number of smooth functions of the parameters, collected in a vector $u(\theta)$. Examples are the overlap of the weights with a planted direction and the squared norm of the weights. Let $R(\theta)$ be the population risk, let $\Gamma(\theta)$ be the covariance matrix of the gradient on one example, and let $J(\theta)$ be the Jacobian matrix of $u$.

The statistics are **asymptotically closable** for the learning rate $\eta$ when two things hold.

- They are regular enough at this learning rate: their second and third derivatives and the moments of the gradient noise satisfy bounds in terms of $\eta$, uniformly where $u$ stays in a compact set. The source calls this localizable.
- There are locally Lipschitz functions $\Psi$ and $D$ of $u$ alone such that, as the dimension grows, uniformly where $u(\theta)$ stays in a compact set,

$$-\nabla u_j(\theta)^\top \nabla R(\theta) + \frac{\eta}{2}\operatorname{tr}\bigl(\Gamma(\theta)\,\nabla^2 u_j(\theta)\bigr) - \Psi_j(u(\theta)) \to 0, \qquad \eta\, J(\theta)\Gamma(\theta)J(\theta)^\top - D(u(\theta)) \to 0 .$$

The function $\Psi$ is the **effective drift** and $D$ is the **effective diffusion**. The solution of the equation $\mathrm{d}u = \Psi(u)\,\mathrm{d}t + D(u)^{1/2}\,\mathrm{d}\mathcal{W}_t$ is the **effective dynamics** of the statistics.

```quote
A family of summary statistics $(\mathbf{u}_{n})$ are asymptotically closable for learning rate $\delta_{n}$ if $(\mathbf{u}_{n},L_{n},P_{n})$ are $\delta_{n}$-localizable with localizing sequence $(E_{K})_{K}$, and furthermore there exist locally Lipschitz functions $\mathbf{h}:\mathbb{R}^{k}\to\mathbb{R}^{k}$ and $\mathbf{\Sigma}:\mathbb{R}^{k}\to\mathbb{R}^{k\times k}$, such that
[...]
In this case we call $\mathbf{h}$ the effective drift, and $\mathbf{\Sigma}$ the effective volatility.
```

> [!notation]
> - $u(\theta)$ — the vector of summary statistics: a fixed number of functions of the parameters. $u_j$ is one of them.
> - $\Gamma(\theta)$ — the covariance matrix of the gradient of the loss on one example.
> - $J(\theta)$ — the Jacobian matrix of the summary statistics.
> - $\Psi$ — the effective drift: the limit of the mean change of the statistics in one unit of training time.
> - $D$ — the effective diffusion: the limit of the covariance of the change of the statistics in one unit of training time.
> - $\mathcal{W}_t$ — a standard Brownian motion with as many coordinates as there are statistics.

## Remarks

- The drift has two parts. The first is the change of the statistics under gradient flow on the population risk. The second comes from the noise of single examples through the curvature of the statistics, and the source calls its limit the corrector. The squared norm of the weights is the standard case: noise in $d$ coordinates adds up to an increase of the norm.
- The property belongs to the statistics, the loss, the distribution of the data and the learning rate together. If it holds for one scale of the learning rate, and the two parts of the drift each have a limit there, then it holds for every smaller scale, without the corrector and without the diffusion ([[benarous2022highdimensional]], Section 2.1).
- The source writes the learning rate as `δ_n`, the statistics as `u_n`, the population loss as `Φ`, the noise covariance as `V`, the drift as `h` and the diffusion as `Σ`. Here `n` is an index that goes to infinity with the dimension and not a sample size.
- [[jagannath2026highdimensional]] extends the condition to algorithms that keep a moving average of the gradient. The drift is then averaged over the stationary law of this average, and there is a further term from its memory (Assumption 2.4 there).
