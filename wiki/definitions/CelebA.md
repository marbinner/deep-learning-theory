---
type: definition
kind: object
family: dataset
axis: [data, target]
summary: A dataset of face images, used in the source downsampled to 80 by 80 pixels as the distribution that a denoiser learns.
source: "[[kadkhodaie2024generalization]]"
locator: "Section 2.2 and Appendix A.1"
review: draft
---

**CelebA** is a dataset of face images. In the source it is downsampled to $80 \times 80$ pixels, and the model is trained to learn the density of these images, so the data and the target are the same.

```quote
For experiments shown in Figures 1, 2, 3 and 7, we use the CelebA dataset (Liu et al., 2015) downsampled to $80\times 80$ resolution.
```

## Remarks

- The source cites Liu et al. (2015) for the dataset; this note describes only how the source uses it.
- The source filters the dataset for duplicate images before splitting it into non-overlapping subsets (Appendix B.1), so a training image and a test image are not near-copies of each other.
