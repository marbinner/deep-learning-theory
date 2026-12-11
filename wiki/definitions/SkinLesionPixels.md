---
type: definition
kind: object
summary: A dataset of dermatoscopic images with continuous labels, whose training and out-of-distribution test sets were collected from patients in different countries.
axis: [data, target]
source: "[[kang2023deep]]"
locator: "Table 1 and Appendix B.1"
review: draft
---

**SkinLesionPixels** is a dataset of dermatoscopic images with continuous labels. The source's training set and out-of-distribution test set were collected from patients in different countries, so the shift between them is a change of the population photographed.

```quote
SkinLesionPixels consists of dermatoscopic images, where the training and OOD test datasets were collected from patients from different countries.
```

## Remarks

- The source lists it as a dataset with continuous labels, image inputs and a natural distribution shift (Table 1), and trains on it with the [[Gaussian negative log-likelihood]].
- The description above is the one the source of this page gives for the dataset; the wiki has no note of the paper that collected it, and so says nothing about its labels or how its images were chosen.
