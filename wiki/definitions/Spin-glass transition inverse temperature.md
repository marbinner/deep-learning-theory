---
type: definition
kind: quantity
summary: "The inverse temperature at which the paramagnetic belief-propagation fixed point of a spin glass on a sparse random graph loses stability."
source: "[[zdeborova2016statistical]]"
locator: "Section III.3, Eqs. (79)–(80)"
about: ["[[Cavity method]]"]
review: draft
---

For a spin glass on a sparse random graph of average degree $c$ at inverse temperature $\beta$, consider the cavity recursion linearized about the paramagnetic fixed point in which every cavity field vanishes. The **spin-glass transition inverse temperature** $\beta_c$ is the value of $\beta$ at which this linearized recursion ceases to contract, equivalently at which the spin-glass susceptibility diverges and the paramagnetic fixed point becomes unstable. For $\beta<\beta_c$ the paramagnetic belief-propagation fixed point is stable; for $\beta>\beta_c$ replica symmetry breaking is required.

```quote
where we remind that
$c$ is the average degree of the ER graph, that is also equal to the
average branching factor of the tree that approximates locally the
random graph. We thus expect that the paramagnetic phase becomes
unstable when $c\tanh^{2}{\beta}\geq 1$.
```

> [!notation]
> - $\beta$ — the inverse temperature of the spin glass; $\beta_c$ is the spin-glass transition inverse temperature at which the linearized paramagnetic cavity recursion loses stability.
> - $c$ — the average degree of the sparse random graph.
> - $r$ — the graph distance between two spins in the correlation sum defining the susceptibility.

## Remarks

- The condition is an instability of the linearized cavity equations, not a general definition of a phase transition. In the Viana-Bray model it gives a closed-form value, [[Linearized cavity recursion gives the spin-glass threshold of the Viana-Bray model]].
- The source also defines the spin-glass susceptibility as a sum over correlations at graph distance $r$ and finds that the linearized recursion has unit amplification at the same threshold (Section III.3, Eq. (80)).
