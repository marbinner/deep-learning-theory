---
type: definition
kind: object
summary: A dataset of image-caption pairs whose captions in this evaluation are short and synthetically created by DreamLIP.
axis: data
source: "[[herbst2026where]]"
locator: "Section 2, Datasets"
review: draft
---

**CC3M image-caption pairs** are a dataset of image and caption pairs whose captions in the evaluation of [[herbst2026where]] are short and synthetically created by DreamLIP (Section 2).

```quote
We evaluate alignment on image-text datasets with different caption properties: WIT (Srinivasan et al., 2021) with short and noisy captions from Wikipedia, CC3M (Sharma et al., 2018) with short and synthetically created DreamLIP captions (Zheng et al., 2024), COCO (Lin et al., 2014) with concise human-written captions, and DOCCI (Onoe et al., 2024) with long and fine-grained human-written captions.
```

## Remarks

- The source's protocol samples $1{,}024$ image-caption pairs per dataset and computes mutual $k$-nearest-neighbour alignment with $k=10$ ([[herbst2026where]], Section 2).
- The source attributes the dataset to Sharma et al. (2018) and the synthetic captions to Zheng et al. (2024); only the usage in the source's experiments is recorded here.
