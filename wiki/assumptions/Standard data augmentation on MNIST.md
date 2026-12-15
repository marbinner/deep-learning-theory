---
type: assumption
summary: Training examples are randomly cropped and horizontally flipped, with the label kept; a fabricated control instead randomly permutes the pixels of each image.
axis: data
source: "[[zhang2024if]]"
locator: "Section 5, Figure 2"
review: draft
---

The standard augmentation applies a random crop and a random horizontal flip to each training image, keeping the label. The fabricated control applies the same random pixel permutation to the images of the training dataset, destroying the low-level features present in the data-generating distribution.

```quote
The plots of the last three columns in Figure 2 clearly illustrate such situations. Figure 2(d) shows that, compared to Figure 2(c), the standard DA, which makes use of the invariances inherent in the data-generating distribution, induces a CPE on the Gibbs loss. Thus, the condition in Eq. (10) holds by definition. On the other hand, Figure 2(e) uses a fabricated DA, where the same permutation is applied to the pixels of the images in the training dataset, which destroys low-level features present in the data-generating distribution. In this case, the gradient of the Gibb loss is positive, and Eq. (10) holds in the opposite direction. These findings align perfectly with the explanations provided above.
```

## Remarks

- The figure labels the two settings as random crop and horizontal flip, and pixels randomly shuffled (Figures 2 and 3).
- The paper argues that standard augmentation creates a cold posterior effect because it conveys information about the data-generating process, while pixel permutation does not.
