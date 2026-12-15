---
type: result
summary: Adding the learning rate times the squared gradient norm of the GAN objective in the discriminator's parameters to the generator's update makes the updates locally exponentially stable at the equilibrium for any concave loss.
rigor: proved
kind: theorem
provenance: published
source: "[[nagarajan2017locally]]"
locator: "Theorem 3.2, Eq. (4)"
assumes: ["[[Generative adversarial game (definition)]]", "[[The loss of the generalized GAN objective is concave]]"]
independent-of: [data, target, initialization, regime]
about: ["[[Generative adversarial networks]]", "[[Min-max optimization]]"]
architectures: ["[[Generative adversarial networks]]"]
review: draft
---

Train the two players of a [[Generative adversarial network (definition)|generative adversarial network]] on the generalized GAN objective with a [[The loss of the generalized GAN objective is concave|concave loss]], with the gradient-norm regularizer: the generator's update descends the objective plus the learning rate $\omega$ times the squared norm of the gradient of the objective with respect to the discriminator's parameters,

$$\theta_G \leftarrow \theta_G - \alpha \nabla_{\theta_G}\left( V(D_{\theta_D}, G_{\theta_G}) + \omega \lVert \nabla_{\theta_D} V(D_{\theta_D}, G_{\theta_G}) \rVert^2 \right),$$

while the discriminator ascends as before. Under the same conditions as in [[The simultaneous updates are locally exponentially stable at a good equilibrium|Theorem 3.1]], the regularized updates are locally exponentially stable at the equilibrium for any concave loss, provided $\omega < \frac{1}{2 \lambda_{\max}(-J_{DD})}$, where $J_{DD}$ is the block of the Jacobian of the system at the equilibrium with respect to the discriminator's parameters; for the WGAN, whose loss is linear, the stability holds for any $\omega$ ([[nagarajan2017locally]], Theorem 3.2).

```quote
The dynamical system defined by the GAN objective in Equation 2 and the updates in
Equation 4,
is locally exponentially stable at the equilibrium, under the same conditions as in Theorem 3.1, if $\eta<\frac{1}{2\lambda_{\max}(-\boldsymbol{\mathbf{J}}_{DD})}$.
Further, under appropriate conditions similar to these, the WGAN system is locally exponentially stable at the equilibrium for any $\eta$.
```

> [!notation]
> - $\omega$ — the weight of the gradient-norm regularizer in the generator's update; the source writes it `\eta`, which is reserved for the learning rate.
> - $\alpha$ — the learning rate of the generator's update.
> - $J_{DD}$ — the block of the Jacobian of the updates at the equilibrium with respect to the discriminator's parameters.

## Proof

The source proves it in Appendix F of the source, by linearizing the regularized system at the equilibrium and showing that its Jacobian is Hurwitz under the stated condition on $\eta$.

## Remarks

- The regularizer does not change the parameter values at the equilibrium point; it enhances the local stability of the optimization procedure, in theory and in practice, as the source states.
- The regularizer is closely related to the unrolled updates of Metz et al. 2017, which give the generator foresight of the discriminator's response; the source's regularizer is simpler and empirically as powerful as 10-unrolled GANs on the examples it shows.
- The proof is in Appendix F of the source, and the step-size condition is stated there as `I + 2\eta\boldsymbol{\mathbf{J}}_{DD} \succeq 0`, the identity plus twice the regularizer weight times the $J_{DD}$ block of the Jacobian being positive semidefinite; this holds when $\omega$ is small enough, and for the linear loss $f''(0) = 0$ the $J_{DD}$ block is zero, so the condition holds for any weight. The condition `$\omega < \frac{1}{2 \lambda_{\max}(-J_{DD})}$` is a way of reading the same condition for the case where $J_{DD}$ is negative definite.
- The stability is local and the conditions are those of [[The simultaneous updates are locally exponentially stable at a good equilibrium]]; the experiments of the source are preliminary and illustrate the regularizer on standard GANs and WGANs without testing the conditions.