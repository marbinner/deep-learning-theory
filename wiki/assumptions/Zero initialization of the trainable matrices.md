---
type: assumption
axis: initialization
summary: The trainable matrices of the learner network start at zero, while the fixed random matrices that they multiply start Gaussian.
source: "[[allen2020backward]]"
locator: "Section 4, Algorithm 1, lines 2 and 3"
review: draft
---

At the start of training the trainable matrices of the re-parameterized learner network are zero, for every layer $\ell = 2, \dots, L$, and the matrices that are held fixed are Gaussian with variance the inverse square of the layer's width, $[\Psi_\ell]_{i,j} \sim \mathcal{N}(0, 1/m_\ell^2)$.

```quote
Data set $\mathcal{Z}$ of size $N=|\mathcal{Z}|$, network size $m$, learning rate $\eta>0$, target error $\varepsilon$.

2:

current target error $\varepsilon_{0}\leftarrow B^{2}$;  $\eta_{\ell}\leftarrow 0$;  $\lambda_{3,\ell},\lambda_{4,\ell},\lambda_{5,\ell},\lambda_{6,\ell}\leftarrow 0$;  $[\mathbf{R}_{\ell}]_{i,j}\leftarrow\mathcal{N}(0,1/(k_{\ell})^{2})$;

3:

$\mathbf{K}_{\ell},\mathbf{W}_{\ell}\leftarrow\mathbf{0}$ for every $\ell=2,3,\dots,L$.
```

> [!notation]
> - $\Psi_\ell$ — the fixed random matrix of layer $\ell$ of the re-parameterized learner network, which the source writes `R_ℓ`.

## Remarks

- The network is not initialized at random in its trainable weights: it starts at the zero function and grows, while the fixed random matrices that it multiplies are the source of the initialization's randomness.
- The source's statement of the theorem says only "starting from random initialization"; the exact initialization is the one of Algorithm 1.
