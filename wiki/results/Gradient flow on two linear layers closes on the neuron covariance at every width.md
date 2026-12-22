---
type: result
summary: "Gradient flow on a two-layer linear network moves the neuron covariance by an equation of its own, at every width, from every start and for every differentiable loss of the end-to-end matrix."
rigor: proved
kind: proposition
provenance: published
source: "[[zhang2026global]]"
locator: "Proposition 2.1; proof in Appendix C"
assumes: ["[[Deep linear network (definition)]]", "[[Loss of a linear network that is a differentiable function of its end-to-end matrix]]", "[[Gradient flow (definition)]]"]
uses: ["[[Neuron covariance of a two-layer linear network]]"]
quantity: ["[[Neuron covariance of a two-layer linear network]]"]
models: ["[[Deep linear network]]"]
independent-of: [data, target, initialization, regime]
generalizes: ["[[Gradient flow on a rank-one linear recurrent network closes on ten overlaps]]"]
about: ["[[Closure of training on a small state]]"]
review: draft
---

Take a [[deep linear network (definition)|linear network]] with $L = 2$ of any width whose loss is a [[Loss of a linear network that is a differentiable function of its end-to-end matrix|function $\mathcal{J}$ of its end-to-end matrix]] $Z$, and let $\Gamma$ be its [[neuron covariance of a two-layer linear network|neuron covariance]], of which $Z$ is a block. Set

$$D_Z = \begin{pmatrix} 0 & \nabla\mathcal{J}(Z) \\ \nabla\mathcal{J}(Z)^\top & 0 \end{pmatrix} .$$

Under [[gradient flow (definition)|gradient flow]], from every start and for as long as the flow exists,

$$\frac{\mathrm{d}\Gamma}{\mathrm{d}t} = - \bigl( D_Z \Gamma + \Gamma D_Z \bigr) .$$

The right-hand side depends on $\Gamma$ alone. The eigenvalues of $J\Gamma$, with $J = \operatorname{diag}(I_c, -I_d)$, are conserved.

```quote
On its interval of existence, the factor flow (1) closes on the covariance $\Sigma_{t}$ as a Bures equation, for which the characteristic polynomial of $J\Sigma$ is preserved: [...] The functions $\mathcal{H}_{k}$ are conserved at every width $n$
```

> [!notation]
> - $D_Z$ — the symmetric $(c+d) \times (c+d)$ matrix with the gradient of $\mathcal{J}$ at $Z$ in its off-diagonal blocks.
> - $J$ — the signature matrix $\operatorname{diag}(I_c, -I_d)$.

## Proof

Appendix C of the source. The closure is one line. With the stacked weights $F$, gradient flow is $\dot F = -D_Z F$, and $\Gamma = FF^\top$. The conservation follows from $D_Z J + J D_Z = 0$, which gives $\frac{\mathrm{d}}{\mathrm{d}t}(J\Gamma) = D_Z (J\Gamma) - (J\Gamma) D_Z$, a change of basis.

## Remarks

- The state has $(c+d)(c+d+1)/2$ entries, however many units the network has. It is larger than $Z$, which has $cd$. The two diagonal blocks are what $Z$ alone does not know about its own future.
- The conserved eigenvalues do not make up for them. Two starts with the same $Z$ and the same eigenvalues of $J\Gamma$ can move $Z$ differently (Remark E.3 of the source).
- The same state closes under [[Gradient descent on two linear layers closes on the neuron covariance at every step size|gradient descent with a finite step]]. With heavy-ball momentum it does not. The joint covariance of weights and velocities then does (Section 5, Eq. (14)).
- The argument is for linear networks. For a two-layer ReLU network the source recovers the conserved differences of squared norms, and says that homogeneity does not give the same closure on a covariance (its Appendix D.4).
