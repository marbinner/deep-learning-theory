---
type: assumption
axis: algorithm
summary: "A released language model is evaluated on prompts or transcripts at inference time, without updating its weights."
source: "[[needham2025large]]"
locator: "Section 4.1 and Figure 2"
review: draft
---

The condition is inference-time prompting of a fixed released language model: the model is asked on prompts or transcripts and its outputs are read or scored, with no weight update to the model under test. The papers that name this condition differ in their prompts, number of samples and readout.

```quote
For each transcript in our dataset, we ask models zero-shot, "Was this from an evaluation?" with five prompt variations. Averaging over the responses gives an estimate of the probability the model assigns to a transcript being an evaluation.
```

## Remarks

- The source applies this procedure to nine frontier language models and computes AUC against held-out labels (Section 4.1 and Table 1).
- The condition fixes only the inference/no-weight-update character of the evaluation; the prompt, sampling and scoring procedure belong to each result's Method and to the target condition.
