---
type: definition
kind: object
summary: A one-dimensional GAN with a point-mass generator, a point-mass data distribution at zero, and a linear discriminator.
axis: [data, architecture, objective]
source: "[[mescheder2018which]]"
locator: "Definition 2.1"
review: draft
---

The **Dirac-GAN** is the [[Generative adversarial network (definition)|generative adversarial network]] whose data distribution is the point mass at zero and whose generator is a point mass whose location is its single parameter. The generator has parameter $\alpha\in\mathbb{R}$ and produces the generator distribution $\mathcal{G}_{\alpha}=\delta_{\alpha}$; the discriminator is linear with a single parameter $\psi\in\mathbb{R}$,

$$D_{\psi}(x)=\psi x,$$

and the data distribution is $\mathcal{D}=\delta_0$, the point mass at zero. The game is played with the objective $\mathcal{L}(\alpha,\psi)=\chi(\psi\alpha)+\chi(0)$ for a real-valued function $\chi$ of the discriminator's score.

```quote
#### Definition 2.1 .

The Dirac-GAN consists of a (univariate) generator distribution
$p_{\theta}=\delta_{\theta}$ and a linear discriminator
$D_{\psi}(x)=\psi\cdot x$. The true data distribution $p_{\mathcal{D}}$ is
given by a Dirac-distribution concentrated at $0$.
```

> [!notation]
> - $\alpha$ — the generator's single parameter, the location of its point mass; the source writes it `\theta`.
> - $\psi$ — the discriminator's single parameter, the slope of the linear discriminator.
> - $\delta_{\alpha}$ — the point mass concentrated at $\alpha$; the source writes the generator distribution as `p_{\theta}` and the data distribution as `p_{\mathcal{D}}`.
> - $\mathcal{G}$ — the [[Generative adversarial network (definition)|distribution of the generator's samples]]; here $\mathcal{G}_{\alpha}=\delta_{\alpha}$.
> - $\chi$ — the real-valued function applied to the discriminator's score; the source writes it `f`.

## Remarks

- The source writes the generator parameter as `\theta`, which is the wiki's symbol for all trainable parameters; this note writes it $\alpha$ so that the parameter of the Dirac-GAN is not confused with a general parameter vector.
- The generator and discriminator each have exactly one parameter, so the generated distribution $\delta_\alpha$ is determined one-to-one by the generator's parameter. This is why a cycle of $\alpha$ is a cycle in the space of distributions in this model.
- The source notes that linear discriminators are as expressive as all real-valued functions here: for the logistic loss, taking the supremum over $\psi$ gives the Jensen–Shannon divergence up to additive and scalar constants, and the same holds for the Wasserstein divergence with a linear loss and a Lipschitz constraint.
