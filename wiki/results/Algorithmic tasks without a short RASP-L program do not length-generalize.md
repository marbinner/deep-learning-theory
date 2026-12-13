---
type: result
summary: Decoder-only transformers trained from scratch on three algorithmic tasks without a short RASP-L program reach zero exact match on sequences ten tokens longer than those they were trained on.
rigor: empirical
provenance: published
source: "[[zhou2023what]]"
locator: "Section 4, Figure 1"
assumes: ["[[Training on shorter sequences than the test sequences]]", "[[Algorithmic reasoning tasks]]", "[[Trained by next-token prediction on task instances]]", "[[Trained to completion on the training distribution]]"]
uses: ["[[RASP-L program]]"]
architectures: ["[[Transformers]]"]
excludes: ["[[Length generalization (definition)]]"]
unreported: [initialization]
supports: ["[[RASP generalization conjecture]]"]
review: draft
---

Train a decoder-only transformer from scratch on each of three [[algorithmic reasoning tasks]] for which the paper could not write a short [[RASP-L program]] — copy with repeating tokens, addition, and parity — and evaluate it on instances ten tokens longer than the longest training instance: the exact-match accuracy is 0% on all three (Section 4, Figure 1 of [[zhou2023what]]). The paper trains its models to convergence on the training distribution where it can, and its Section 4.3 attributes the failure to operations that the tasks need and that RASP-L does not allow: index arithmetic and a carry propagated from the least to the most significant digit for addition, and a sequential pass over the bits for parity.

```quote
In this section, we experimentally evaluate $4$ tasks that have simple RASP-L programs and $3$ tasks that do not. We show that the tasks with simple RASP-L programs length-generalize well, while the remaining tasks length-generalize poorly. The four easy tasks we consider are: count, mode, copy with unique tokens, and sort. [...] The three hard tasks we consider are: copy with repeat tokens, addition, and parity.
```

## Method

The models, the training procedure and the evaluation are those of [[Algorithmic tasks with a short RASP-L program length-generalize]]: decoder-only transformers with learned positional embeddings trained from scratch with the autoregressive loss, with packed and shifted contexts at training, lengths drawn uniformly from 1 to the maximum training length, 20 seeds and the median reported. The three tasks are trained on the same lengths as the four that generalize, with the details in Appendix B.

## Remarks

- The paper later reports that changing the input and scratchpad format of addition and parity so that they have short RASP-L programs makes them generalize, and that a training distribution which samples carry chains of every length does the same for forward addition (Section 5.1). The failure is therefore a property of the task as presented, not of the architecture alone.
- The optimizer is AdamW with a cosine learning-rate schedule, and the weight decay and gradient clipping differ by task (Appendix B, Table 1). The wiki has no note for AdamW as a condition on the algorithm, so the optimizer is named here and the algorithm is not recorded as a condition.
- The initialization is not reported, so it is listed as unreported.
