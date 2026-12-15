---
type: assumption
summary: The sentence encoder is trained by a contrastive loss on mini-batches drawn from one task at a time, with task-specific instructions in the inputs.
axis: objective
source: "[[min2024data]]"
locator: "Section 4.1, Eq. (3)"
review: draft
---

The model is trained by multi-task contrastive learning on sentence pairs with task-specific instructions. Every mini-batch contains instances from one task only, so in-batch negatives are from the same task; the loss compares each query's representation to the positive and negative sentence representations with a softmax over the batch and a temperature.

```quote
Next, we split the processed datasets into multiple mini-batches, and guarantee that all the in-batch instances come from the same task.
Such a way avoids the possible cross-task interference when using in-batch negatives for contrastive learning.
Thus, we leverage the following loss function:
```

## Remarks

- The source's loss is written in Eq. (3) with the representations of query, positive and negative sentences and a temperature; this note records its structure and leaves the formula in the source.
