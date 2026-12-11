---
type: conjecture
summary: The lost-in-the-middle effect is produced by the positional attention bias, the part of a model's attention that depends on where a document stands and not on its relevance.
status: open
provenance: published
source: "[[hsieh2024found]]"
locator: "Section 2.2"
assumes: ["[[Multi-document question answering]]"]
explains: ["[[Lost in the middle]]"]
architectures: ["[[Transformers]]"]
review: draft
---

In the decoder-only language models that show the lost-in-the-middle effect on [[multi-document question answering]], the effect is produced by [[positional attention bias]]: the attention that the model gives to the documents at the beginning and the end of the context, which it gives them whatever their relevance, dominates the attention it gives to a relevant document in the middle, so that the relevant document is not used in the answer.

```quote
From the above studies, we see that not only the model exhibits a U-shape positional attention bias, but this bias also correlates strongly with the model’s biased tendency in using documents placed at certain positions in forming its response. We thus conjecture that lost-in-the-middle happens because of the dominating force of positional bias.
```

## Remarks

The evidence that the authors give is correlational and interventional. The attention is U-shaped in position and the response depends on the document at the first position; documents in the half that receives more attention are the ones most likely to appear in the response, in 526 of 712 examples. Removing the estimated positional term from the attention raises the recall of the relevant document and improves the answers, which the authors present as support for the conjecture rather than as a proof of it. The paper names as a limitation that the bias may be more intricate than its additive model, and that it may be useful on some tasks.
