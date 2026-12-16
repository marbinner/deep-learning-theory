---
type: result
summary: In finite dimension, gradient flow from an isotropic imbalance initialization at a vanishing scale converges on a logarithmic timescale to a truncated singular value decomposition of the input-output correlation matrix.
rigor: proved
kind: theorem
provenance: published
source: "[[martin2026silent]]"
locator: "Theorem 11"
assumes: ["[[Deep linear network (definition)]]", "[[Whitened inputs]]", "[[Squared loss]]", "[[Gradient flow (definition)]]", "[[Isotropic imbalance initialization at a vanishing scale]]", "[[No singular value equals the activation threshold]]"]
uses: ["[[Input-output correlation matrix]]", "[[Deep linear network (definition)]]", "[[Squared loss]]", "[[Gradient flow (definition)]]"]
independent-of: [regime]
supports: ["[[Gradient flow in a deep linear network visits a sequence of saddles of increasing rank]]"]
models: ["[[Deep linear network]]"]
about: ["[[Escape from successive saddles]]", "[[Saddle-to-saddle dynamics]]"]
review: draft
---

Consider a two-layer [[deep linear network (definition)|deep linear network]] with weights $U \in \mathbb{R}^{c \times m}$ and $V \in \mathbb{R}^{d \times m}$, prediction $Z(t) = U(t)V(t)^\top$, trained by [[Gradient flow (definition)|gradient flow]] on the [[Squared loss|squared loss]] with [[Whitened inputs|whitened inputs]] and initialized as in [[Isotropic imbalance initialization at a vanishing scale|the isotropic imbalance initialization]], $U_0 = 0$, $V_0 = \sqrt{2\rho}\,Q$ with $Q$ uniform on the Stiefel manifold. Let $C$ be the [[Input-output correlation matrix|input-output correlation matrix]]. For $s > 0$, set $\tau_s = (2s)^{-1}$, assume that no singular value of $C$ equals $\tau_s$, and assume that the number of singular values of $C$ larger than $\tau_s$ is at most $m$. Then, with probability one over $Q$, at the rescaled time $t_\rho = s \log(\rho^{-1})$ and as $\rho \to 0$,

$$U(t_\rho)U(t_\rho)^\top \to \mathcal{M}_s\bigl((CC^\top)^{1/2}\bigr), \qquad V(t_\rho)V(t_\rho)^\top \to \mathcal{M}_s\bigl((C^\top C)^{1/2}\bigr), \qquad Z(t_\rho) \to \mathcal{M}_s(C),$$

where $\mathcal{M}_s(x) = x\,\mathbf{1}_{x > \tau_s}$ is applied spectrally to the positive semidefinite factors and pointwise to the singular values of $C$. Thus between activation times the prediction is a truncated singular value decomposition of $C$: the mode with singular value $s_i$ is switched on when $s > (2s_i)^{-1}$, so the modes are learned from the largest singular value downwards.

```quote
#### Theorem 11 (Saddle-to-saddle dynamics).

Let $s>0$, set $x_{s}=(2s)^{-1}$, and assume that no singular value of $\mathbf{C}$ equals $x_{s}$ and that $\#\{i:\sigma_{i}>x_{s}\}\leq m$. Then, with probability one with respect to the randomness of $\mathbf{R}$, with $t_{\rho}=s\log(\rho^{-1})$, under Assumptions 1 and 1, the following convergences hold:

$\displaystyle\mathbf{U}(t_{\rho})\mathbf{U}(t_{\rho})^{\top}$
$\displaystyle\xrightarrow[\rho\to 0]{}\mathcal{M}_{s}\Big(\big(\mathbf{C}\mathbf{C}^{\top}\big)^{1/2}\Big),$

$\displaystyle\mathbf{V}(t_{\rho})\mathbf{V}(t_{\rho})^{\top}$
$\displaystyle\xrightarrow[\rho\to 0]{}\mathcal{M}_{s}\Big(\big(\mathbf{C}^{\top}\mathbf{C}\big)^{1/2}\Big),$

$\displaystyle\mathbf{Z}(t_{\rho})$
$\displaystyle\xrightarrow[\rho\to 0]{}\mathcal{M}_{s}(\mathbf{C}),$

where $\mathcal{M}_{s}(x)=x\bm{1}_{x>x_{s}}$ is applied spectrally to $\big(\mathbf{C}\mathbf{C}^{\top}\big)^{1/2}$ and $\big(\mathbf{C}^{\top}\mathbf{C}\big)^{1/2}$, and pointwise to the singular values of $\mathbf{C}$.
```

> [!notation]
> - $Z(t)$ — the prediction matrix $U(t)V(t)^\top$.
> - $\tau_s$ — the threshold $(2s)^{-1}$ at rescaled time $s$; a singular value is kept once it exceeds $\tau_s$.
> - $\mathcal{M}_s$ — the spectral threshold map acting on a value $r$ as $r\,\mathbf{1}_{r>\tau_s}$.

## Proof

In [[martin2026silent]], Appendix D.4. The proof reads the limits from the closed-form solution of the gradient flow and checks that the intermediate limits are strict saddles of the factorized loss.

## Remarks

- The source writes the singular values of $C$ as $\sigma_i$; this note writes them $s_i$, as in [[Input-output correlation matrix]]. The rescaled time is written $s$ by the source, which is not a singular value; contrast the two uses in the statement.
- The result proves a two-layer, whitened, squared-loss and finite-dimensional case of [[Gradient flow in a deep linear network visits a sequence of saddles of increasing rank]]: the prediction pauses at a truncated SVD, a saddle of the loss, while the next mode grows from order $\rho$, and then moves to the next saddle after a time of order $\log(\rho^{-1})$ (Section 5.2.1).
- The source extends the statement to the high-dimensional proportional regime in Theorems 12 and 13, where the discrete saddles become a continuous spectral front with threshold $x_s$; see the paper's Section 5.2.
