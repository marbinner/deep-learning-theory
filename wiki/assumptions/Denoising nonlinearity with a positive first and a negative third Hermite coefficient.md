---
type: assumption
axis: architecture
summary: The activation of a single-neuron denoiser has three bounded derivatives, and the function that drives its denoising gradient has a positive first and a negative third Hermite coefficient.
source: "[[bardone2026theory]]"
locator: "Section 4.2, Assumption 4.5"
review: draft
---

The activation $\varphi$ of a [[Single-neuron denoiser with a skip connection|single-neuron denoiser]] is three times differentiable with bounded first, second and third derivatives. The function

$$F_\varphi(r) = \varphi''(r) - \varphi'(r)\varphi(r) - \varphi(r) - \varphi'(r)\, r$$

has $\mathbb{E}[F_\varphi(g) h_1(g)] > 0$ and $\mathbb{E}[F_\varphi(g) h_3(g)] < 0$ for $g \sim \mathcal{N}(0, 1)$, where $h_k$ is the Hermite polynomial of degree $k$.

```quote
The link function $\sigma$ is a thrice differentiable function, with bounded first, second and third order derivatives.
```

> [!notation]
> - $F_\varphi$ — the effective nonlinearity: the gradient of the denoising loss on the sphere is the input times this function of the preactivation, once the noise is averaged.
> - $r$ — a real number: the preactivation $w^\top x$.
> - $g$ — a standard Gaussian variable.
> - $h_k$ — the Hermite polynomial of degree $k$.

## Remarks

- The function $F_\varphi$ comes from the loss and the activation together. The noise that denoising adds has been integrated out by Stein's lemma, which leaves the second derivative $\varphi''$ (Eq. 9 and Appendix B.5 of the source).
- The first coefficient lets the gradient see the covariance of the data, and the third lets it see the cumulant of order four. The signs say that both push the neuron towards the planted directions.
