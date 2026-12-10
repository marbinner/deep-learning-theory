---
type: definition
kind: quantity
summary: The fraction of generated images that are closer to their nearest training image than one third of the distance to the second nearest.
source: "[[gu2025memorization]]"
locator: "Section 2"
review: draft
---

For a generated image, let $r_1$ be its Euclidean distance to the nearest training image and $r_2$ its distance to the second nearest. The image is a **memorized replica** if

$$r_1 < \frac{1}{3} r_2 .$$

The **memorization ratio** $\mathcal{R}_{\mathrm{mem}}$ is the fraction of generated images that are memorized replicas. The factor $1/3$ is an empirical threshold that the source adopts because it aligns with human perception of memorization.

```quote
To determine whether a generated image $x$ is a memorized replica from the training data $\mathcal{D}$, we adopt the criteria introduced in Yoon et al. (2023), which considers $x$ as memorized if its $\ell_{2}$ distance to the nearest neighbor is smaller than 1/3 of that to the second nearest neighbor in the training data. Here the factor 1/3 is an empirical threshold as it accurately aligns human perception of memorization (Yoon et al., 2023).
```

> [!notation]
> - $r_1$ — the distance from a generated image to its nearest training image.
> - $r_2$ — the distance from the same generated image to its second nearest training image.
> - $\mathcal{R}_{\mathrm{mem}}$ — the memorization ratio: the fraction of generated images that are memorized replicas.

## Remarks

- The ratio depends on the number of generated images and on the threshold $1/3$. The source generates 10,000 images and reports that the ratio varies little above that number (Appendix B).
- The source also reports an alternative memorization criterion in Appendix F and says the trends agree.
- A low ratio is evidence that the generated images are not near-copies of training images; it does not by itself show that the model has learned the true density.
