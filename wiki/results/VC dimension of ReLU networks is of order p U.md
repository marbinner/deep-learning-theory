---
type: result
summary: "For ReLU networks with p parameters and U computation units, the largest VC dimension is of order p times U."
rigor: proved
kind: theorem
provenance: published
source: "[[bartlett2019nearly]]"
locator: "Theorem 8 and Remark 10"
assumes: ["[[Piecewise linear network (definition)]]"]
independent-of: [data, target, initialization, objective, algorithm, regime]
quantity: ["[[VC dimension (definition)]]"]
models: []
architectures: []
review: draft
---

For a [[Piecewise linear network (definition)|ReLU network]] with $p$ parameters and $U$ computation units, the largest VC dimension over all such networks is of order $p \, U$. That is, there is a universal constant $C$ such that every such network has VC dimension at most $C \, p \, U$, and there are such networks whose VC dimension is at least $p \, U / C$.

> [!notation]
> - $C$ — a universal constant, independent of the size of the network.

```quote
In terms of the number $U$ of non-linear units, we prove a tight bound $\Theta(WU)$ on the VC-dimension.
```

## Proof

In the source, Theorem 8 gives the upper bound in terms of the number of parameters and the number of units; for a ReLU activation it is of order $p U$. The lower bound is Remark 10: the construction of Theorem 9 with a block of one bit has `W = O(m + n)` parameters and `U = O(m)` units, and VC dimension `\Omega(m n) = \Omega(W U)`, hence of order $p U$.

## Remarks

- The source writes the number of parameters as `W` and the number of computation units as `U`; here the parameters are $p$. The letter `p` in the source's Theorem 8 is the number of pieces of the activation, not the number of parameters.
- The bound is stated in terms of the number of computation units rather than the number of layers, so it counts a different attribute of the network from the upper bound in terms of $p$ and $L$.
- The source writes the order of growth as `\Theta(WU)`; the wiki does not use $\Theta$ for an order of growth, because $\Theta$ is the neural tangent kernel, and writes "of order" instead.
- The earlier upper bound was $O(p^2)$, from Goldberg and Jerrum (1995), which Theorem 8 improves to the tight bound $O(p U)$; the source states this.