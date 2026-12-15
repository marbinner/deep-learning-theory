---
type: definition
kind: procedure
summary: "The restriction of the replica overlap matrix to one value for every pair of distinct replicas and a fixed diagonal, which reduces the saddle point to a few scalars."
source: "[[malatesta2023high]]"
locator: "Section 2.5, Equations (23) and (24)"
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

The **replica-symmetric ansatz** restricts the [[Replica overlap|replica overlap]] matrix to

$$q_{cc'} = \delta_{cc'} + q (1-\delta_{cc'}) , \qquad \hat q_{cc'} = \hat q (1-\delta_{cc'}) ,$$

and, in the spherical case, $\hat q_{cc'} = -\hat Q \delta_{cc'} + \hat q (1-\delta_{cc'})$, where $\delta_{cc'}$ is one if $c=c'$ and zero otherwise. Every pair of distinct replicas then has the same overlap $q$, and the saddle point over the $r \times r$ matrices reduces to a saddle point over the scalars $q$ and $\hat q$, and over $\hat Q$ as well in the spherical case.

```quote
Finding the solution to the maximization procedure is not a trivial task. Therefore one proceeds by formulating a simple parameterization or ansatz on the structure of the saddle points. The simplest ansatz one can formulate is the Replica-Symmetric (RS) one. Considering the binary case, this reads [...] In the spherical case, instead one has ($q_{ab}$ is the same as in binary weights) [...]
```

> [!notation]
> - $\hat q$ — the off-diagonal conjugate overlap in the replica-symmetric ansatz; the source writes it `\hat{q}`.
> - $\hat Q$ — the diagonal conjugate overlap in the spherical case; the source writes it `\hat{Q}`.
> - $\delta_{cc'}$ — one if replicas $c$ and $c'$ are the same and zero otherwise.

## Remarks

- The ansatz assumes that no pair of replicas is special. The source states that this is true for the spherical perceptron with a non-negative margin, where the solution space is convex, and that it can fail when the solution space is non-convex and can be disconnected, as in the binary perceptron, where the replica-symmetric results are wrong whenever the entropy is negative (source, Section 2.6).
- The ansatz is a step of the calculation and not a condition on the learning problem: it restricts the saddle point, not the data, the target or the architecture.