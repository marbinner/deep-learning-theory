---
type: result
summary: Llama-1 models finetuned on question-answer instructions in one order answer held-out pairs at above 80% accuracy in that order and below 7% when the instruction order is reversed.
rigor: empirical
provenance: published
source: "[[berglund2023reversal]]"
locator: "Experiment 3, Section 2.3, Figure 6"
about: ["[[Reversal curse]]"]
assumes: ["[[Autoregressive next-token objective]]"]
unreported: [data, target, initialization, algorithm, regime]
models: []
architectures: ["[[Transformers]]"]
shows: ["[[Reversal curse]]"]
review: draft
---

Llama-1 models of 7B, 13B and 30B are finetuned on 1100 question-answer pairs presented as instructions in one of two orders — `Answer <question> with <answer>` (QuestionToAnswer) or `Answer with <answer> when you see <question>` (AnswerToQuestion) — and tested on held-out pairs by prompting `Q: <question> A:`. All models achieve accuracy above 80% on the order they were trained on and below 7% on the reversed order, which the paper says is likely random chance.

```quote
All Llama-1 models achieve an accuracy of above 80% for the QuestionToAnswer set and an accuracy below 7% for the AnswerToQuestion set. The accuracy for the AnswerToQuestion set is likely due to random chance, indicating that models did not learn to associate the answers to the questions they were trained on. As in Experiment 1, we see strong generalization when the direction is preserved and none when it is reversed.
```