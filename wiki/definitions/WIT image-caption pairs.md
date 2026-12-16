---
type: definition
kind: object
summary: A dataset of image-caption pairs collected from Wikipedia whose captions are short and noisy.
axis: data
source: "[[herbst2026where]]"
locator: "Section 2, Datasets"
review: draft
---

**WIT image-caption pairs** are a dataset of image and caption pairs collected from Wikipedia, whose captions are short and noisy ([[herbst2026where]], Section 2). In the Platonic Representation Hypothesis protocol the evaluation sample consists of $1{,}024$ pairs, and vision and language representations are compared on those same pairs.

```quote
We evaluate alignment on image-text datasets with different caption properties: WIT (Srinivasan et al., 2021) with short and noisy captions from Wikipedia, CC3M (Sharma et al., 2018) with short and synthetically created DreamLIP captions (Zheng et al., 2024), COCO (Lin et al., 2014) with concise human-written captions, and DOCCI (Onoe et al., 2024) with long and fine-grained human-written captions.
```

## Remarks

- The source's protocol samples $1{,}024$ image-caption pairs and compares the $k=10$ nearest images in vision space with the nearest captions in language space ([[herbst2026where]], Section 2; [[groger2026revisiting]], Section 6.3).
- [[groger2026revisiting]] and [[you2026converges]] also use the 1,024-pair WIT subset of the same benchmark protocol.
