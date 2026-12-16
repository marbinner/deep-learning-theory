---
type: assumption
summary: Training and test data from Waterbirds, CelebA and MultiNLI, split into groups by a label and a spuriously correlated attribute whose correlation holds in training but not at test time.
axis: [data, target]
source: "[[sagawa2020distributionally]]"
locator: "Section 1 and Section 2.1"
review: draft
---

The data are three group-shift classification benchmarks: [[Waterbirds]], [[CelebA]] and [[MultiNLI]]. Each has a target label and a spuriously correlated attribute that together define $G$ groups: bird type and background for Waterbirds, hair colour and gender for CelebA, and natural-language-inference label and presence of negation words for MultiNLI. The training distribution has unequal group sizes and a correlation between the attribute and the label, while the test distribution breaks that correlation. Every training example carries its group label $g$; the group label is used only for evaluation at test time.

```quote
Figure 1: Representative training and test examples for the datasets we consider. The correlation between the label $y$ and the spurious attribute $a$ at training time does not hold at test time.

We study group DRO in the context of overparameterized neural networks in three applications (Figure 1)—natural language inference with the MultiNLI dataset (Williams et al., 2018),
facial attribute recognition with CelebA (Liu et al., 2015),
and bird photograph recognition with our modified version of the CUB dataset (Wah et al., 2011).
```

> [!notation]
> - $G$ — the number of groups: four for Waterbirds and CelebA and six for MultiNLI.
> - $g$ — an index of a group.

## Remarks

- The source describes the groups and their sizes in Section 2.1: Waterbirds has $n = 4795$ training examples with $56$ in the smallest group, CelebA has $n = 162770$ training examples with $1387$ in the smallest group, and MultiNLI has $n = 206175$ training examples with $1521$ in the smallest group.
- The source's Waterbirds dataset is its own combination of bird photographs from CUB-200-2011 with backgrounds from Places (Section 2.1 and Appendix C.1); [[Waterbirds]] is planned as a dataset entry and is not yet written.
- The condition is joint on the data and the target because the group is defined by both the input attribute and the label. The correlation and group structure are specific to these benchmarks.
