---
type: definition
kind: procedure
summary: Adapting a pretrained model to a downstream task by fitting only a new linear head on frozen pretrained features.
axis: algorithm
source: "[[kumar2022fine]]"
locator: "Section 2"
review: draft
---

**Linear probing** keeps the pretrained feature extractor $\Phi_0$ fixed and fits only a linear head $v$ to the training data, by minimizing the training loss over $v$. No parameter of the extractor changes.

```quote
(i) linear probing where $B=B_{0}$ and the linear head is obtained by minimizing some loss (e.g., logistic loss for classification, squared loss for regression) on the training data
```

> [!notation]
> - $\Phi_0$ — the pretrained feature extractor.
> - $v$ — the linear head.

## Remarks

- The head of a [[Linear feature extractor with a linear head (definition)|linear feature extractor with a linear head]] is the last linear layer, which the paper calls the "head" throughout.
- Linear probing is a convex problem in linear regression, so gradient descent reaches its unique minimizer when the head is identifiable.