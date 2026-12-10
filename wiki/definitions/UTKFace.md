---
type: definition
kind: object
summary: A dataset of images of faces with continuous labels, whose out-of-distribution test sets the source builds by adding Gaussian blur to the input.
axis: [data, target]
source: "[[kang2023deep]]"
locator: "Table 1 and Appendix B.1"
review: draft
---

**UTKFace** is a dataset of images of faces with continuous labels; the source trains a model on it to predict age. Its out-of-distribution test sets are built by adding Gaussian blur of increasing strength to the input, so the shift is a corruption of the image rather than a new collection of faces.

```quote
UTKFace consists of images of faces, and we construct OOD test datasets by adding different levels of Gaussian blur to the input.
```

## Remarks

- The source lists it as a dataset with continuous labels, image inputs and a synthetic distribution shift (Table 1), and trains on it with the [[Gaussian negative log-likelihood]].
- Appendix A also evaluates a UTKFace model on impulse noise, and there the distance to the constant solution rises with the noise instead of falling, so the reversion fails for that corruption.
- The description above is the one the source of this page gives for the dataset; the wiki has no note of the paper that collected it, and so says nothing about how its images were chosen or labelled.
