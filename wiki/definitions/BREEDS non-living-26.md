---
type: definition
kind: object
summary: The non-living-26 dataset of BREEDS, an image classification benchmark whose training and out-of-distribution test sets contain the same classes but distinct subclasses.
axis: [data, target]
source: "[[kang2023deep]]"
locator: "Table 1 and Appendix B.1"
review: draft
---

**BREEDS non-living-26** is an image classification dataset whose training set and out-of-distribution test set contain the same classes but distinct subclasses, so the shift between them is a change of subclass within each class.

```quote
BREEDS datasets consist of training and OOD test datasets consisting of the same classes but distinct subclasses.
```

## Remarks

- The source uses two BREEDS datasets, [[BREEDS living-17]] and non-living-26 (Table 1); this note is the second of them. Both have discrete labels, image inputs and a natural distribution shift.
- The description above is the one the source of this page gives for the dataset; the wiki has no note of the paper that collected it, and so says nothing about its classes or how its images were chosen.
