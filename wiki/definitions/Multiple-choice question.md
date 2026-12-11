---
type: definition
kind: object
axis: [data, target]
summary: A question with a fixed list of answer options, one of which is correct, where the model answers by naming one option.
review: draft
---

A **multiple-choice question** is a question together with a fixed list of answer options, each labelled by a letter or a short string, exactly one of which is correct. The input is the question and its options; the target is the option that is correct; and the model answers by naming one option, usually by its label. The number of options is part of the question, and it may differ from one task to another.

The condition fixes the data and the target together, because the options are part of the input and the correct option is the target. It says nothing about how the options are ordered, how the question is phrased, or what else the prompt contains.

## Remarks

- The benchmarks of this page are sets of such questions. [[lanham2023measuring]] use eight, among them [[AI2 Reasoning Challenge|ARC]] Challenge, ARC Easy, AQuA, HellaSwag, LogiQA, MMLU, OpenBookQA and TruthfulQA (Section 2.1); [[turpin2023language]] use 13 tasks of BIG-Bench Hard, a set of 23 multiple-choice tasks (Section 3.1); and [[chen2025reasoning]] use questions from MMLU and GPQA (Section 2.2).
- An option is a short string chosen from a fixed list, so a task whose answer is free text is not a multiple-choice question.
- The condition is weaker than [[Multiple-choice question with a hint]], which adds a feature of the prompt that points to one option.
