---
type: result
summary: On the Dirac-GAN, adding a zero-centered gradient penalty with positive coefficient moves all equilibrium eigenvalues into the left half-plane, so simultaneous gradient descent converges locally for small enough learning rates.
rigor: proved
kind: lemma
provenance: published
source: "[[mescheder2018which]]"
locator: "Lemma 3.3"
assumes: ["[[Dirac-GAN]]", "[[The discriminator loss has a nonzero derivative everywhere]]", "[[Zero-centered gradient penalty]]", "[[Simultaneous gradient descent]]", "[[Small constant learning rate]]", "[[The initial point lies near the Dirac-GAN equilibrium]]", "[[Infinite training time]]"]
independent-of: [target]
about: ["[[Cycles in the space of distributions]]", "[[Generative adversarial networks]]", "[[Min-max optimization]]"]
architectures: ["[[Generative adversarial networks]]"]
review: draft
---

Add to the discriminator's objective of the [[Dirac-GAN]] a [[Zero-centered gradient penalty]] with coefficient $\gamma>0$. On the Dirac-GAN the penalty is $R(\psi)=\frac{\gamma}{2}\psi^2$, so the penalized generator and discriminator updates subtract $\nabla_\psi R(\psi)=\gamma\psi$ from the discriminator's ascent step. Under [[The discriminator loss has a nonzero derivative everywhere]], the Jacobian of the penalized gradient vector field at the equilibrium $(\alpha,\psi)=(0,0)$ has eigenvalues

$$\lambda_{1,2}=-\frac{\gamma}{2}\pm\sqrt{\frac{\gamma^2}{4}-\chi'(0)^2}.$$

Both eigenvalues have negative real part for every $\gamma>0$, so [[Simultaneous gradient descent]] with a [[Small constant learning rate|small enough constant learning rate]] is locally convergent at the equilibrium. The source states the same conclusion for alternating gradient descent.

```quote
#### Lemma 3.3 .

The eigenvalues of the Jacobian of the gradient vector field for the gradient-regularized
Dirac-GAN at the equilibrium point are given by

$$\lambda_{1/2}=-\frac{\gamma}{2}\pm\sqrt{\frac{\gamma^{2}}{4}-f^{\prime}(0)^{2}}.$$

(8)

In particular, for $\gamma>0$ all eigenvalues
have negative real part.
Hence, simultaneous and alternating gradient descent are both locally convergent
for small enough learning rates.
```

> [!notation]
> - $\alpha$ — the Dirac-GAN generator parameter; the source writes it `\theta`.
> - $\psi$ — the Dirac-GAN discriminator parameter.
> - $\gamma$ — the positive coefficient of the zero-centered gradient penalty.
> - $\lambda_{1,2}$ — the two eigenvalues of the Jacobian of the penalized gradient vector field at the equilibrium.
> - $\chi$ — the real-valued function applied to the discriminator's score; the source writes it `f`.

## Proof

The source proves Lemma 3.3 in Appendix B. The penalized gradient vector field is

$$V_\gamma(\alpha,\psi)=\begin{pmatrix}-\chi'(\alpha\psi)\psi\\ \chi'(\alpha\psi)\alpha-\gamma\psi\end{pmatrix},$$

whose Jacobian at $(0,0)$ gives the displayed eigenvalues; when $\gamma^2/4\ge \chi'(0)^2$ both are real and negative, and otherwise they are a complex conjugate pair with real part $-\gamma/2$.

## Remarks

- The result is local: the equilibrium remains $(\alpha,\psi)=(0,0)$, and the statement says that the eigenvalues move into the left half-plane so a neighborhood of the equilibrium is attracted for small enough step size.
- The source also analyses Gaussian instance noise (Lemma 3.2), where the eigenvalues have negative real part for every positive noise level when $\chi''(0)<0$, and notes a critical regularization $\gamma_{\text{critical}}=2|\chi'(0)|$ above which the rotational component disappears.
- The source writes the generator parameter as `\theta`; this note writes it $\alpha$, as in [[Dirac-GAN]]. The penalty is `R(\psi)=\frac{\gamma}{2}\psi^{2}` in Eq. (7) of the source.
