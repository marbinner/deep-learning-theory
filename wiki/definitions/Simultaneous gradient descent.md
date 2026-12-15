---
type: definition
kind: procedure
summary: The update that moves the generator down and the discriminator up the same objective simultaneously, each by one learning-rate step.
axis: algorithm
source: "[[mescheder2018which]]"
locator: "Section 2.1, Equation (2)"
review: draft
---

**Simultaneous gradient descent** updates the parameters of both players of a two-player game in parallel at every step, using the same value function. For a generator with parameters $v$ minimizing and a discriminator with parameters $u$ maximizing an objective $\mathcal{L}(v,u)$, with learning rate $\eta>0$, it iterates

$$\begin{pmatrix} v_{k+1} \\ u_{k+1} \end{pmatrix} = \begin{pmatrix} v_k \\ u_k \end{pmatrix} + \eta\, V(v_k,u_k), \qquad V(v,u)=\begin{pmatrix} -\nabla_v \mathcal{L}(v,u) \\ \nabla_u \mathcal{L}(v,u) \end{pmatrix}.$$

The source writes the update as the fixed-point map $F_\eta(v,u)=(v,u)+\eta V(v,u)$, and calls the vector field $V$ the gradient vector field.

```quote
For example, simultaneous gradient descent corresponds to the operator
$F_{h}(\theta,\psi)=(\theta,\psi)+h\,v(\theta,\psi)$, where $v(\theta,\psi)$ denotes
the gradient vector field

$$v(\theta,\psi):=\begin{pmatrix}-\nabla_{\theta}L(\theta,\psi)\\
\nabla_{\psi}L(\theta,\psi)\end{pmatrix}.$$

(2)
```

> [!notation]
> - $v$ — the generator's parameters, a vector; the source writes them `\theta`.
> - $u$ — the discriminator's parameters, a vector; the source writes them `\psi`.
> - $V$ — the gradient vector field of the updates; the source writes it `v`.
> - $F_\eta$ — the fixed-point update operator at learning rate $\eta$; the source writes it `F_h`.

## Remarks

- The source writes the parameters as `\theta` and `\psi`, the learning rate as `h`, and the vector field as `v`. This note uses the wiki's symbols $v,u,\eta$, and writes $V$ for the vector field so that it is not confused with the generator parameter $v$.
- Alternating gradient descent differs: it updates the generator and discriminator sequentially, as the composition of two maps. Some results state both; this note defines only the simultaneous one.
- With infinitely small learning rate the iteration tends to [[Simultaneous gradient flow]], whose integral curves satisfy $\frac{\mathrm{d}}{\mathrm{d}t}(v(t),u(t))=V(v(t),u(t))$.
