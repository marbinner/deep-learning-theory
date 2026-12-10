---
type: assumption
summary: The training set has many image classes, each occurring rarely, so that the marginal distribution over classes has a long tail.
axis: data
source: "[[chan2022data]]"
locator: "Section 3.1"
review: draft
---

The training set is drawn from a large number of image classes, so that each class occurs rarely and the marginal distribution over classes has a long tail. The source states this condition as a large vocabulary — "the importance of having a long tail in the distribution, or a large vocabulary" — and reads the long tail of rare classes as what induces in-context learning.

```quote
This accords with our hypothesis about the importance of having a long tail in the distribution, or a large vocabulary.
```

## Remarks

- The source varies the number of classes from 100 to 1600, and to 12800 by rotating and flipping the Omniglot images, keeping the degree of burstiness fixed at $0.9$ (Section 3.1); this sweep is how the source tests the condition, not the condition itself.
- The condition is about rarity, not about the shape of the class distribution: a uniform distribution over many classes meets it, and so does a skewed one. The source varies the skew separately, in Section 3.2.
- The source controls for the number of exposures to each class: even controlling for it, the model trained with 1600 classes is much slower to reach the same in-weights learning as the one trained with 100 (Section 3.1).
- The findings of [[chan2022data]] need this condition and [[Bursty training sequences]] together: neither alone makes in-context learning emerge.
