---
type: assumption
axis: data
summary: The concepts are a finite nonempty family of nonempty compact subsets of the data space, and the data space is their union.
source: "[[zhang2026geometric]]"
locator: "Section 4, Assumption 4.1"
review: draft
---

The concept family $\mathcal{C}$ is finite and nonempty; each concept $C \in \mathcal{C}$ is a nonempty compact subset of the data space; and the data space is $\mathcal{U} = \bigcup_{C \in \mathcal{C}} C$. The concepts need not be convex or disjoint. The non-concept region of $C$ is $D_C = \mathcal{U} \setminus C$.

```quote
The concept family $\mathcal{C}$ is finite and nonempty; each $C\in\mathcal{C}$ is nonempty and compact; and $X=\bigcup_{C\in\mathcal{C}}C$. [...] This includes finite samples and compact continuous concept regions, without requiring concepts to be convex or disjoint. It makes $X$ compact, but $X\setminus C$ need not be closed.
```

> [!notation]
> - $\mathcal{C}$ — the finite family of concepts.
> - $C$ — a concept, a nonempty compact subset of the data space.
> - $\mathcal{U}$ — the data space, the union of the concepts.
> - $D_C$ — the complement of concept $C$ in $\mathcal{U}$, $\mathcal{U} \setminus C$.

## Remarks

The source uses the same symbols $\mathcal{C}$, $C$ and $D_C$, and writes $X$ for the data space; this page writes $\mathcal{U}$ for it because $X$ is the wiki's matrix of training inputs. The source notes that $\mathcal{U} \setminus C$ need not be closed, which is why some of its conditions take the closure of the non-concept region.
