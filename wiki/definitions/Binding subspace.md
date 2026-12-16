---
type: definition
kind: property
summary: A subspace of activation space whose vectors act as binding IDs, closed under linear combinations and carrying a distance that governs how well the model tells binding IDs apart.
source: "[[feng2024binding]]"
locator: "Section 4.2, The Geometry of Binding ID Vectors"
review: draft
---

The valid binding vectors of a language model for a [[Binding task]] occupy a **binding subspace** when linear combinations of binding vectors, including with negative coefficients, are themselves valid binding vectors, and when the subspace carries a distance under which nearby binding vectors are hard for the model to distinguish while far-away vectors are reliably distinguished. The property is a claim about the set of vectors that restore the binding of a [[Binding ID mechanism]] after the original binding has been erased.

```quote
section 4.1 shows that we can think of binding IDs as pairs of ID vectors, and that randomly chosen vectors do not function as binding IDs. We next investigate the geometric structure of valid binding vectors and find that linear interpolations or extrapolations of binding vectors are often also valid binding vectors. This suggests that binding vectors occupy a continuous binding subspace. We find evidence of a metric structure in this space, such that nearby binding vectors are hard for the model to distinguish, but far-away vectors can be reliably distinguished and thus used for the binding task.
```

## Remarks

The source says the geometry hints at attention heads that compare binding ID vectors, since an attention score is a quadratic form, but calls that a speculation rather than a measured circuit.
