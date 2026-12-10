---
type: result
summary: "A flow cannot represent a target density with more disconnected modes than its base density: read as connected components of the support, its support is the image of the base support under a homeomorphism."
rigor: proved
kind: proposition
provenance: published
source: "[[papamakarios2021normalizing]]"
locator: "Section 5.5"
assumes: ["[[Normalizing flow]]"]
independent-of: [data, target, initialization, objective, algorithm, regime]
about: ["[[Normalizing flows]]"]
review: draft
---

The source states the consequence in one sentence, in terms of modes, and as an example of the topological constraint: if the target density is made up of disconnected modes, the base density must have the same number of disconnected modes, and this is true of all flows, not only continuous-time ones (Section 5.5). The precise form that this note states is in terms of the support of a density, the set on which it is strictly positive: the support of the density of a [[Normalizing flow|flow]] is the image of the support of the base density under the transformation $T$, and $T$ is a homeomorphism, so the two supports have the same number of connected components.

If the base density is positive on $c$ connected components, the density of the flow is positive on $c$ connected components, and a target density that is positive on more components than that is not the density of any flow with this base density: the flow is forced to give positive probability to the space between the components of the target.

> [!notation]
> - $c$ — the number of connected components of the support of a density.
> - $\operatorname{supp}$ — the support of a density: the set on which it is strictly positive.

```quote
For another example, if the target density is comprised of disconnected modes, the base density must have the same number of disconnected modes. This is true for all flows, not just continuous-time ones. If the base density has fewer modes than the target (which will likely be the case in practice), the flow will be forced to assign a non-zero amount of probability mass to the ‘empty’ space between the disconnected modes.
```

## Proof

The source gives the reason in one sentence — the transformation is a diffeomorphism and therefore a homeomorphism — and no separate proof; the precise form above and its argument are this note's. The density of the flow is $q(x) = \rho(T^{-1}(x))/\lvert\det J(T^{-1}(x))\rvert$, so it is positive exactly where $\rho$ is positive at the preimage, that is, on $T(\operatorname{supp}\rho)$. A homeomorphism maps connected sets onto connected sets, and it is a bijection, so it maps the connected components of $\operatorname{supp}\rho$ onto the connected components of $T(\operatorname{supp}\rho)$. A density that is positive on more components than $c$ is therefore not of this form.

## Remarks

- The source speaks of "disconnected modes"; this note states the claim for the connected components of the support, which is the form in which the argument is exact, and the formalization is the note's: the source gives the claim in a sentence, without proof. A density can be multimodal and still have a connected support.
- The conclusion is a restriction on the base density as much as on the target: a base density that is positive everywhere has one component, so a flow with such a base density can represent only densities that are positive everywhere, which is the condition of the representation theorem. The survey notes that this is likely to bind in practice and describes latent-variable and lifted flows as the remedies (Section 5.5).
- The restriction applies to discrete and continuous-time flows alike, because both have a diffeomorphism as their transformation; the survey says so.