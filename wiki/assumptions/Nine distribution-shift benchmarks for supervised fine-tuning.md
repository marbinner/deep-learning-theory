---
type: assumption
summary: Nine supervised transfer tasks in four groups, each with a source dataset and a shifted target dataset of the same classification labels or with spurious attributes.
axis: [data, target]
source: "[[lee2022surgical]]"
locator: "Section 2.1, Datasets; Appendix A.3"
review: draft
---

The experiments use nine real-world distribution shifts, grouped as follows.

- **Input-level shifts:** [[CIFAR-10]] to CIFAR-10-C and [[ImageNet]] to [[ImageNet-C]], where the target images are corrupted.
- **Feature-level shifts:** Living-17 and Entity-30, where source and target have the same classes but different subpopulations of the classes (for example, different subclasses of vegetables in Entity-30).
- **Output-level shifts:** CIFAR-Flip, where the target labels are the CIFAR-10 labels flipped by the map $y \mapsto 9 - y$; and Waterbirds and [[CelebA]], where the source labels are spuriously correlated with an attribute while the target is a balanced subset of the four label-attribute groups.
- **Natural shifts:** Camelyon17, medical images from different hospitals with differing collection and processing, and FMoW, satellite images of 62 building or land-use types with temporal and geographic subpopulation shifts.

```quote
We run experiments on nine real-world distribution shifts, categorized into input-level, feature-level, output-level, and natural shifts, with examples shown in Figure 1.
For more details about these datasets, see Appendix A.3.
```

## Remarks

- The dataset list and descriptions above are from Section 2.1 and Appendix A.3 of the source. The source uses the name “CIFAR-C” for CIFAR-10 to CIFAR-10-C.
- The condition is the benchmark suite as a whole; the source does not claim that every one of these shifts is a pure covariate shift with unchanged labels.
