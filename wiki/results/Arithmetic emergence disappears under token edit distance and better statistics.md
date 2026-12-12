---
type: result
summary: On two arithmetic tasks of the InstructGPT/GPT-3 family, the apparent emergent ability under accuracy becomes smooth under the linear token edit distance, and with more test data every model has above-chance accuracy.
rigor: empirical
provenance: published
source: "[[schaeffer2023emergent]]"
locator: "Section 3 and Figures 3 and 4"
about: ["[[Emergent capabilities]]"]
uses: ["[[Emergent ability]]", "[[Cross-entropy loss]]"]
assumes: ["[[Two-shot multiplication and addition tasks]]", "[[Target strings of one to five digits]]"]
unreported: [objective, algorithm, initialization]
architectures: ["[[Transformers]]"]
review: draft
---

On 2-shot 2-digit multiplication and 2-shot 4-digit addition, the [[InstructGPT]]/GPT-3 family displays an apparent emergent ability under accuracy: performance is near zero until the target string reaches 4 or 5 digits, then jumps. Changing the metric to token edit distance while keeping the models' outputs fixed makes performance on the same outputs improve smoothly, continuously and predictably with scale, and under token edit distance, increasing the target length from 1 to 5 digits decreases performance in an approximately quasi-linear manner. Generating additional test data raises the resolution of the measurement: all models in the family, including the smaller ones, achieve above-chance accuracy on both tasks, and the accuracy falls approximately geometrically with the target string length, as the metric model predicts. The near-zero plateau under accuracy is thus in part a limit of how finely the smaller models were measured.

```quote
On both arithmetic tasks, the GPT family displays emergent abilities if the target has 4 or 5 digits and if the metric is Accuracy (Fig. 3, top) [3, 8, 33]. However, if one changes from nonlinear Accuracy to linear Token Edit Distance while keeping the models’ outputs fixed, the family’s performance smoothly, continuously and predictably improves with increasing scale (Fig. 3, bottom). [...] In order to accurately measure models’ accuracy, we increased the resolution by generating additional test data, and found that on both arithmetic tasks, all models in the InstructGPT/GPT-3 family achieve above-chance accuracy (Fig. 4). [...] We also observe that as the target string length increases, the accuracy falls approximately geometrically with the length of the target string, confirming the second half of our third prediction.
```

## Method

Empirical. [[schaeffer2023emergent]] query the publicly available InstructGPT/GPT-3 models on 2-shot 2-digit multiplication and 2-shot 4-digit addition, with targets of 1 to 5 digits, score the same outputs under both accuracy and token edit distance, and re-measure accuracy on a larger test set so that the accuracy of the smaller models is estimated more finely (Section 3).

## Remarks

- The token edit distance is a linear metric: it changes the score without changing the model outputs, so the change of curve cannot come from the models.
- The accuracy under the better statistics is not zero at small scale: an ability that was called absent from the smaller models was present, at a level too small for the original test set to see.
- The first and third predictions of [[schaeffer2023emergent]] are confirmed: changing to a linear metric removes the jump on the same outputs, and the accuracy falls approximately geometrically with the target length, as the per-token error rate predicts under a metric that needs every token correct.