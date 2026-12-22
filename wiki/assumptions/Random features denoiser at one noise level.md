---
type: assumption
summary: The score model at one diffusion time is a two-layer network whose first layer is random and frozen and whose readout, a matrix with one row for each coordinate of the score, is trained.
axis: architecture
source: "[[bonnaire2025why]]"
locator: "Section 3, Eq. (7) and the paragraph on the assumptions"
architectures: ["[[Diffusion models]]"]
models: ["[[Random features model]]"]
review: draft
---

The score model at one fixed diffusion time is a two-layer network with $m$ units,

$$s_A(x) = \frac{1}{\sqrt{m}} \sum_{j=1}^{m} A_j\, \varphi\Bigl(\frac{w_j^\top x}{\sqrt{d}}\Bigr) .$$

The first-layer weights $w_1, \dots, w_m \in \mathbb{R}^d$ are drawn at random and stay as they are. The readout $A \in \mathbb{R}^{d \times m}$, with columns $A_j$, is trained. The activation $\varphi$ has an expansion in Hermite polynomials, and has mean zero under a standard normal input.

> [!notation]
> - $A$ — the trained readout matrix of the denoiser, in $\mathbb{R}^{d \times m}$; $A_j$ is its column for unit $j$.
> - $s_A$ — the score model with readout $A$, a map from $\mathbb{R}^d$ to $\mathbb{R}^d$.

```quote
An RFNN, illustrated in Fig. 4 (left), is a two-layer neural-network whose first layer weights ($\bm{\mathrm{W}}\in\mathbb{R}^{p\times d}$) are drawn from a Gaussian distribution and remain frozen while the second layer weights ($\bm{\mathrm{A}}\in\mathbb{R}^{d\times p}$) are learned during training. [...] We study the training dynamics associated to the minimization of the empirical score matching loss defined in (4) at a fixed diffusion time $t$.
```

## Remarks

- The model is linear in what is trained, so it learns no features. It is the [[Random features model (definition)|random features model]] with $d$ outputs in place of one.
- A practical diffusion model uses one network for all diffusion times. This one has a readout of its own for the one time that is studied.
- The zero mean of the activation is a simplification. The source says that its proofs do not need it.
- The source writes the number of units `p`, the activation `\sigma` and the diffusion time `t`.
