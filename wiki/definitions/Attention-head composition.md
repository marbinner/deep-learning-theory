---
type: definition
kind: property
summary: A head composes with an earlier head when one of its projections reads a subspace of the residual stream that the earlier head wrote, in one of three kinds.
source: "[[elhage2021mathematical]]"
locator: "Three Kinds of Composition"
architectures: ["[[Transformers]]"]
review: draft
---

Attention heads **compose** when a matrix of a later head reads a subspace of the residual stream that an earlier head wrote. There are three kinds, named for the projection of the later head that does the reading:

- **Query composition**: its query projection reads that subspace, so the attention pattern of the later head depends on what the earlier head moved.
- **Key composition**: its key projection reads that subspace, so where the later head attends depends on what the earlier head moved.
- **Value composition**: its value projection reads that subspace, so what the later head moves when it attends depends on what the earlier head moved.

Query and key composition change the attention pattern of the later head and let it express much more complex patterns. Value composition changes only what information is moved; the two heads then act as one unit, a virtual attention head.

```quote
Composition of attention heads greatly increases the expressivity of transformers. There are three different ways attention heads can compose, corresponding to keys, queries, and values. Key and query composition are very different from value composition.
```

## Remarks

- Composition is a property of a pair of heads, not a property that a head has on its own: the same head can be read by one later head through its keys and by another through its values.
- The source intends to measure the composition of two heads by the Frobenius norm of the product of the relevant matrices, divided by the norms of the matrices, with the value expected for random matrices subtracted, but reports after publication that its library computed a different quantity. The corrected diagram shows more attention-head composition in the two-layer model than the first one did (Correction: Attention Head Composition Diagram).
- The definition is not a claim that a head uses the subspace: the source checks composition in a model, and the check is a measurement of the weights.