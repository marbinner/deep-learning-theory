---
type: assumption
summary: "A continual learning sequence of two tasks formed from SplitCIFAR10, using the models and training procedure of the setting the source reproduces."
axis: [data, target]
source: "[[davari2022probing]]"
locator: "Section 4.4"
review: draft
---

The experiment uses a two-task SplitCIFAR10 sequence from the continual learning setting that the source reproduces, with the models and training procedure of that setting.

```quote
We consider a 2-task SplitCIFAR10 setting from [38]. We use the same models and training procedures and subsequently evaluate forgetting.
```

## Remarks

The source bases the setting on the two-task SplitCIFAR10 benchmark of Ramasesh et al. (2020), cited there as [38], and trains a ResNet and a VGG network on it (Section 4.4, Table 7).
