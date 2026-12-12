---
type: result
summary: The base model MPT-30B and its instruction-tuned version MPT-30B-Instruct both show the U-shaped curve, so instruction fine-tuning does not remove it.
rigor: empirical
provenance: published
source: "[[liu2024lost]]"
locator: "Section 4.3, Figure 10"
assumes: ["[[Multi-document question answering]]"]
unreported: [objective, initialization, algorithm]
about: ["[[Lost in the middle]]"]
architectures: ["[[Transformers]]"]
review: draft
---

On [[multi-document question answering]], both MPT-30B and MPT-30B-Instruct show the U-shaped curve: accuracy is highest with the answering document at the very beginning or the very end of the context, and lower in the middle. The instruction-tuned model is more accurate at every position, and the difference between its best and worst position is about 4 percentage points, against nearly 10 for the base model.

```quote
Figure 10 compares the multi-document QA performance of MPT-30B and MPT-30B-Instruct as a function of the position of the relevant information in the input context. Surprisingly, we see that both MPT-30B and MPT-30B-Instruct exhibit a U-shaped performance curve, where performance is highest when relevant information occurs at the very beginning or very end of the context. Although the absolute performance of MPT-30B-Instruct is uniformly higher than that of MPT-30B, their overall performance trends are similar. We also observe that instruction fine-tuning slightly reduces the worst-case performance disparity from nearly 10% between the base model best- and worst-case performance to around 4%.
```

## Method

MPT-30B-Instruct is MPT-30B after supervised fine-tuning on a dataset of instructions and responses. Both are evaluated on the multi-document task of the other experiments, with the same experimental setup.

## Remarks

The paper reports this comparison as evidence that the instruction fine-tuning is not necessarily what produces the curve. It adds that prior work found models biased towards recent tokens when predicting the next word of contiguous text, while its own results show models using the beginning of an instruction-formatted context.
