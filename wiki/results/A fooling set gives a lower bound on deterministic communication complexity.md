---
type: result
summary: If a two-party function has a fooling set of size r, its deterministic communication complexity is at least log2 r bits.
rigor: proved
kind: corollary
provenance: published
source: "[[roughgarden2015communication]]"
locator: "Corollary 4.7"
independent-of: [data, target, architecture, initialization, objective, algorithm, regime]
quantity: ["[[Communication complexity (definition)]]"]
uses: ["[[Communication complexity (definition)]]", "[[Fooling set]]"]
about: ["[[Communication complexity]]"]
review: draft
---

Let $F$ be a [[Fooling set]] for a two-party function $g : \mathcal{U} \times \mathcal{Z} \to \{0,1\}$. Then the [[Communication complexity (definition)|deterministic communication complexity]] of $g$ satisfies

$$\mathrm{D}(g) \ge \log_2 |F| .$$

```quote
Corollary 4.7 If $F$ is a fooling set for $f$, then the deterministic communication complexity of $f$ is at least $\log_{2}|F|$.
```

## Proof

In the source: a monochromatic rectangle can contain at most one element of a fooling set, because two distinct pairs $(u_1,v_1)$ and $(u_2,v_2)$ in it would bring in a crossed pair with the opposite value by closure under "mix and match" ([[roughgarden2015communication]], Section 4.2.4). Every cover therefore needs at least $|F|$ monochromatic rectangles, and [[Deterministic communication complexity is at least the logarithm of the rectangle cover number]] gives $\mathrm{D}(g) \ge \log_2 |F|$.

## Remarks

- The source uses the fooling set $\{(u,u) : u \in \{0,1\}^{N}\}$ for Equality and $\{(u, \mathbf{1}-u)\}$ for Disjointness on $N$-bit inputs, and obtains the lower bound $N$ for each ([[roughgarden2015communication]], Section 4.2.5).
- It holds for every finite input sets and every function $g$; it lists all seven parts of the setup as independent of the result because it is a fact about two-party protocols, not a learning setup.
