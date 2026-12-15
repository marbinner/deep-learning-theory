---
type: result
summary: On the generalized GAN objective with simultaneous gradient descent, the updates are locally exponentially stable at an equilibrium where the generator matches the data, under conditions on the loss and on two curvature functions.
rigor: proved
kind: theorem
provenance: published
source: "[[nagarajan2017locally]]"
locator: "Theorem 3.1"
assumes: ["[[Generative adversarial game (definition)]]", "[[The loss of the generalized GAN objective is concave]]"]
independent-of: [data, target, initialization, regime]
about: ["[[Generative adversarial networks]]", "[[Min-max optimization]]"]
architectures: ["[[Generative adversarial networks]]"]
review: draft
---

Train the two players of a [[Generative adversarial network (definition)|generative adversarial network]] on the generalized GAN objective with a [[The loss of the generalized GAN objective is concave|concave loss]], with simultaneous gradient steps on the parameters of both, so that the discriminator ascends and the generator descends. At an equilibrium point $(\theta_D^\star, \theta_G^\star)$ at which the generator's distribution equals the data distribution and the discriminator is zero on its support, and under Assumptions I–IV of [[nagarajan2017locally]] — the realizable case, the conditions on the loss at zero, the curvature conditions on two functions of the parameters at the equilibrium, and the agreement of the supports of the generators near the equilibrium — the dynamical system of the updates is locally exponentially stable with respect to the equilibrium, and the rate of convergence is governed by the eigenvalues of the Jacobian of the system at the equilibrium, with strictly negative real part ([[nagarajan2017locally]], Theorem 3.1).

```quote
The dynamical system defined by the GAN objective in
Equation 2 and the updates in
Equation 3 is locally exponentially stable with respect to
an equilibrium point
$(\boldsymbol{\mathbf{\theta^{\star}_{D}}},\boldsymbol{\mathbf{\theta^{\star}_{G}}})$ when the Assumptions I, II, III, IV hold for $(\boldsymbol{\mathbf{\theta^{\star}_{D}}},\boldsymbol{\mathbf{\theta^{\star}_{G}}})$ and other equilibria in a small neighborhood around it. Furthermore, the rate of convergence is governed only by the eigenvalues
$\lambda$ of the Jacobian $\boldsymbol{\mathbf{J}}$ of the system at equilibrium with a strict negative real part
```

## Proof

The source proves it by linearizing the dynamical system at the equilibrium and showing that its Jacobian is Hurwitz (all its eigenvalues have strictly negative real part), under the four assumptions; the full proof is in the appendix of the source.

## Remarks

- The result is local: it says nothing about what happens far from the equilibrium, and its conditions are strong — the generator must match the data distribution exactly and the discriminator must be zero on its support (Assumption I), and the curvature conditions (Assumptions II and III) are stated on two functions of the parameters.
- The conditions are those of the realizable case; the source also states a non-realizable Assumption I in its Section 3.3 — the discriminator is linear in its parameters and, at any equilibrium, zero on the supports of the data and generator distributions — with the all-zero discriminator requirement kept, and the linear-quadratic Gaussian example of Appendix D illustrates the assumptions of the realizable case.
- The stability is of the ODE limit of the updates; the source appeals to standard stochastic approximation results to carry it to the discrete updates.
- The rate of convergence is stated through the eigenvalues of the Jacobian at the equilibrium: when the eigenvalue is real, its real part is bounded above by an explicit ratio of $\psi''(0)$, $\psi'(0)$ and the smallest and largest eigenvalues of the curvature blocks $K_{DD}$ and $K_{DG}^{\top} K_{DG}$; when the eigenvalue is complex, its real part is bounded above by $\psi''(0)$ times the smallest positive eigenvalue of $K_{DD}$.
- The source writes the equilibrium as `(\boldsymbol{\mathbf{\theta^{\star}_{D}}},\boldsymbol{\mathbf{\theta^{\star}_{G}}})`; this note writes it `$(\theta_D^\star, \theta_G^\star)$`, both reading against the wiki's `$\theta$`, the trainable parameters.