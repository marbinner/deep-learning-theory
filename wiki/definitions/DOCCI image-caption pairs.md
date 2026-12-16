---
type: definition
kind: object
summary: A dataset of image-caption pairs with long, fine-grained captions written by humans.
axis: data
source: "[[herbst2026where]]"
locator: "Section 2, Datasets"
review: draft
---

**DOCCI image-caption pairs** are a dataset of image-caption pairs with long and fine-grained captions written by humans ([[herbst2026where]], Section 2). The experiments of the source also use shortened versions of the DOCCI captions produced by prompting a language model to summarize each caption to 10%, 25%, 50% or 75% of its original length.

```quote
We evaluate alignment on image-text datasets with different caption properties: WIT (Srinivasan et al., 2021) with short and noisy captions from Wikipedia, CC3M (Sharma et al., 2018) with short and synthetically created DreamLIP captions (Zheng et al., 2024), COCO (Lin et al., 2014) with concise human-written captions, and DOCCI (Onoe et al., 2024) with long and fine-grained human-written captions.
```

## Remarks

- The source describes the shortened DOCCI variants, keeping the underlying images fixed while varying caption detail ([[herbst2026where]], Sections 2 and 3.3).
- The paper attributes the dataset to Onoe et al. (2024); only the usage in the source's experiments is recorded here.
