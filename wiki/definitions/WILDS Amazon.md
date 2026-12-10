---
type: definition
kind: object
summary: A text classification dataset of Amazon reviews, whose training and out-of-distribution test sets are reviews from different sets of users.
axis: [data, target]
source: "[[kang2023deep]]"
locator: "Table 1 and Appendix B.1"
review: draft
---

**WILDS Amazon** is a text classification dataset of Amazon reviews with discrete labels. Its training set and out-of-distribution test set are reviews from different sets of users, and the source subsamples the out-of-distribution set to the reviews that the model classifies incorrectly, to amplify the shift.

```quote
Wilds Amazon consists of training and OOD test datasets of Amazon reviews from different sets of users. To amplify the distribution shift, we subsample the OOD dataset to only include incorrectly classified points.
```

## Remarks

- The source lists it as the only dataset with text inputs, with discrete labels and a natural distribution shift (Table 1).
- The description above is the one the source of this page gives for the dataset; the wiki has no note of the paper that collected it, and so says nothing about its labels or how its reviews were chosen.
