---
type: result
summary: Writing the frequency of each token into the output on a scratchpad makes a decoder-only transformer generalize worse on the mode task than training without one.
rigor: empirical
provenance: published
source: "[[zhou2023what]]"
locator: "Section 5.2, Figure 4(c)"
assumes: ["[[Training on shorter sequences than the test sequences]]", "[[Algorithmic reasoning tasks]]", "[[Trained by next-token prediction on task instances]]", "[[Trained to completion on the training distribution]]"]
uses: ["[[RASP-L program]]"]
architectures: ["[[Transformers]]"]
unreported: [initialization]
review: draft
---

The mode task — output the token that occurs most often in the input — is one that a decoder-only transformer is naturally amenable to length-generalizing, as [[Algorithmic tasks with a short RASP-L program length-generalize]] reports and the paper itself puts it (Section 5.2). Add a scratchpad that writes the frequency of every token in ascending order before the answer, and the model performs significantly worse than without it on test sequences longer than the training sequences, both in exact match and in the accuracy of the final answer, and it converges more slowly during training (Section 5.2, Figure 4(c) and Figure 7(c) of [[zhou2023what]]). The paper's account is that the scratchpad is a harder task in RASP-L than the original: it requires sorting the frequencies and writing them as decimals.

```quote
However, although this scratchpad provides more supervision for what algorithm the model should learn, it is a more difficult task when considered in terms of RASP-L. [...] We show in Figure 4(c) that the scratchpad performs significantly worse than no scratchpad, both when measured on exact match and also on the accuracy of the final answer.
```

## Method

The model, the training procedure and the evaluation are those of [[Algorithmic tasks with a short RASP-L program length-generalize]]: a decoder-only transformer with learned positional embeddings trained from scratch with the autoregressive loss, on packed and shifted contexts, with lengths drawn uniformly from 1 to the maximum training length. The scratchpad lists each token of the input with its frequency, sorted by frequency, and the last token is the answer. The comparison is against the same model trained on the task without a scratchpad, in Figure 4(c), and the training curves are in Figure 7(c).

## Remarks

- The paper reports the same effect for a second scratchpad variant that lists the tokens in order of appearance rather than sorted (Appendix D.2).
- This is one task with one scratchpad, and the paper presents it as the case in which a scratchpad that seems natural to a person is a harder program for the model, not as a claim that scratchpads never help. The parity task of [[A scratchpad makes parity length-generalize]] is the opposite case.
- The optimizer is AdamW with a cosine learning-rate schedule (Appendix B, Table 1); the wiki has no note for AdamW as a condition on the algorithm, so the optimizer is named here and the algorithm is not recorded as a condition.
- The initialization is not reported, so it is listed as unreported.
