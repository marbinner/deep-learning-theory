---
type: assumption
aliases: [Independent spiked Gaussian inputs, Two-stage spiked covariances]
summary: "The pretraining and downstream inputs are independent Gaussian draws from rank-one spiked covariances, each the identity plus one strong direction of strength above one."
axis: data
source: "[[njaradi2026optimal]]"
locator: "Assumptions 2 and 3"
models: ["[[Spiked covariance model]]"]
review: draft
---

Let the pretraining inputs $x_{\mathrm{u}} \in \mathbb{R}^p$ be independent draws from $\mathcal{N}(0, \Sigma_{\mathrm{u}})$ with $\Sigma_{\mathrm{u}} = I_p + (\lambda_{\mathrm{u}} - 1) u u^\top$, and the downstream inputs $x_{\mathrm{l}} \in \mathbb{R}^p$ independent draws from $\mathcal{N}(0, \Sigma_{\mathrm{l}})$ with $\Sigma_{\mathrm{l}} = I_p + (\lambda_{\mathrm{l}} - 1) s s^\top$, where $u, s$ are unit vectors and the spike strengths satisfy $\lambda_{\mathrm{u}}, \lambda_{\mathrm{l}} > 1$. The two datasets are independent of each other and of the label noise, which is Gaussian with i.i.d. entries of variance $\sigma^2$.

> [!notation]
> - $u$ — the spike direction of the pretraining covariance.
> - $s$ — the spike direction of the downstream covariance.

```quote
For each $p$, the pretraining and downstream population covariance matrices are [...] $\mathbf{\Sigma}_{u}=\mathbf{I}_{p}+(\lambda_{u}-1)\mathbf{v}\mathbf{v}^{\top},\qquad\mathbf{\Sigma}_{l}=\mathbf{I}_{p}+(\lambda_{l}-1)\mathbf{q}\mathbf{q}^{\top}$, where $\lambda_{u},\lambda_{l}>1$, $\mathbf{v},\mathbf{q}\in\mathbb{R}^{p}$ are deterministic unit vectors.
```

## Remarks

- This is Assumptions 2 and 3 of [[njaradi2026optimal]]; the theorems hold under it, and every error expression is a function of the spike strengths $\lambda_{\mathrm{u}}, \lambda_{\mathrm{l}}$, the alignments between the spike directions and the task direction, and the overlaps of the sample covariance with the population ones.
- Each covariance is the spiked model of [[Spiked covariance model (definition)]] with a single spike whose strength may lie anywhere above $1$, including below the phase transition at which the spike is invisible to the sample covariance.
- The task vector is not assumed to be the spike direction: its squared norm converges to a constant, and its normalized overlaps with the two spike directions converge, so the task may be aligned with a spike, orthogonal to it, or anywhere between.