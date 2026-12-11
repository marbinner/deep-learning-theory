---
type: definition
kind: object
family: benchmark
aliases: [MMLU Pro]
summary: "A benchmark of 12,032 questions in 14 academic disciplines, built mainly from MMLU with harder, reasoning-focused questions and up to ten answer options."
source: "[[wang2024mmlu]]"
locator: "Abstract and Section 3.1"
built-from: "[[MMLU]]"
measures: "How well a language model answers challenging, reasoning-focused multiple-choice questions across 14 academic disciplines, with more distractors reducing the chance of a correct guess."
domain: [knowledge, reasoning, mathematics]
metric: "Accuracy: the fraction of questions whose extracted answer is the correct option; the answer is extracted from the model's response by a regular expression, and if no answer can be extracted an option is chosen at random."
items: 12032
review: draft
---

**MMLU-Pro** is a benchmark of 12,032 multiple-choice questions in 14 academic disciplines, built mainly from the questions of [[MMLU]] together with questions from the STEM Website, TheoremQA and SciBench. The 57 MMLU subjects are merged into 14 broader categories, trivial and erroneous MMLU questions are removed, and the answer choices are expanded from four to ten: 83% of the questions have ten options, 17% have fewer, and the average is 9.47 options per question. In the paper's evaluation the models answer with 5-shot chain-of-thought prompting, except Gemini-1.5-Pro and Gemini-1.5-Flash, which answer with 0 shots, and a model is scored by accuracy: the answer is extracted from its response by a regular expression, and if no answer can be extracted an option is chosen at random.

```quote
This paper introduces MMLU-Pro, an enhanced dataset designed to extend the mostly knowledge-driven MMLU benchmark by integrating more challenging, reasoning-focused questions and expanding the choice set from four to ten options. [...] Our dataset comprises 14 discipline subsets, totaling 12,032 questions, with their distribution and origins detailed in Figure 3.
```

## Remarks

- The paper describes the 14 disciplines as including mathematics, physics, chemistry, law, engineering, psychology and health (Section 1), and gives their distribution and question counts in Table 5 of Appendix A.1.
- The benchmark is multiple-choice and covers no multimodal models; the paper names both as limitations (Section 7).
- The dataset is released under the MIT License; its four sources are MMLU, the STEM Website, TheoremQA and SciBench, whose licences the paper lists in Appendix A.5.