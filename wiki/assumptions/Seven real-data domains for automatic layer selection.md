---
type: assumption
summary: Seven of the nine supervised distribution-shift tasks are used to compare automatic methods for choosing which layers to tune.
axis: [data, target]
source: "[[lee2022surgical]]"
locator: "Section 4, Section 4.1 and Section 2.1"
review: draft
---

The automatic-selection experiments use the seven non-natural tasks of [[Nine distribution-shift benchmarks for supervised fine-tuning]]: CIFAR-10 to CIFAR-10-C, ImageNet to ImageNet-C, Living-17, Entity-30, CIFAR-Flip, Waterbirds and [[CelebA]].

```quote
We evaluate their fine-tuning performance versus full fine-tuning and another prior method on the $7$ real-data domains introduced in Section 2.1.
We also analyze performance on the synthetic distribution shifts introduced in Section 3.3.
```

## Remarks

- The source's Table 4 reports these seven tasks by the column names CIFAR-C, IN-C, Living-17, Entity-30, CIFAR-F, Waterbirds and CelebA.
- The natural shifts Camelyon17 and FMoW appear in the block comparison of Section 2.1 but not in the seven-task automatic-selection comparison of Table 4.
