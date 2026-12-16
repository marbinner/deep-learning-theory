---
type: assumption
summary: The number of nested hierarchical levels tends to infinity, so the level index becomes a continuous variable over the interval from zero to one.
axis: regime
models: ["[[Hopfield network]]"]
source: "[[schimmenti2026bifurcation]]"
locator: "Supplementary Section V.B"
review: draft
---

The **infinite hierarchical continuum limit** takes the number of nested levels $D$ of an [[Infinitely hierarchical patterns|infinitely hierarchical pattern ensemble]] to infinity, so that the discrete level index is replaced by a continuous variable $u \in [0, 1]$ and the block size and intra-block overlap become smooth functions of $u$.

> [!notation]
> - $D$ — the number of hierarchical levels in the finite hierarchy.
> - $u$ — the continuous level variable in $[0, 1]$ after the limit.

```quote
In this section, we derive the continuum hierarchical free energy introduced in the main text.
We start from a finite hierarchy of nested blocks and subsequently take the limit of an infinite
number of hierarchical levels.
```

## Remarks

- The source introduces the layer variable `s` in the interval from zero to one as the limit of the ratio `l/L` of the level index to the total number of levels as the number of levels tends to infinity (Section II and Supplementary Section V.B); here the level variable is $u$ and the number of levels is $D$.
- The block size and overlap functions are those of [[Infinitely hierarchical patterns]].
