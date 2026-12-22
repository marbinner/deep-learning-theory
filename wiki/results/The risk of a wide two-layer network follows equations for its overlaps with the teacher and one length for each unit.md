---
type: result
summary: "For a wide two-layer network from a rotation-invariant start, gradient flow has nearly the risk of a smaller system that leaves out the overlaps between units, with an error that grows exponentially in time."
rigor: proved
kind: theorem
provenance: published
source: "[[arnaboldi2023highdimensional]]"
locator: "Theorem 3.5, Section 3.4; Theorem 3.2; Appendices C and D"
assumes: ["[[Gaussian inputs with the covariance scaled by the input dimension]]", "[[Two-layer teacher with a bounded activation and Gaussian label noise]]", "[[Average of units with a bounded activation that has two bounded derivatives]]", "[[Weight vectors drawn independently from a rotation-invariant sub-Gaussian law]]", "[[Squared loss]]", "[[Gradient flow (definition)]]"]
independent-of: [regime]
quantity: ["[[Population risk]]"]
frameworks: ["[[High-dimensional asymptotics]]"]
models: ["[[Two-layer network]]", "[[Teacher-student setup]]"]
about: ["[[Mean-field limit]]", "[[Effective dynamics of summary statistics]]", "[[Online learning dynamics in teacher-student models]]"]
review: draft
---

Train a two-layer network of width $m$ by [[Gradient flow (definition)|gradient flow]] on the risk, with a [[Two-layer teacher with a bounded activation and Gaussian label noise|teacher of $M$ units]] and inputs $x \sim \mathcal{N}(0, I_d/d)$. Let the weight vectors start as [[Weight vectors drawn independently from a rotation-invariant sub-Gaussian law|independent draws from a rotation-invariant law]]. Time is counted as for SGD: one unit of time is $md$ units of the gradient flow on the weight vectors, and corresponds to $md/\eta$ steps of SGD at a learning rate $\eta$. Compare two systems of equations:

- the full one, for the $m(m + M)$ overlaps between the units and between units and teacher, with the risk $R(t)$;
- the reduced one, for the $mM$ overlaps with the teacher and, for each unit, the squared length of its part orthogonal to all teacher vectors, with the risk $\bar R(t)$. It treats the orthogonal parts of two different units as orthogonal to each other.

There is a constant $C > 0$ such that for every time $T$ and every $z > 0$, with probability at least $1 - \mathrm{e}^{-z^2}$ over the start,

$$\sup_{t \le T} \lvert R(t) - \bar R(t) \rvert \le C \mathrm{e}^{C T} \left( \frac{\sqrt{\log(m T)} + z}{\sqrt m} + \frac{1}{\sqrt d} \right).$$

**The bound grows exponentially with the time $T$.** It is empty after a time of the order of the logarithm of the smaller of $m$ and $d$.

```quote
Under Assumptions A2 & A3, let $\Omega(t)$ and $\bar{\Theta}(t)$ denote the solutions of the ODES (GF-ODE) and (HDMF-ODE), respectively. Then with probability at least $1-e^{-z^{2}}$ on the initialization:
```

> [!notation]
> - $\bar R$ — the risk that the reduced equations give.
> - $T$ — the time up to which the two systems are compared, in the unit given above.
> - $C$ — a constant that does not depend on the time or the sizes.
> - $z$ — the parameter of the confidence bound.

## Proof

In the source, Appendices C and D. For a large width the units behave like independent draws from one distribution that moves with time. Training keeps this distribution invariant under rotations in the directions that the teacher does not use. One unit is then described by its overlaps with the teacher and by one length. The term $1/\sqrt d$ is the size of the overlap of two random directions, which the reduced system sets to zero.

## Remarks

- Theorem 3.2 of the source is the version for any dimension. It keeps the average over the random overlaps of the orthogonal parts, and its bound has no term in $1/\sqrt d$.
- The number of equations goes from the square of the width to a multiple of it.
- The theorem compares two deterministic systems. The step from SGD to the first of them, for $\eta/m$ close to zero, is [[SGD on a two-layer network stays near its limit equations up to an error that grows exponentially with time]].
- **The unit of time.** The source writes gradient flow with the same time as the equations for the overlaps (Eq. (13)). The equations of its Section 3.1 need the factor $md$, because an overlap is divided by $d$ and the network by $m$.
- The source does not claim that the orthogonal parts of the units are independent. It claims that the equations give nearly the same risk as if they were (Remark 3.3).
