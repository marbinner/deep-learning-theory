---
type: definition
kind: object
aliases: [IMIR]
summary: A linear set of transformer weights in which every key-query matrix and the output map are combinations of a few elementary actions, such as match the same token, go to the previous position, or apply a memorized association.
source: "[[musat2026invariant]]"
locator: "Sections 3.2 and 3.3, Eqs. (5) to (8) and Theorem 1"
uses: ["[[Attention-only transformer with merged key-query matrices and fixed value maps]]", "[[Block-list prediction with interchangeable tokens]]"]
architectures: ["[[Transformers]]"]
review: draft
---

Take an [[Attention-only transformer with merged key-query matrices and fixed value maps|attention-only transformer]] and [[Block-list prediction with interchangeable tokens|block-list prediction]] with blocks of at most $k$ tokens. There are a few **elementary actions** on the embeddings:

- $I_{\mathrm{tok}}$ keeps the token part of a vector, so it matches a token with itself;
- $C$ maps each common token to its associated partner;
- $I_{\mathrm{pos}}$ keeps the position part;
- $M$ maps a position to the one before it, and its powers $M^2,\dots,M^{k-1}$ go further back in the block.

A head of layer $l$ can apply an action to the original embeddings or to a copy that earlier heads have written. A **path** below layer $l$ is a product of value maps of earlier layers with at most one head for each layer, or the identity. The **invariant manifold of inductive reasoning** $\mathcal I$ is the set of weights such that

- every $A^{(l,h)}$ is a linear combination of the matrices $P\,E\,P'^{+}$, where $E$ is one of the actions, $P$ and $P'$ are paths below layer $l$, and $P'^{+}$ is the pseudo-inverse of $P'$;
- the output map $W^{\mathrm{out}}$ is a linear combination of the matrices $E\,P^{+}$, where $E$ is $I_{\mathrm{tok}}$ or $C$ and $P$ is a path through all layers.

```quote
Our construction depends on three intermediate bases: selection matrices are learnable mappings of tokens or positions (e.g., “map each position to the previous”), writing bases track how each head writes information into the residual stream (and thus how later layers can read it back), and action bases track how chained attention heads transform the original embeddings (extending writing bases to multiple layers).
```

> [!notation]
> - $I_{\mathrm{tok}}$ — the projection onto the span of the token embeddings.
> - $C$ — the map that takes each common token to its associated partner and everything else to zero.
> - $I_{\mathrm{pos}}$ — the projection onto the span of the position embeddings.
> - $M$ — the map that takes the embedding of a position to that of the position before it.
> - $P$ — a path: a product of value maps of earlier layers with at most one head for each layer, or the identity. $P'$ is a second path.
> - $E$ — one of the elementary actions.
> - $h$ — the index of a head in its layer.
> - $\mathcal I$ — the invariant manifold of inductive reasoning.

## Remarks

- **Size.** For two layers with one head each and pairs of tokens, $\mathcal I$ has $4+16+8=28$ dimensions, whatever the width: 4 for the first layer, 16 for the second and 8 for the output map. The source points out that this counts key-query products and the output map, not the full parameter space.
- The set is a linear space. It contains the point where all trained matrices are zero.
- **The induction head in these coordinates.** For two layers and one head each it takes three directions: the first-layer matrix along $M$, so that a label attends to the item before it; the second-layer matrix along $I_{\mathrm{tok}}$ with the first value map read on the side of the keys, so that the last item finds the label that has it as predecessor; and the output map that reads the token which the second layer has copied. The source calls their coefficients `α`, `β` and `γ`. A fourth direction, the output map along $C$ with coefficient `δ`, answers from the memorized association.
- That training stays in the set once it is there is a theorem: [[Exact gradient descent keeps a transformer in the invariant manifold of inductive reasoning]]. That training from elsewhere moves towards it is only observed.
- The source writes $\mathcal I$ as `\mathcal{S}` and $W^{\mathrm{out}}$ as `\bar{W}`.
