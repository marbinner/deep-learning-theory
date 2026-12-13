---
type: result
summary: Decoder-only transformers trained from scratch on four algorithmic tasks with a short RASP-L program reach 96 to 100 per cent exact match on sequences ten tokens longer than those they were trained on.
rigor: empirical
provenance: published
source: "[[zhou2023what]]"
locator: "Section 4, Figure 1"
assumes: ["[[Training on shorter sequences than the test sequences]]", "[[Algorithmic reasoning tasks]]", "[[Trained by next-token prediction on task instances]]", "[[Trained to completion on the training distribution]]"]
uses: ["[[RASP-L program]]"]
architectures: ["[[Transformers]]"]
shows: ["[[Length generalization (definition)]]"]
unreported: [initialization]
supports: ["[[RASP generalization conjecture]]"]
review: draft
---

Train a decoder-only transformer from scratch on each of four [[algorithmic reasoning tasks]] for which the paper writes a short [[RASP-L program]] — count, mode, copy with unique tokens, and sort — and evaluate it on instances ten tokens longer than the longest training instance: the exact-match accuracy is 100% on count and on mode, and 96% on copy with unique tokens and on sort (Section 4, Figure 1 of [[zhou2023what]]). The four tasks are the ones the paper says it can solve with a short program in RASP-L, the restricted language whose programs compile into transformer weights.

```quote
In this section, we experimentally evaluate $4$ tasks that have simple RASP-L programs and $3$ tasks that do not. We show that the tasks with simple RASP-L programs length-generalize well, while the remaining tasks length-generalize poorly. The four easy tasks we consider are: count, mode, copy with unique tokens, and sort. [...] The three hard tasks we consider are: copy with repeat tokens, addition, and parity.
```

## Method

The models are decoder-only transformers with learned positional embeddings, trained from scratch with the standard autoregressive loss on all tokens including the prompt. At every step the context window is packed with independent samples and shifted at random, and the length of each training example is drawn uniformly from 1 to the maximum training length; at test time the examples are not packed. Each experiment is run with 20 seeds and the median is reported, and the models are trained to convergence on the training distribution where possible (Sections 4.1 and Appendix B).

## Remarks

- The maximum training length differs by task and is given in Appendix B: the count task is trained on lengths up to 50 and evaluated up to 150, the others on shorter instances.
- The paper's claim is that these four tasks have short RASP-L programs, not that this is the only property that separates them from the three that fail; the conjecture of [[RASP generalization conjecture]] names the three conditions it believes are jointly responsible.
- The optimizer is AdamW with a cosine learning-rate schedule, and the weight decay and gradient clipping differ by task (Appendix B, Table 1). The wiki has no note for AdamW as a condition on the algorithm, so the optimizer is named here and the algorithm is not recorded as a condition.
- The initialization is not reported, so it is listed as unreported.
