---
type: assumption
summary: "Alongside the tensor of the spiked tensor model, one observes a noisy linear measurement of the planted vector, whose correlation with the planted vector sets the starting correlation of the algorithm."
axis: data
source: "[[montanari2014statistical]]"
locator: "Section 5, the observation y = γ v_0 + z and Eq. (53)"
models: ["[[Tensor PCA]]"]
review: draft
---

Alongside the tensor $T = \beta\,(v^\star)^{\otimes k} + Z$ of the [[Spiked tensor model]], one observes a vector

$$y = \gamma\, v^\star + z ,$$

where $\gamma$ is the strength of the side information and $z$ is a standard Gaussian vector in $\mathbb{R}^d$ divided by $\sqrt{d}$. The side information enters the algorithm through its starting vector, and the state evolution of [[Approximate message passing on a spiked tensor]] starts from $\tau_0 = \gamma$, the scale of the observation.

```quote
We assume that the additional information takes the form of a noisy observation ${\mathbf{y}}=\gamma\,\mathbf{v_{0}}+\mathbf{z}$, where $\mathbf{z}\sim{\sf N}(0,{\rm I}_{n}/n)$ . [...] where $\tau_{t}$ is given recursively by letting $\tau_{0}=\gamma$ and, for $t\geq 0$ (we refer to this as to state evolution)
```

> [!notation]
> - $\gamma$ — the strength of the side information: the correlation-free scale of the noisy observation of the planted vector.
> - $z$ — the Gaussian noise of the side information, a standard normal vector of $\mathbb{R}^d$ divided by $\sqrt{d}$.
> - $\tau_0$ — the initial correlation, the correlation of the starting vector of tensor power iteration with the planted vector.

## Remarks

- The source writes the side information as `y = γ v_0 + z` with `z ~ N(0, I_n/n)` and lets the state evolution start at $\tau_0 = \gamma$; this note writes $y = \gamma v^\star + z$, $z \sim \mathcal{N}(0, I_d/d)$ and $\tau_0 = \gamma$, and the wiki writes the dimension $d$.
- The side information is the only case in which the source gives an algorithm a starting correlation that does not come from chance: [[Tensor power iteration reaches a small loss once the signal-to-noise ratio and the initial correlation are large enough]] asks for the correlation as a condition and supplies no procedure for it, and a uniform random vector on the sphere has a correlation of order $d^{-1/2}$ with the planted one.
- The strength $\gamma$ is a number the algorithm is given, not computed from the tensor: [[Approximate message passing reaches a small loss if and only if its initial correlation exceeds the threshold its state evolution computes]] says which $\gamma$ suffice, and no statement on this page says how to obtain the side information from the observation $T$.