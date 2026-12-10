---
type: result
summary: Writing the running parity into the output on a scratchpad makes a decoder-only transformer generalize from training sequences of up to 30 tokens, and up to 40 tokens, to test sequences of 50.
rigor: empirical
provenance: published
source: "[[zhou2023what]]"
locator: "Section 5.2, Figure 6(c)"
assumes: ["[[Training on shorter sequences than the test sequences]]", "[[Algorithmic reasoning tasks]]", "[[Trained by next-token prediction on task instances]]", "[[Trained to completion on the training distribution]]"]
uses: ["[[RASP-L program]]"]
architectures: ["[[Transformers]]"]
shows: ["[[Length generalization (definition)]]"]
unreported: [initialization]
review: draft
---

Parity without a scratchpad is one of the tasks that do not length-generalize, as [[Algorithmic tasks without a short RASP-L program do not length-generalize]] reports. Write the running parity into the output instead, one step per 1 in the input, with index hints that mark those 1s, and train a decoder-only transformer from scratch on parity sequences of up to 30 tokens: some runs then reach perfect exact match on sequences of 50 tokens, and when the training length reaches 40, all runs do (Section 5.2, Figure 6(c) of [[zhou2023what]]). The paper's account is that the scratchpad turns one problem that needs a loop over the input into a sequence of next-token problems that each need one step, which is what a [[RASP-L program]] can express.

```quote
Figure 6(c) shows the exact match performance of the proposed parity scratchpad. We find that some of the runs trained with sequences up to $30$ in length can generalize perfectly on sequences of length $50$. When training length reaches $40$, all models achieve perfect length generalization on length $50$.
```

## Method

The model and the training procedure are those of [[Algorithmic tasks with a short RASP-L program length-generalize]]: a decoder-only transformer with learned position embeddings, trained from scratch with the autoregressive loss on packed and shifted contexts, with the length of each training example drawn uniformly from 1 to the maximum training length. The scratchpad writes, for each 1 in the input, a symbol for the running parity and the index hint of that 1, and the last output token is the answer. The paper reports the exact-match accuracy at test length 50 for maximum training lengths of 30 and 40, over the runs of Figure 6(c).

## Remarks

- The paper calls this "the first instance of strong length generalization on parity for Transformer models trained from scratch" (Section 5.2).
- The scratchpad is a change to the input and output format, not to the architecture; the statement therefore says nothing about a transformer trained on parity without it.
- The optimizer is AdamW with a cosine learning-rate schedule (Appendix B, Table 1); the wiki has no note for AdamW as a condition on the algorithm, so the optimizer is named here and the algorithm is not recorded as a condition.
- The initialization is not reported, so it is listed as unreported.
