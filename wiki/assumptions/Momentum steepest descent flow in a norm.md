---
type: assumption
summary: Training follows steepest descent in a fixed norm with infinitesimal steps, taken on an exponential moving average of the gradient, as Muon, Signum and gradient descent with momentum do.
axis: algorithm
source: "[[gronich2026implicit]]"
locator: "Section 2.2, Eqs. (4) to (6)"
review: draft
---

Fix a norm $\lVert \cdot \rVert$ on the parameters, with dual norm $\lVert \cdot \rVert_\star$. An exponential moving average $\mu_t$ follows the gradient $g_t$, and the parameters move along the steepest descent direction of the average:

$$\dot\mu_t = c_1 (g_t - \mu_t), \quad \mu_0 = 0, \qquad \dot\theta_t \in \eta(t) \, \arg\min_{\lVert v \rVert = \varrho_t} \, \langle v, \mu_t \rangle .$$

In the **normalized** form $\varrho_t = 1$. In the **unnormalized** form $\varrho_t = \lVert \mu_t \rVert_\star$. The constant $c_1 > 0$ is the rate at which old gradients are forgotten. It corresponds to $-\log \beta_1$ for a momentum parameter $\beta_1$.

The norm names the optimizer:

- The Euclidean norm, unnormalized: gradient descent with momentum.
- The $\ell_\infty$ norm, normalized: Signum, which is [[Sign descent (definition)|sign descent]] on the momentum.
- The largest spectral norm of a weight matrix, normalized: [[Muon]] on every matrix with one learning rate, with the momentum orthogonalized exactly.

> [!notation]
> - $g_t$ — the gradient of the training loss at time $t$, or an element of its Clarke subdifferential.
> - $\mu_t$ — the exponential moving average of the gradient.
> - $c_1$ — the rate of the moving average of the gradient.
> - $\varrho_t$ — the length of the step direction in the chosen norm.
> - $v$ — a candidate direction of that length.
> - $\beta_1$ — the momentum parameter of the discrete optimizer.

```quote
Classical gradient descent with momentum, for example, is obtained from Equation (5) with $\left\lVert\cdot\right\rVert=\left\lVert\cdot\right\rVert_{2}$. Muon, the recently proposed weight-matrix optimizer (Jordan et al., 2024), applies Newton-Schulz orthogonalization iterations on a momentum estimate of the matrix. In our work (as in Fan et al. (2025)), Muon refers to the exact orthogonalization setting rather than the Netwon-Schulz approximation [...] Another algorithm adhering exactly to Equation (6) is Signum (Bernstein et al., 2018), i.e. momentum sign gradient descent
```

## Remarks

- [[Muon]] as it is used approximates the orthogonalization by a few Newton–Schulz iterations and takes finite steps. The condition covers neither.
- Without momentum the rule is [[Normalized steepest descent flow in a norm]].
- [[Normalized momentum mirror flow]] averages the gradients after normalizing them. This rule averages first and normalizes the average, which is the order that Muon follows.
