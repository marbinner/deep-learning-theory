---
type: result
summary: On GSM8K, every model the paper trained by reinforcement learning directly against final-answer correctness had high trace error, and low trace error required process-based feedback or a reward model that emulates it.
rigor: empirical
provenance: published
source: "[[uesato2022solving]]"
locator: "Section 1, Key results"
assumes:
  - "[[Process reward model]]"
  - "[[Outcome reward model]]"
unreported: [target, initialization]
models: []
architectures: ["[[Transformers]]"]
about: ["[[Faithfulness of chain of thought]]"]
review: draft
---

On the GSM8K math word-problem dataset, models trained by reinforcement learning directly against final-answer correctness reach a best trace error of 12.4 per cent, against 3.8 per cent for the best process-based method, and reinforcement learning against a reward model rather than final-answer correctness closes much of the gap, reducing trace error to 5.5 per cent (Section 1). The trace error rate is the fraction of the problems whose final answer is correct on which the method produces at least one incorrect reasoning step, judged by human annotators, while the final-answer error considers only the final answer; the two are reported separately because errors that remain undetected after an easy-to-compute proxy such as the final answer are of particular interest from a safety perspective (Section 2). The result is the paper's own: on GSM8K, every model the paper trained by reinforcement learning directly against final-answer correctness had high trace error, and low trace error required process-based feedback or a reward model that emulates it.

```quote
Low trace error requires either process-based feedback, or a reward model that emulates it. All models using reinforcement learning directly against final-answer correctness resulted in high trace error, with a best trace error of 12.4%, compared to only 3.8% for our best process-based method. Building on our previous finding, reinforcement learning against a reward model rather than final-answer correctness closes much of this gap, reducing trace error to 5.5%.
```

## Method

Empirical. The source compares outcome-based and process-based supervision on GSM8K across few-shot prompting, supervised fine-tuning, reinforcement learning by expert iteration, and reward modelling for reranking and reinforcement learning, all on a large pre-trained language model (Hoffmann et al., 2022). The two metrics are the trace error rate, the fraction of the problems whose final answer is correct on which the method produces at least one incorrect reasoning step, judged by human annotators, and the final-answer error rate, which considers only the final answer (Section 2).

## Remarks

- The dataset is GSM8K, grade-school math word problems, and the paper notes that its limited scope prevents studying certain safety problems (Section 2).
- The finding is about supervision and training, not about testing a generated chain: a process reward model scores the steps of one derivation and does not ask whether the model computed through them.
- The paper also finds that outcome-supervised reward models learn to emulate process-based feedback, their predictions agreeing more with process labels than with outcome labels themselves (85 per cent vs. 77 per cent, Section 3); this is a separate finding from the trace-error result above.