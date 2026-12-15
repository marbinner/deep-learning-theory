---
type: assumption
summary: The Jacobian evaluation uses 200 NaturalQuestions multi-document question answering sequences of 2,048 tokens plus chunked 300-token excerpts, and early training uses the first 60 NaturalQuestions validation examples with 10 held out.
axis: data
source: "[[chowdhury2026lost]]"
locator: "Section 6 and Appendix G"
review: draft
---

The data are 200 distinct sequences from the [[Natural Questions|NaturalQuestions]] multi-document question answering dataset, each formatted to a context window of 2,048 tokens, together with a chunked condition of 300-token excerpts from distinct NaturalQuestions documents concatenated with no separator tokens and with chunk boundaries aligned at fixed positions (0, 300, 600, and so on) across all 200 sequences. The early-training check streams the NaturalQuestions validation set, buffers its first 60 examples, uses examples 0–49 as the training pool, and holds out examples 50–59 for evaluation.

```quote
We average the
Jacobian norm across 200 distinct sequences from the NaturalQuestions
(NQ) multi-document QA dataset [9], each formatted to a
context window of $L=2048$ tokens.

To test whether the pretrained model’s Jacobian spikes reflect learned
detection of content discontinuities, we additionally evaluate on
chunked sequences: 300-token excerpts from distinct NQ documents
concatenated with no separator tokens, with chunk boundaries aligned at
fixed positions (0, 300, 600, …) across all 200 sequences (full
details in Appendix G). If the spikes are learned
boundary detectors, they should appear at regular 300-token intervals
in the chunked condition for the pretrained model but not at
initialization.
[...]
We stream the NaturalQuestions (NQ) validation set and buffer the first
60 examples. Examples 0–49 form the training pool; examples 50–59 are
held out for evaluation and are never seen during training.
```

## Remarks

The 200 sequences are the evaluation data for the input-output Jacobian norm at initialization and after pretraining, in both the plain and chunked conditions. The 60-example validation split is the data of the 100-step early-training experiment, whose objective and optimizer are [[Cross-entropy of the next token|cross-entropy of the next token]] and [[AdamW]]. The source does not report the data on which the pretrained checkpoint was trained.
