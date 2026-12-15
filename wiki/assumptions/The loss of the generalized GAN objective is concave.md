---
type: assumption
summary: The loss the generalized GAN objective applies to the discriminator's scores is concave, with second derivative at zero negative and first derivative nonzero; the negated logistic loss satisfies this, the WGAN's identity does not.
axis: objective
source: "[[nagarajan2017locally]]"
locator: "Equation (2), Assumption II"
review: draft
---

The [[Generative adversarial game (definition)|generative adversarial game]] is trained on the generalized GAN objective

$$V(G, D) = \mathbb{E}_{x \sim p_{\mathrm{data}}}\left[ \psi(D(x)) \right] + \mathbb{E}_{z \sim p_{\mathrm{latent}}}\left[ \psi(-D(G(z))) \right],$$

in which $\psi$ is a concave function of the discriminator's score. The original GAN objective is recovered by taking $\psi$ to be the negated logistic loss, $\psi(x) = -\log(1 + \exp(-x))$, and the source gives the Wasserstein GAN by taking $\psi(x) = x$; it does not say of the identity that it is concave, and elsewhere notes that it has a zero second derivative, $f^{\prime\prime}(x)=0$, which happens in the case of WGANs. The results of [[nagarajan2017locally]] also ask that $\psi''(0) < 0$ and $\psi'(0) \ne 0$ (Assumption II), which the negated logistic loss satisfies; the condition $\psi''(0) < 0$ excludes a loss that is linear near zero, such as the WGAN's $\psi(x) = x$.

```quote
For the remainder of the paper, we consider a slightly more general formulation
of the GAN optimization problem than the one presented earlier, given by the following min/max problem:

$$\min_{G}\max_{D}\;\;V(G,D)=\left(\mathbb{E}_{x\sim p_{\mathrm{\rm data}}}[f(D(x))]+\mathbb{E}_{z\sim p_{\mathrm{latent}}}[f(-D(G(z)))]\right)$$

[...]

and $f:\mathbb{R}\rightarrow\mathbb{R}$ is a concave function.
```

> [!notation]
> - $V$ — the value of the generalized GAN objective, as in [[Generative adversarial game (definition)]].
> - $\psi$ — the loss that the objective applies to the discriminator's scores: a concave function; the source writes it `f`.
> - $D$ — the discriminator, whose scores $D(x)$ the loss is applied to.
> - $G$ — the generator, whose samples $G(z)$ the loss is applied to at the negated score.
> - $z$ — a draw from the latent prior.

## Remarks

- The source writes the loss as `f`; this note writes it as $\psi$, because `$f$` is reserved for the output of the model. The concavity is the condition, and the two examples the source gives are the original GAN's negated logistic loss and the WGAN's identity. The source states Assumption II with the loss called strictly concave where it introduces the result ("This requires that the GAN loss be strictly concave, which is not the case for WGANs"), and shows in Appendix E that the WGAN updates can cycle indefinitely.
- The condition is on the objective and so on the algorithm's landscape: it is what makes the min/max problem of the objective a two-player game in which the discriminator's part is concave, and it is the reason the WGAN's stability result of [[The gradient-norm regularizer restores local stability for any concave loss]] holds for any concave $\psi$, including the linear one the WGAN uses.
- The source notes that the GAN objective with a concave $\psi$ is *not* convex-concave in the parameters near equilibrium even for linear generator and discriminator pairs (Proposition 3.1): the concavity of $\psi$ does not make the game a convex-concave one in the parameters, which is why the stability analysis needs the additional assumptions.