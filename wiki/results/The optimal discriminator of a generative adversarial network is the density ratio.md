---
type: result
summary: For a fixed generator, the discriminator that maximizes the game is the ratio of the data density to the sum of the two densities.
rigor: proved
kind: proposition
provenance: published
source: "[[goodfellow2014generative]]"
locator: "Proposition 1"
assumes: ["[[Generative adversarial network (definition)]]", "[[Generative adversarial game (definition)]]", "[[The data and the generator have densities]]"]
independent-of: [target, initialization, algorithm, regime]
about: ["[[Generative adversarial networks]]"]
architectures: ["[[Generative adversarial networks]]"]
review: draft
---

Fix the generator $g$ of a [[Generative adversarial network (definition)|generative adversarial network]], and let $D$ and the value be those of the [[Generative adversarial game (definition)|generative adversarial game]], with the data and the generator having [[The data and the generator have densities|densities]]. Then a discriminator maximizes the value if and only if, at almost every $x$ with $\rho(x) + \rho_g(x) > 0$, it takes the value

$$D^\star(x) = \frac{\rho(x)}{\rho(x) + \rho_g(x)},$$

and at such an $x$ no other value attains the maximum of the integrand.

```quote
We first consider the optimal discriminator $D$ for any given generator $G$.

###### Proposition 1.

For $G$ fixed, the optimal discriminator $D$ is

$$D^{*}_{G}(\bm{x})=\frac{p_{\text{data}}(\bm{x})}{p_{\text{data}}(\bm{x})+p_{g}(\bm{x})}$$
```

## Proof

In the source, Proposition 1. The value is written as the integral of the data density times the logarithm of the discriminator's output plus the generator's density times the logarithm of one minus it (Eq. (3) of the source), and at each input the integrand, as a function of the discriminator's output, is a weighted sum of the logarithms of the output and of one minus it, whose maximum is at the ratio of the first weight to the sum of the two. The pointwise maximum maximizes the integral.

## Remarks

- The source writes the optimal discriminator as `D^*_G(x) = p_data(x)/(p_data(x) + p_g(x))`; this note writes it $D^\star$ and the densities $\rho$, $\rho_g$.
- The result is stated for a fixed generator and a discriminator chosen freely at every point. It says nothing about how a discriminator is trained, and it is one step in [[The generative adversarial game has its only optimum where the generator reproduces the data]], which substitutes it into the value.
- At a point where the two densities are equal the ratio is $1/2$: the discriminator has nothing to separate there. Where both densities vanish the value does not determine the discriminator's output there, and the source notes that the discriminator need not be defined outside the union of the two supports.
