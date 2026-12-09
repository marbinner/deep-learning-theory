---
type: result
summary: On six emergent few-shot BIG-Bench tasks the cross-entropy loss improves at model scales where the downstream metric is still near random, so the downstream metric masks improvements that the loss already shows.
rigor: empirical
provenance: published
source: "[[wei2022emergent]]"
locator: "Section 5.1 and Appendix A.1"
about: ["[[Emergent capabilities]]"]
shows: ["[[Emergent capabilities]]"]
uses: ["[[Emergent ability]]", "[[Power-law scaling of the test loss]]"]
unreported: [data, target, objective, algorithm, initialization]
architectures: ["[[Transformers]]"]
review: draft
---

For the six emergent few-shot BIG-Bench tasks the paper considers for LaMDA — modified arithmetic, IPA transliterate, word unscramble, and three classification tasks scored by accuracy (Figure 6 shows Logical arguments, Sports understanding and Figure of speech) — [[wei2022emergent]] plot the cross-entropy loss of the pre-trained models against training compute next to the downstream metric. On all six tasks, the loss falls at scales where the metric is close to random and does not improve: the models improve at the task in the sense of the loss, but the metric does not see it. The authors call this Outcome 2: the models do get better at the task, but the downstream metric does not reflect it, and there is some critical model scale where these improvements enable the metric to increase to above random. The same analysis does not explain why the metric is emergent or predict the scale at which emergence occurs.

```quote
Namely, cross-entropy loss improves even for small model scales where the downstream metrics (exact match, BLEU, and accuracy) are close to random and do not improve, which shows that improvements in the log-likelihood of the target sequence can be masked by such downstream metrics.
However, this analysis does not explain why downstream metrics are emergent or enable us to predict the scale at which emergence occurs.
```

## Method

Empirical. [[wei2022emergent]] plot, for the six emergent few-shot BIG-Bench tasks of LaMDA, the cross-entropy loss on the target sequence, computed under the same experimental setup as BIG-Bench, next to the downstream metric used in Figure 2 (exact match, BLEU, accuracy) over the same range of training FLOPs (Appendix A.1).

## Remarks

- This is the observation that motivated the metric account of emergence: an improvement the loss shows but the metric hides is exactly what a nonlinear or discontinuous metric would do to a smooth loss change, which is how [[schaeffer2023emergent]] formalize it.
- The loss improvement is not by itself proof that the ability is present at small scale: on the arithmetic tasks, [[schaeffer2023emergent]] show that with enough test data even the accuracy is above chance for every model, so the loss may be tracking an improvement in the per-token distribution that no exact-match metric can see until it is large.
- A second check in the paper weakens the metric story: on three emergent generative BIG-Bench tasks, the emergent behaviour appears under every BIG-Bench evaluation metric, including metrics that award partial credit (Appendix A.2 of [[wei2022emergent]]).