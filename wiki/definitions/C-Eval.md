---
type: definition
kind: object
family: benchmark
summary: "A Chinese evaluation suite of 13,948 four-choice examination questions in 52 disciplines at four difficulty levels, scored by accuracy."
source: "[[huang2023ceval]]"
locator: "Abstract, Section 1, Section 2 and Table 1"
measures: "The advanced knowledge and reasoning ability of a foundation model in a Chinese context: whether it answers four-choice examination questions from 52 disciplines at middle-school, high-school, college and professional levels, where a high score is meant to show such ability."
domain: [knowledge, reasoning, mathematics]
metric: "Accuracy over the four answer choices, with the answer extracted from the model's response by regular expressions; the test-split labels are private, and a user submits predictions to https://cevalbenchmark.com to obtain the test accuracy."
items: 13948
review: draft
---

**C-Eval** is a Chinese evaluation suite for foundation models: 13,948 four-choice multiple-choice examination questions from 52 disciplines, at four difficulty levels (middle school, high school, college and professional) ([[huang2023ceval]], Section 1 and Table 1). Each question has exactly four choices and one correct answer, a model answers it through prompting, and the score is the accuracy of the answers (Section 2.1 and Section 2.4). The questions are collected from mock examinations and small local examinations rather than the official national ones, and most are parsed from PDF or Microsoft Word documents and annotated by the authors, which the paper says is meant to reduce the risk that they were seen in pretraining (Section 2.1). Eight mathematics, physics and chemistry subjects of C-Eval form a separate benchmark, C-Eval Hard, which the paper describes as requiring advanced reasoning (Section 2.3).

```quote
we present C-Eval, the first comprehensive Chinese evaluation suite to thoroughly assess LLMs’ advanced knowledge and reasoning abilities in a Chinese context. C-Eval consists of 13948 multiple-choice exam questions spanning 52 diverse disciplines, ranging from humanities to science and engineering, as depicted in Figure 1. The questions are collected from four difficulty levels: middle school, high school, college, and professional tests. [...] Along with C-Eval, we introduce C-Eval Hard as an accompanied benchmark, a subset of particularly challenging subjects in C-Eval that demands highly advanced reasoning abilities to solve, such as advanced mathematics and college physics.
```

## Remarks

- The 13,948 questions are split into a development set of 260, a validation set of 1,346 and a test set of 12,342, and the development split has five exemplars per subject, annotated with explanations for few-shot chain-of-thought prompting (Table 1 and Section 2.2).
- The 52 subjects are grouped by topic into STEM with 4,495 questions, humanities with 2,676, social science with 2,845 and other areas with 3,932, and by difficulty into middle school with 1,409, high school with 1,594, college with 6,249 and professional with 4,696 (Table 1).
- C-Eval Hard holds eight subjects: advanced mathematics, discrete mathematics, probability and statistics, college chemistry, college physics, high school mathematics, high school chemistry and high school physics (Section 2.3).
- The paper evaluates eleven models in zero-shot and five-shot answer-only settings and nine of them in a five-shot chain-of-thought setting, reducing the number of exemplars where the five-shot prompt would exceed a model's context length, and excluding Bloomz-mt and Chinese-Alpaca-13B from the chain-of-thought setting because they could not produce valid reasoning (Section 3.1 and Section 3.3). GPT-4 is the only one above 60% average accuracy on C-Eval, at 66.4% zero-shot and 68.7% five-shot answer-only, and reaches 53.3% zero-shot answer-only on C-Eval Hard (Tables 3, 4 and 6).