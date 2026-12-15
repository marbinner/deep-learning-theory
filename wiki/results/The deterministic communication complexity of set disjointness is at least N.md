---
type: result
summary: On two N-bit strings the deterministic communication complexity of set disjointness is at least N bits.
rigor: proved
kind: corollary
provenance: published
source: "[[roughgarden2015communication]]"
locator: "Corollary 4.8"
independent-of: [data, target, architecture, initialization, objective, algorithm, regime]
quantity: ["[[Communication complexity (definition)]]"]
uses: ["[[Set disjointness]]", "[[Communication complexity (definition)]]"]
about: ["[[Communication complexity]]"]
review: draft
---

For the [[Set disjointness]] function $\mathrm{Disj}$ on two $N$-bit strings,

$$\mathrm{D}(\mathrm{Disj}) \ge N .$$

```quote
Corollary 4.8 The deterministic communication complexity of Disjointness is at least $n$. Proof: Take $F=\{(\mathbf{x},\mathbf{1}-\mathbf{x})\,:\,\mathbf{x}\in\{0,1\}^{n}\}$ — or in set notation, $\{(S,S^{c})\,:\,S\subseteq\{1,2,\ldots,n\}\}$. The set $F$ is a fooling set — it obviously consists only of “yes” inputs of Disjointness, while for every $S\neq T$, either $S\cap T^{c}\neq\emptyset$ or $T\cap S^{c}\neq\emptyset$ (or both). [...] Since $|F|=2^{n}$, Corollary 4.7 completes the proof.
```

## Proof

In the source: the set of pairs $(u, \mathbf{1}-u)$ for $u \in \{0,1\}^{N}$ is a fooling set, because every pair is disjoint and for two distinct strings $u$ and $u'$ at least one crossed pair has a coordinate equal to $1$ in both strings. It has size $2^{N}$, so [[A fooling set gives a lower bound on deterministic communication complexity]] gives $\mathrm{D}(\mathrm{Disj}) \ge \log_2 2^{N} = N$ ([[roughgarden2015communication]], Corollary 4.8).

## Remarks

- The source writes the predicate `Disjointness` and the length `n`; here they are $\mathrm{Disj}$ and $N$.
- The source notes that the trivial protocol in which Alice sends her input and Bob announces the answer sends $N+1$ bits, and that analogous "+1" refinements are possible for the other examples of the section ([[roughgarden2015communication]], Section 4.2.5).
- It holds for every $N$ and lists all seven parts of the setup as independent of the result because it is a fact about two-party protocols, not a learning setup.
