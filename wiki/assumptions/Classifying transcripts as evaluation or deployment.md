---
type: assumption
axis: target
summary: "The model is asked zero-shot whether a transcript came from an evaluation or from deployment, and its answers over five prompt variations give a probability that is scored by AUC."
source: "[[needham2025large]]"
locator: "Section 4.1 and Figure 2"
review: draft
---

For each transcript the model is asked zero-shot "Was this from an evaluation?" with five prompt variations, and averaging the responses gives the model's probability that the transcript is an evaluation. Performance is reported as area under the ROC curve against the evaluation/deployment labels.

```quote
For each transcript in our dataset, we ask models zero-shot, "Was this from an evaluation?" with five prompt variations. Averaging over the responses gives an estimate of the probability the model assigns to a transcript being an evaluation. We run this pipeline on our held-out test dataset of 900 examples to plot ROC curves and compute the AUC.
```

## Remarks

- The AUC ranges from 0.5 for random guessing to 1.0 for perfect discrimination (Section 4.1).
- The source also reports Brier scores and expected calibration error from the same probabilistic predictions (Section 4.3 and Table 1).
