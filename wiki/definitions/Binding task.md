---
type: definition
kind: object
axis: [data, target]
summary: A context pairing several entities with attributes, one attribute to each entity, in which a model queried with an entity must return its bound attribute.
source: "[[feng2024binding]]"
locator: "Section 2, Binding task"
review: draft
---

Let $\mathcal{E}$ be a set of entities and $\mathcal{A}$ a set of attributes. A **binding task** is a set of entity-attribute pairs: an instance with $r$ pairs is a context constructed from $r$ entities $e_0,\dots,e_{r-1}\in\mathcal{E}$ and $r$ attributes $a_0,\dots,a_{r-1}\in\mathcal{A}$, in which the entity $e_k$ is bound to the attribute $a_k$ for each $k=0,\dots,r-1$. When queried with the entity $e_k$, the model should place high probability on the answer matching the attribute $a_k$.

```quote
Binding task. Formally, the binding task consists of a set of entities $\mathcal{E}$ and a set of attributes $\mathcal{A}$. An $n$-entity instance of the binding task consists of a context that is constructed from $n$ entities $e_{0},\dots,e_{n-1}\in\mathcal{E}$ and $n$ attributes $a_{0},\dots,a_{n-1}\in\mathcal{A}$ [...] For any $k\in[0,n-1]$, when queried with the entity $E_{k}$ the model should place high probability on the answer matching $A_{k}$.
```

> [!notation]
> - $r$ — the number of entity-attribute pairs in a binding task.
> - $\mathcal{E}$ — the set of entities.
> - $\mathcal{A}$ — the set of attributes.
> - $e_k$ — the $k$-th entity of a context, bound to the $k$-th attribute $a_k$.
> - $a_k$ — the $k$-th attribute of a context.

## Remarks

The source writes the list of pairings as `c = ctxt(...)` and the number of pairs as `n`; this note writes $r$ for the number of pairs because $n$ is the wiki's number of training examples. The same source studies instances with two and three pairs, and a three-term extension binds a name, a country and a hobby rather than two terms (Appendix I).
