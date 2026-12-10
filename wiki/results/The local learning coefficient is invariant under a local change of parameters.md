---
type: result
summary: The local learning coefficient, and its local multiplicity, are unchanged by a smooth invertible change of parameters that leaves the population risk unchanged.
rigor: proved
kind: proposition
provenance: published
source: "[[lau2024local]]"
locator: "Appendix C"
assumes: []
independent-of: [data, target, architecture, initialization, objective, algorithm, regime]
uses: ["[[Local learning coefficient (definition)]]"]
models: []
architectures: []
about: ["[[Local learning coefficient]]"]
review: draft
---

Let $\theta^\star$ be a local minimum of the population risk $R$, and let $\Phi$ be a local diffeomorphism of the parameter space at $\theta^\star$: a smooth invertible map, defined on a neighbourhood of $\theta^\star$, whose inverse is smooth. Let the population risk in the new parameters be $\tilde R$, with $\tilde R(\Phi(\theta)) = R(\theta)$ for every $\theta$ in that neighbourhood. Then the [[Local learning coefficient (definition)|local learning coefficient]] and the local multiplicity are unchanged:

$$\tilde\kappa(\Phi(\theta^\star)) = \kappa(\theta^\star), \qquad \tilde\nu(\Phi(\theta^\star)) = \nu(\theta^\star).$$

```quote
The LLC is invariant to local diffeomorphism of the parameter space - roughly a locally smooth and invertible change of variables.

Note that this automatically implies several weaker notions of invariance, such as rescaling invariance in feedforward neural networks; other e.g. Hessian-based complexity measures have been undermined by their failure to stay invariant to this symmetry (Dinh et al.,, 2017).
```

> [!notation]
> - $\Phi$ — a local diffeomorphism of the parameter space at $\theta^\star$: a smooth invertible map with a smooth inverse.
> - $\tilde R$ — the population risk written in the parameters that $\Phi$ maps to, with $\tilde R(\Phi(\theta)) = R(\theta)$.
> - $\tilde\kappa$, $\tilde\nu$ — the local learning coefficient and the local multiplicity under $\tilde R$.

## Proof

The source proves it in Appendix C by the change-of-variables formula. The volume of the set within a tolerance under $\tilde R$ is the volume under $R$ weighted by the absolute Jacobian determinant of $\Phi$. A local diffeomorphism has a Jacobian determinant that is bounded above and away from zero on the neighbourhood, so the two volumes differ by a factor between two positive constants. The exponents and multiplicities in the asymptotic form of the volume are therefore the same.

## Remarks

- The invariance is asymptotic: the volume $V(\varepsilon)$ itself, at a fixed tolerance, changes under the change of parameters. Only its scaling as $\varepsilon \to 0$ is preserved.
- The result is what separates the coefficient from measures built on the Hessian: the source notes that Hessian-based complexity measures have been undermined by their failure to stay invariant under this symmetry (Appendix C).
- It holds for any population risk and any parameter space, so it names no model system or architecture. That is why the seven parts of the setup are listed under `independent-of`.
