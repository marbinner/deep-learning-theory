---
type: result
summary: For every transcript of a deterministic two-party protocol the input pairs that generate it form a rectangle, and if the protocol computes a function every such rectangle is monochromatic.
rigor: proved
kind: lemma
provenance: published
source: "[[roughgarden2015communication]]"
locator: "Lemmas 4.1 and 4.2"
independent-of: [data, target, architecture, initialization, objective, algorithm, regime]
uses: ["[[Two-party communication protocol]]", "[[Monochromatic rectangle]]"]
about: ["[[Communication complexity]]"]
review: draft
---

Let $P$ be a [[Two-party communication protocol|deterministic protocol]] between Alice and Bob. For every transcript $z$ of $P$, the set of input pairs $(u,v)$ that generate $z$ is a rectangle $\mathcal{P} \times \mathcal{Q}$ with $\mathcal{P} \subseteq \mathcal{U}$ and $\mathcal{Q} \subseteq \mathcal{Z}$ ([[Monochromatic rectangle]]). If $P$ computes $g$, every such rectangle is monochromatic: $g$ takes a single value on it.

```quote
For every transcript $\mathbf{z}$ of a deterministic protocol $P$, the set of inputs $(\mathbf{x},\mathbf{y})$ that generate $\mathbf{z}$ are a rectangle, of the form $A\times B$ for $A\subseteq X$ and $B\subseteq Y$. [...] Lemma 4.2 If a deterministic protocol $P$ computes a function $f$, then every rectangle induced by $P$ is monochromatic in the matrix $M(f)$.
```

> [!notation]
> - $z$ — a transcript of the protocol: the string of bits sent.
> - $P$ — a deterministic protocol.
> - $c$ — the cost of a deterministic protocol: the largest number of bits it sends.

## Proof

The source proves Lemma 4.1 by induction on the number of bits exchanged: before any message all inputs form one rectangle, and a message from Alice restricts her input set $\mathcal{P}$ while leaving Bob's set $\mathcal{Q}$ unchanged, and symmetrically for Bob ([[roughgarden2015communication]], Section 4.2.4). Lemma 4.2 follows because all inputs in a transcript's rectangle produce the same output, and if the protocol computes $g$ that output is $g(u,v)$.

## Remarks

- The source states Lemma 4.1 for any deterministic protocol whether or not it computes a function; only monochromaticity uses that it computes $g$.
- The result is the bridge between protocols and rectangles: a protocol of cost $c$ has at most $2^{c}$ leaves, so it partitions the input matrix into at most $2^{c}$ monochromatic rectangles ([[Deterministic communication complexity is at least the logarithm of the rectangle cover number]]).
- It holds for every finite input sets and every function $g$; it is a fact about protocols, not about a learning setup, so it lists all seven parts of the setup as independent of the result.
