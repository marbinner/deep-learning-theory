---
type: definition
kind: object
summary: "A one-hidden-unit autoencoder whose encoder and decoder share one weight vector and whose output applies an activation to the visible linear projection."
axis: architecture
source: "[[medinamoreira2026hidden]]"
locator: "Section 2, Eqs. (2)–(3)"
review: draft
---

A **tied single-unit autoencoder** has a single hidden unit and one weight vector $w\in\mathbb R^d$, used as both encoder and decoder. For an input $x\in\mathbb R^d$ and a binary mask $\chi\in\{0,1\}^d$, where a one marks a hidden coordinate, the visible pre-activation is

$$h_{\mathrm{vis}}(w)=\frac{1}{\sqrt{d}}\,w^\top\bigl[(1-\chi)\odot x\bigr],$$

where $\odot$ is the elementwise product, and the autoencoder reconstructs coordinate $j$ as

$$\frac{w_j}{\sqrt{d}}\,\varphi\bigl(h_{\mathrm{vis}}(w)\bigr),$$

with activation $\varphi$.

```quote
The learner is a single-hidden-unit autoencoder with tied encoder and decoder weights $\bm{w}\in\mathbb{R}^{d}$. [...] An entry of one marks a hidden coordinate; so $\rho$ is the expected masking ratio. Mask $r$ of sample $\mu$ encodes only visible coordinates through $$h_{\mu r,\mathrm{vis}}(\bm{w})=\frac{1}{\sqrt{d}}\,\bm{w}^{\top}\!\left[\bigl(\mathbf{1}_{d}-\bm{\chi}_{\mu}^{(r)}\bigr)\odot\mathbf{x}_{\mu}\right],$$ (2) where $\odot$ denotes the elementwise (Hadamard) product and $\mathbf{1}_{d}$ is the all-ones vector. For the fixed mask collection $\Xi$, pretraining minimizes the regularized empirical masked risk $$\mathcal{R}_{K,d}(\bm{w})=\frac{\lambda_{R}}{2}\|\bm{w}\|_{2}^{2}+\frac{1}{K}\sum_{\mu=1}^{n}\sum_{r=1}^{K}\left\|\bm{\chi}_{\mu}^{(r)}\odot\left[\mathbf{x}_{\mu}-\frac{\bm{w}}{\sqrt{d}}\,\sigma\!\left(h_{\mu r,\mathrm{vis}}(\bm{w})\right)\right]\right\|_{2}^{2},$$ (3) where $\sigma$ is the activation function and $\lambda_{R}$ controls ridge regularization.
```

> [!notation]
> - $\chi$ — a binary mask vector, with a one marking a hidden coordinate.
> - $h_{\mathrm{vis}}(w)$ — the pre-activation of the single hidden unit from the visible coordinates.

## Remarks

- The source writes the activation as $\sigma$; this note writes $\varphi$, which the wiki reserves for activations, and keeps $\sigma$ for a standard deviation.
- The definition fixes the architecture and not the objective; the masked and unmasked objectives are trained on this same architecture in [[medinamoreira2026hidden]].
