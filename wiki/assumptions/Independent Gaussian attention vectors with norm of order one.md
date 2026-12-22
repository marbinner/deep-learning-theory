---
type: assumption
summary: The attention vector of every head starts as an independent centred Gaussian vector whose norm is a constant that does not depend on the token dimension; biases start at zero and the output scale at one.
axis: initialization
source: "[[sagitova2026specialization]]"
locator: "Section II.2"
review: draft
---

The attention vectors start as $w_h\sim\mathcal N(0,\sigma_0^2I_d/d)$, independently for each head $h$, with a constant $\sigma_0>0$ that does not depend on $d$. Biases, where the attention has them, start at $0$, and the scale of the output starts at $1$.

```quote
The weights $k_{h}$ are initialized at random $k_{h}^{(0)}\sim\mathcal{N}(0,\eta^{2}D^{-1}I_{D})$ with $\eta\in\mathbb{R}^{+}$ independent of $D$ controlling the initial norm. The biases are initialized to 0 and $v$ to 1.
```

> [!notation]
> - $h$ — the index of a head.
> - $\sigma_0$ — the norm of an attention vector at the start, up to fluctuations that vanish with $d$.

## Remarks

- The overlap of an attention vector with a fixed unit direction starts at order $\sigma_0/\sqrt d$. This is the small asymmetry between the heads that training amplifies.
