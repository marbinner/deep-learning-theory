---
type: definition
kind: property
summary: A low-rank subspace of entity activations whose principal direction orders entities by their left-to-right index in the context rather than by their token positions.
source: "[[dai2024representational]]"
locator: "Sections 2 and 3"
review: draft
---

The **ordering ID subspace** of a language model on an [[Entity tracking task]] is a low-rank subspace of its entity activations whose principal direction orders the entities by their left-to-right ordering index in the context — the source calls this index the ordering ID (OI) and the principal direction the OI principal component (OI-PC) — independently of their token positions. The source hypothesizes that entities with the same ordering ID tend to cluster together in the subspace even when their meanings differ, and reports the direction most visibly in middle layers.

```quote
We discover that LMs encode (or store) the OI information into a low-rank subspace (called OI subspace hereafter), and the discovered OI subspace can causally affect binding behaviour and thus BI information as well. [...] We hypothesize that in a activation subspace, entities with the same OI tend to cluster together (w.r.t the ones with different OIs), even though these entities have different semantic meaning, and the OIs are encoded as directions (or a PC) in the subspace. For convenience, we number OIs in left-to-right order, and the leftmost OI$=0$.
```

## Remarks

The paper's abstract in the arXiv version calls the subspace the OI subspace and says it primarily encodes the order (i.e., OI) of entity and attribute, while the EMNLP version describes localizing the BI information and a subspace that primarily encodes BIs; the arXiv text does not use the phrase "BI subspace" (its figure captions say that "BI" primarily denotes OI). The subspace is found by PCA on entity activations; the paper states that its analysis is empirical and offers no theory of why PCA captures it.
