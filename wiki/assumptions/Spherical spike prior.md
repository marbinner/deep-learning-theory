---
type: assumption
summary: The direction of the single spike is drawn uniformly from the unit sphere, so no direction of the input is favoured.
axis: data
source: "[[perry2018optimality]]"
locator: "Definition 3.5"
models: ["[[Spiked covariance model]]"]
review: draft
---

In the single-spike [[Spiked covariance model (definition)|spiked covariance model]], the spike direction $u$ is drawn uniformly at random from the unit sphere $\mathbb{S}^{p-1}$ of $\mathbb{R}^p$, independently of the Gaussian noise. No direction of the input is favoured by the signal.

```quote
Let ${\mathcal{X}_{\mathrm{sph}}}$ denote the spherical prior: $x$ is a uniformly random unit vector in $\mathbb{R}^{n}$.
```

## Remarks

- The source calls this the **spherical prior**, and writes the spike as `x` and the input dimension as `n`; this note writes the spike as $u$ and the dimension as $p$, as the [[Spiked covariance model (definition)|definition of the model]] does. The source's unit vector is the same object as the $u$ of the definition.
- By rotational symmetry, a test that works for the spherical prior is equivalent to a test that works for every unit-norm spike, and any such test depends on the spectrum alone ([[perry2018optimality]], Section 3.1).
- The assumption is about the direction of the spike, not its strength. The strength $\rho - 1$ is a separate parameter of the model, and a result that uses this assumption states the range of strengths it covers.
- The source's model has one spike. For several spikes, a natural analogue is an orthonormal frame drawn uniformly at random, but the source states and uses only the single-spike case; the definition of the model does not include it.

## See also

- [[Spiked covariance model]] — the model this assumption is about.
- [[Spiked covariance model (definition)]] — the definition whose spike direction this note randomizes.
