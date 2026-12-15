---
type: definition
kind: procedure
summary: The continuous-time limit of simultaneous gradient descent, in which the two players' parameters follow the gradient vector field with infinitesimal step size.
axis: algorithm
source: "[[mescheder2018which]]"
locator: "Section 2.1, Equation (3)"
review: draft
---

**Simultaneous gradient flow** is the continuous-time limit of [[Simultaneous gradient descent]] as the learning rate tends to zero. For a generator with parameters $v$ minimizing and a discriminator with parameters $u$ maximizing an objective $\mathcal{L}(v,u)$, the pair $(v(t),u(t))$ follows the gradient vector field

$$\frac{\mathrm{d}v}{\mathrm{d}t} = -\nabla_v \mathcal{L}(v,u), \qquad \frac{\mathrm{d}u}{\mathrm{d}t} = \nabla_u \mathcal{L}(v,u).$$

An integral curve is a solution of this differential equation from an initial parameter pair.

```quote
A similar result (Khalil, 1996; Nagarajan & Kolter, 2017) also holds for the (idealized) continuous system

$$\begin{pmatrix}\dot{\theta}(t)\\
\dot{\psi}(t)\end{pmatrix}=\begin{pmatrix}-\nabla_{\psi}L(\theta,\psi)\\
\nabla_{\theta}L(\theta,\psi)\end{pmatrix}$$

(3)

which corresponds to training the GAN with infinitely small learning rate:
```

> [!notation]
> - $v$ — the generator's parameters; the source writes them `\theta`.
> - $u$ — the discriminator's parameters; the source writes them `\psi`.

## Remarks

- The source's displayed equation (3) is rendered with the two gradients in the opposite order from its vector field $v$ in Equation (2); the text and the proof of Lemma 2.3 use `-\nabla_\theta L` for the generator and `\nabla_\psi L` for the discriminator, which is the convention this note writes out.
- The source writes the generator parameters as `\theta` and the discriminator parameters as `\psi`; this note writes $v$ and $u$, following [[Simultaneous gradient descent]].
- The flow is the differential-equation limit of the descent update, not a separate training algorithm: [[Simultaneous gradient descent]] with step size $\eta$ is its forward Euler discretization.
