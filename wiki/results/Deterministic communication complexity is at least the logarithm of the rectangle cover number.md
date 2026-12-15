---
type: result
summary: If every cover of the input matrix of a two-party function by monochromatic rectangles needs at least r rectangles, its deterministic communication complexity is at least log2 r bits.
rigor: proved
kind: corollary
provenance: published
source: "[[roughgarden2015communication]]"
locator: "Corollary 4.4"
independent-of: [data, target, architecture, initialization, objective, algorithm, regime]
quantity: ["[[Communication complexity (definition)]]"]
uses: ["[[Communication complexity (definition)]]", "[[Monochromatic rectangle]]"]
about: ["[[Communication complexity]]"]
review: draft
---

Let $g : \mathcal{U} \times \mathcal{Z} \to \{0,1\}$ be a two-party function. Suppose that every covering of the matrix of $g$ by [[Monochromatic rectangle|monochromatic rectangles]] requires at least $r$ rectangles. Then the [[Communication complexity (definition)|deterministic communication complexity]] of $g$ satisfies

$$\mathrm{D}(g) \ge \log_2 r .$$

```quote
Corollary 4.4 Let $f$ be a function such that every covering of $M(f)$ by monochromatic rectangles requires at least $t$ rectangles. Then the deterministic communication complexity of $f$ is at least $\log_{2}t$.
```

> [!notation]
> - $r$ — the number of monochromatic rectangles required by a cover; the source writes it `t`, and the wiki reserves $t$ for training time.
> - $c$ — the cost of a deterministic protocol: the largest number of bits it sends.

## Proof

In the source, from its Theorem 4.3: a deterministic protocol of cost $c$ has at most $2^{c}$ leaves, each leaf corresponds to a transcript and therefore to a monochromatic rectangle by [[Every transcript of a deterministic protocol is a monochromatic rectangle]], and these rectangles cover the matrix, so $r \le 2^{c}$ and $c \ge \log_2 r$ ([[roughgarden2015communication]], Section 4.2.4).

## Remarks

- The source first states the partition version (Theorem 4.3) and then the covering version used here, noting that cover lower bounds also apply to nondeterministic protocols and to randomized protocols with one-sided error ([[roughgarden2015communication]], Section 4.2.4).
- A fooling set of size $r$ forces every cover to use at least $r$ rectangles, one per element of the set, which is the route to [[A fooling set gives a lower bound on deterministic communication complexity]].
- It holds for every finite input sets and every function $g$; it lists all seven parts of the setup as independent of the result because it is a fact about two-party protocols, not a learning setup.
