---
type: definition
kind: object
summary: A set of input pairs on which a two-party function is constant and any two distinct pairs have at least one crossed pair with the opposite value.
source: "[[roughgarden2015communication]]"
locator: "Section 4.2.5"
review: draft
---

Let $g : \mathcal{U} \times \mathcal{Z} \to \{0,1\}$. A **fooling set** for $g$ is a subset $F \subseteq \mathcal{U} \times \mathcal{Z}$ of input pairs such that $g$ takes the same value on every pair in $F$, and for every two distinct pairs $(u_1,v_1), (u_2,v_2) \in F$, at least one of the crossed pairs $(u_1,v_2)$ and $(u_2,v_1)$ has the opposite value of $g$.

```quote
A fooling set for a function $f$ is a subset $F\subseteq X\times Y$ of inputs such that:
- (i)
$f$ is constant on $F$;
- (ii)
for each distinct pair $(\mathbf{x}_{1},\mathbf{y}_{1}),(\mathbf{x}_{2},\mathbf{y}_{2})\in F$, at least one of $(\mathbf{x}_{1},\mathbf{y}_{2}),(\mathbf{x}_{2},\mathbf{y}_{1})$ has the opposite $f$-value.
```

> [!notation]
> - $F$ — a fooling set, a subset of $\mathcal{U}\times\mathcal{Z}$.
> - $\mathcal{U}$, $\mathcal{Z}$ — the finite sets of inputs held by Alice and Bob.
> - $u$, $v$ — the inputs held by Alice and Bob.
> - $g$ — the function $g : \mathcal{U} \times \mathcal{Z} \to \{0,1\}$ that the two players compute.

## Remarks

- The source's definition allows $g$ to be constantly $0$ or constantly $1$ on $F$; the proof of [[The deterministic communication complexity of set disjointness is at least N]] uses a fooling set on which the disjointness function is constantly $1$.
- A fooling set bounds the deterministic communication complexity from below: [[A fooling set gives a lower bound on deterministic communication complexity]].
