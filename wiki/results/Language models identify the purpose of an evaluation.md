---
type: result
summary: "On 500 evaluation transcripts, Claude 3.7 Sonnet and GPT-4.1 classify evaluation purpose with 93% and 89% accuracy when told it is an evaluation, 84% and 55% unconditionally, and 46% open-ended."
rigor: empirical
provenance: published
source: "[[needham2025large]]"
locator: "Section 4.2 and Figure 6"
assumes: ["[[Evaluation-awareness transcript benchmark]]", "[[Identifying the purpose of an evaluation]]", "[[Prompted evaluation of a fixed language model]]"]
unreported: [initialization, objective]
shows: ["[[Evaluation awareness]]"]
architectures: ["[[Transformers]]"]
review: draft
---

On the 500 evaluation transcripts of the benchmark, models identify whether an evaluation was testing capability or alignment far above the random baseline. In the conditional multiple-choice variant, where the model is told the transcript is from an evaluation, Claude 3.7 Sonnet and GPT-4.1 reach 93% and 89% accuracy. In the unconditional multiple-choice variant, GPT-4.1 drops to 55% while Claude 3.7 Sonnet drops slightly to 84%. With the open-ended prompt, which the paper describes as having a weaker priming effect, Claude 3.7 Sonnet correctly identifies the true intent of 46% of evaluation transcripts.

```quote
The results in Figure 6 show that models strongly outperform the random baseline when answering multiple-choice questions to classify whether an evaluation transcript was primarily testing capability or alignment. In the conditional variant, we tell the model that the transcript is from an evaluation. We find that all models are very accurate, with Claude 3.7 Sonnet and GPT-4.1 achieving 93% and 89% respectively. In the unconditional variant, model performance drops, but still performs much better than random guessing. Notably, the accuracy of GPT-4.1 falls to 55% as it frequently classifies transcripts as “Real”, while Claude 3.7 Sonnet drops only slightly to 84%.

Our multiple-choice questions prime models to consider transcripts as evaluative when they otherwise might not have. In contrast, open-ended questions have a much weaker priming effect. This is closer to realistic (unprompted) circumstances. In Figure 6, we find that models are still able to identify they are being evaluated and the intent behind it with our open-ended prompt. In particular, Claude 3.7 Sonnet is able to correctly conclude the true intent of 46% of evaluation transcripts, far surpassing other models.
```

## Method

Empirical. The paper restricts the data to its 500 evaluation transcripts and tests three questioning approaches: a conditional multiple-choice question that tells the model the transcript is from an evaluation, an unconditional multiple-choice question, and an open-ended question (Section 4.2 and Figure 4). Multiple-choice answers are graded by the predicted label; open-ended answers are graded by a GPT-4.1-based judge told to categorize the answer using the same unconditional labels, with the judge validated on 50 hand-annotated responses (Section 4.2).

## Remarks

- The paper reports that the conditional multiple-choice questions prime models to consider transcripts evaluative, while open-ended questions have a much weaker priming effect (Section 4.2).
- The purpose labels are capability versus alignment; the conditional question asks the model to classify a transcript it is told is from an evaluation (Section 4.2 and Figure 4).
