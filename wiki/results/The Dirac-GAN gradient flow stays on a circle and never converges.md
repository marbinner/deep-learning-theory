---
type: result
summary: On the Dirac-GAN, every integral curve of simultaneous gradient flow keeps a constant squared distance from the equilibrium and no curve starting away from it converges to it.
rigor: proved
kind: lemma
provenance: published
source: "[[mescheder2018which]]"
locator: "Lemma 2.3, proved in Appendix B"
assumes: ["[[Dirac-GAN]]", "[[The discriminator loss has a nonzero derivative everywhere]]", "[[Simultaneous gradient flow]]"]
independent-of: [target, initialization, regime]
about: ["[[Cycles in the space of distributions]]", "[[Generative adversarial networks]]", "[[Min-max optimization]]"]
architectures: ["[[Generative adversarial networks]]"]
review: draft
---

In the [[Dirac-GAN]] with a loss $\chi$ satisfying [[The discriminator loss has a nonzero derivative everywhere|the nonzero-derivative condition]], under [[Simultaneous gradient flow]] the generator parameter $\alpha$ and discriminator parameter $\psi$ satisfy

$$\alpha(t)^2+\psi(t)^2=\alpha(0)^2+\psi(0)^2 \qquad \text{for every } t\ge 0.$$

The unique equilibrium of the game is $(\alpha,\psi)=(0,0)$, where the generated distribution is the data distribution. An integral curve that starts at the equilibrium stays there; every other integral curve stays on the circle of radius $\sqrt{\alpha(0)^2+\psi(0)^2}$ around it and therefore does not converge to the equilibrium. Because the generator distribution is $\delta_\alpha$, its Wasserstein distance to the data point mass $\delta_0$ is $|\alpha(t)|$, which is not constant along the circle and does not tend to $0$: the integral curve stays on a circle of positive radius around the equilibrium and never converges, although $\alpha(t)$ takes the value $0$ at isolated points.

```quote
#### Lemma 2.3 .

The integral curves of the gradient vector field $v(\theta,\psi)$
do not converge to the Nash-equilibrium.
More specifically, every integral curve $(\theta(t),\psi(t))$ of the gradient vector field
$v(\theta,\psi)$ satisfies $\theta(t)^{2}+\psi(t)^{2}=const$
for all $t\in[0,\infty)$.
```

> [!notation]
> - $\alpha$ — the Dirac-GAN generator parameter, the location of its point mass; the source writes it `\theta`.
> - $\psi$ — the Dirac-GAN discriminator parameter.
> - $\chi$ — the real-valued function applied to the discriminator's score; the source writes it `f`.

## Proof

The source proves Lemma 2.3 in Appendix B: with $R(\alpha,\psi)=\frac{1}{2}(\alpha^2+\psi^2)$ and the gradient vector field $V(\alpha,\psi)=(-\chi'(\alpha\psi)\psi,\,\chi'(\alpha\psi)\alpha)$, the chain rule gives

$$\frac{\mathrm{d}}{\mathrm{d}t}R(\alpha(t),\psi(t))=\alpha(t)V_1(\alpha,\psi)+\psi(t)V_2(\alpha,\psi)=0,$$

so $R$ is constant along every integral curve. The uniqueness of the equilibrium is proved in Lemma 2.2 using $\chi'(t)\ne 0$ for all $t$.

## Remarks

- The source states the lemma for $t\in[0,\infty)$; for an initial point on a circle of positive radius the vector field is nonzero and tangent to the circle, and the proof's conserved quantity keeps the curve there.
- The lemma is about the continuous-time limit of [[Simultaneous gradient descent]], not about discrete steps; the discrete statement is [[Simultaneous gradient descent grows away from the Dirac-GAN equilibrium]].
- The source writes the generator parameter as `\theta`; this note writes it $\alpha$, as in [[Dirac-GAN]].
