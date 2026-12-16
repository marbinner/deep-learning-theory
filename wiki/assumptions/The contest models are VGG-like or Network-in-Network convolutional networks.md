---
type: assumption
summary: "The contest models are convolutional networks of two architectural types: VGG-like models for Task1 and stacked 1x1 convolutional, Dense-like models for Task2."
axis: architecture
source: "[[martin2021postmortem]]"
locator: "Section 2, Models from a contest"
review: draft
---

The corpus of pretrained models from the deep-learning contest consists of approximately 150 computer-vision models of two architectural types: 96 VGG-like models trained on CIFAR-10 (Task1) and 54 models with stacked `Conv2D(N,M,1,1)` layers of width 512 trained on SVHN (Task2). The models are partitioned into subgroups of fixed depth; within each subgroup the weight matrices may still differ in shape, for example $256\times 256$ or $512\times 512$ (Section 2, Table 4).

```quote
The approximately 150 CV models were organized into two architectural types, VGG-like models and Network-in-Network models, each with several sub-groups,
trained with different batch sizes, dropout, and weight decay.
```

## Remarks

- The assumption fixes the architecture of the contest corpus, not the depth of a single model: depth varies across subgroups, and the results about the contest compare subgroups of fixed depth with one another.
