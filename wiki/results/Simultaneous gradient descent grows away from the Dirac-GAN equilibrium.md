---
type: result
summary: On the Dirac-GAN with a nonzero derivative of the loss, simultaneous gradient descent increases the squared norm of its iterates at every step for every positive learning rate and every initial point outside the equilibrium.
rigor: proved
kind: lemma
provenance: published
source: "[[mescheder2018which]]"
locator: "Lemma 2.4, proved in Appendix B"
assumes: ["[[Dirac-GAN]]", "[[The discriminator loss has a nonzero derivative everywhere]]", "[[Simultaneous gradient descent]]"]
independent-of: [target, initialization, regime]
about: ["[[Cycles in the space of distributions]]", "[[Generative adversarial networks]]", "[[Min-max optimization]]"]
architectures: ["[[Generative adversarial networks]]"]
review: draft
---

On the [[Dirac-GAN]] with a loss $\chi$ satisfying [[The discriminator loss has a nonzero derivative everywhere]], run [[Simultaneous gradient descent]] with learning rate $\eta>0$ from any initial pair $(\alpha_0,\psi_0)$. At the equilibrium the Jacobian of the update map has eigenvalues

$$\lambda_{1,2}=1\pm \mathrm{i}\,\eta \chi'(0), \qquad |\lambda_{1,2}|=\sqrt{1+\eta^2 \chi'(0)^2}>1,$$

independently of the learning rate, so simultaneous gradient descent is not stable near the equilibrium. More strongly, for every initial pair and every $\eta>0$ the squared norm of the iterates satisfies

$$\alpha_{k+1}^2+\psi_{k+1}^2=\bigl(1+\eta^2 \chi'(\alpha_k\psi_k)^2\bigr)\bigl(\alpha_k^2+\psi_k^2\bigr)\ge \alpha_k^2+\psi_k^2,$$

with strict inequality whenever $(\alpha_k,\psi_k)\ne(0,0)$. Thus the iterates stay at an increasing distance from the equilibrium.

```quote
#### Lemma 2.4 .

For simultaneous gradient descent, the Jacobian of the update operator $F_{h}(\theta,\psi)$
has eigenvalues $\lambda_{1/2}=1\pm hf^{\prime}(0)i$
with absolute values $\sqrt{1+h^{2}f^{\prime}(0)^{2}}$
at the Nash-equilibrium. Independently of the learning rate, simultaneous gradient descent is therefore not stable near the equilibrium.
Even stronger, for every initial condition and learning rate $h>0$, the norm of the iterates $(\theta_{k},\psi_{k})$ obtained by simultaneous gradient descent
is monotonically increasing.
```

> [!notation]
> - $\alpha_k$ — the Dirac-GAN generator parameter at step $k$; the source writes it `\theta_{k}`.
> - $\psi_k$ — the Dirac-GAN discriminator parameter at step $k$.
> - $\chi$ — the real-valued function applied to the discriminator's score; the source writes it `f`.

## Proof

The source proves Lemma 2.4 in Appendix B. The eigenvalue statement follows by evaluating the Jacobian of the update map at $(\alpha,\psi)=(0,0)$:

$$F_\eta(\alpha,\psi)=\bigl(\alpha-\eta \chi'(\alpha\psi)\psi,\ \psi+\eta \chi'(\alpha\psi)\alpha\bigr), \qquad F_\eta'(0,0)=\begin{pmatrix}1 & -\eta \chi'(0)\\ \eta \chi'(0) & 1\end{pmatrix}.$$

The one-step norm identity is obtained by expanding the two components of $F_\eta(\alpha_k,\psi_k)$ and cancelling the cross terms.

## Remarks

- The monotonicity holds for every positive learning rate, so no choice of step size makes simultaneous gradient descent converge on this example.
- The source writes the generator parameter as `\theta`; this note writes it $\alpha$, as in [[Dirac-GAN]].
- This is the discrete counterpart of [[The Dirac-GAN gradient flow stays on a circle and never converges]].
