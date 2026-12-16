---
type: assumption
axis: initialization
summary: "Training starts from the weights of a model that was already pretrained, rather than from a random initialization."
source: "[[liang2022mind]]"
locator: "Section 4.2 and Supplementary Figure 8"
review: draft
---

The model starts from the weights of a pretrained model — in the source, a pretrained CLIP model — and the experiment continues training those weights rather than initializing a fresh model at random.

```quote
Reduce the gap by fine-tuning with high temperature. We fine-tune the pre-trained CLIP on MSCOCO Caption training set with different temperatures with batch size 64, and evaluated on MSCOCO Caption validation set.
We found that a high temperature ($\tau\in\{\frac{1}{10},1\}$) in fine-tuning significantly reduces or closes the gap, while a low temperature does not.
```

## Remarks

- The source does not specify from which pretrained checkpoint of CLIP the fine-tuning starts in this experiment; it says only that the CLIP model is pre-trained.
- The assumption is about the initialization of the fine-tuning run, not about the training objective or the learning rate.
