---
type: definition
kind: procedure
family: optimizer
summary: An adaptive optimizer that estimates the second moment of the gradient from running averages of its row and column sums, so that an n by m weight matrix needs O(n+m) auxiliary storage.
axis: algorithm
source: "[[shazeer2018adafactor]]"
locator: "Section 8, Algorithms 4 and 5"
order: first
adaptive: yes
momentum: none
state-per-parameter: 0
update-geometry: preconditioned
variant-of: "[[Adam]]"
review: draft
---

**Adafactor** is a stochastic optimizer that, like [[Adam]], scales each coordinate of the gradient by the inverse square root of an estimate of its second moment, but keeps that estimate for a weight matrix as running averages of the row sums and of the column sums of the squared gradient and reconstructs the matrix from them, so that the auxiliary storage for an $m_l \times m_{l-1}$ weight matrix is a vector for each side, of $m_l$ and $m_{l-1}$ entries, instead of a matrix of the same size. At step $t$, with $G_t$ the stochastic gradient of the loss with respect to the weight matrix, the two averages and the reconstructed estimate are

$$(r_t)_i = \hat\beta_t (r_{t-1})_i + (1 - \hat\beta_t) \sum_j \left((G_t)_{ij}^2 + \varepsilon_1\right), \qquad (c_t)_j = \hat\beta_t (c_{t-1})_j + (1 - \hat\beta_t) \sum_i \left((G_t)_{ij}^2 + \varepsilon_1\right), \qquad \hat V_t = \frac{r_t c_t^\top}{\sum_i (r_t)_i},$$

where the square acts on each entry, and the parameters take the step

$$U_t = \frac{G_t}{\sqrt{\hat V_t}}, \qquad W_t = W_{t-1} - \alpha_t \, \frac{U_t}{\max\left(1, \operatorname{RMS}(U_t)/\kappa\right)}, \qquad \alpha_t = \max\left(\varepsilon_2, \operatorname{RMS}(W_{t-1})\right) \rho_t,$$

where the division and the square root act on each entry, $\rho_t$ is the relative step size, $\kappa$ is the clipping threshold, and $\hat\beta_t$ is the decay rate of the two averages, which the paper takes to be $1 - t^{-0.8}$ and which is zero at the first step, so that the estimate needs no bias correction. For a weight vector the second moment is not factored and one accumulator of the size of the vector is kept.

> [!notation]
> - $G_t$ — the stochastic gradient of the loss with respect to the weight matrix at step $t$.
> - $r_t$ — the running average of the row sums of the squared gradient.
> - $c_t$ — the running average of the column sums of the squared gradient.
> - $\hat V_t$ — the factored estimate of the second moment of the gradient.
> - $U_t$ — the gradient scaled by the inverse square root of the second-moment estimate.
> - $\alpha_t$ — the absolute step size at step $t$.
> - $\rho_t$ — the relative step size at step $t$.
> - $\hat\beta_t$ — the decay rate of the two running averages at step $t$.
> - $\varepsilon_1$ — the constant added to each squared gradient before the sums are taken.
> - $\varepsilon_2$ — the lower bound on the root-mean-square of the parameters.
> - $\kappa$ — the threshold on the root-mean-square of the unscaled update; the source writes `d`.
> - $\operatorname{RMS}$ — the root-mean-square of the entries of a vector or matrix.

```quote
Instead of defining the optimization algorithm in terms of absolute step sizes $\{\alpha_{t}\}_{t=1}^{T}$, we propose defining the optimization algorithm in terms of relative step sizes $\{\rho_{t}\}_{t=1}^{T}$, which get multiplied by the scale of the parameters. We define the scale of a parameter vector or matrix as the root-mean-square of its components, lower-bounded by a small constant $\epsilon_{2}$. The reason for this lower bound is to allow zero-initialized parameters to escape 0. Combining this with the other proposals in this paper gives the Adafactor algorithm defined in Algorithms 4 and 5. Proposed hyperparameters for Adafactor are listed in Algorithm 6.
```

## Remarks

- The first moment is dropped: the paper sets the first-moment decay to zero, and says that first moments can be included as in [[Adam]] without modification if desired. Its Section 4 reports that, with a warmup, the model quality is similar without and with momentum, and that without a warmup the version without momentum is less stable.
- The two averages are not of the full squared-gradient matrix: by Lemma 1 of the source the outer product of the two, divided by their total sum, is the exact minimizer of the elementwise generalized Kullback-Leibler divergence for rank one, and because the projection can be written with the row and column sums alone, which are linear in the matrix, it commutes with exponential smoothing.
- The paper's default hyperparameters are $\varepsilon_1 = 10^{-30}$, $\varepsilon_2 = 10^{-3}$, $\kappa = 1$, $\rho_t = \min(10^{-2}, 1/\sqrt{t})$ and $\hat\beta_t = 1 - t^{-0.8}$ (Algorithm 6).
- The source writes the parameter matrix as `X`, the gradient as `G_t`, the two accumulators as `R_t` and `C_t`, the decay rate as `\hat{\beta_2}_t`, the clipping threshold as `d`, and the regularization constants as `\epsilon_1` and `\epsilon_2`; this note writes the matrix as $W$, the accumulators as $r_t$ and $c_t$, the threshold as $\kappa$, and the constants as $\varepsilon_1$ and $\varepsilon_2$, because $R$ is the risk in the wiki's notation.
