---
type: assumption
summary: The weight matrices and the patch embedding of the vision transformer are initialized from a truncated normal distribution with standard deviation 0.02.
axis: initialization
source: "[[zhai2023stabilizing]]"
locator: "Table 13"
review: draft
---

The weight matrices and the patch embedding of the vision transformer are drawn at initialization from a truncated normal distribution with standard deviation 0.02, which is the initialization of the DeiT recipe that the source follows.

```quote
Table 13: Training hyperparameters comparison for supervised ViT-B/16. [...] Weight Init trunc_normal(.02) [...] Patcher Init trunc_normal(.02) [...] We provide weight and patcher initializations for the ViT-B/16 in Table 13
```

## Remarks

- The source reports the scheme for the ViT-B/16, ViT-L/16 and ViT-H/14 in its Table 13 and Table 14, and the value is the one of the DeiT column of Table 13, which is the recipe of the baseline that the source trains.
- The source states that the standard deviation of the initialization is the factor that influences training behaviour, and that its own reparameterization becomes less stable at a standard deviation of 0.01, so the value is part of the training recipe rather than an arbitrary detail.