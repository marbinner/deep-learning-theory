---
type: definition
kind: object
family: benchmark
summary: "A benchmark of 15,908 four-option multiple-choice questions in 57 subjects from the humanities, social sciences, STEM and other areas, scored by classification accuracy."
source: "[[hendrycks2021measuring]]"
locator: "Section 3 and Section 4.1"
measures: "The breadth and depth of a model's academic and professional understanding: the extensive world knowledge and problem-solving ability that a high score is meant to require."
domain: [knowledge, reasoning, mathematics]
metric: "Classification accuracy over the four answer choices, computed across all examples and tasks."
items: 15908
review: draft
---

**MMLU** (Massive Multitask Language Understanding) is a benchmark of 15,908 four-option multiple-choice questions in 57 subjects from the humanities, the social sciences, STEM and other areas, at levels of difficulty from elementary to professional ([[hendrycks2021measuring]], Section 3). The questions were collected by hand by graduate and undergraduate students from freely available sources, including practice questions for examinations such as the Graduate Record Examination and the United States Medical Licensing Examination, questions for undergraduate courses, and questions for readers of Oxford University Press books (Section 3). For GPT-3, the prompt begins with "The following are multiple choice questions (with answers) about [subject].", then, in the few-shot setting, up to five demonstration examples, then the question, and the model answers with the option among "A", "B", "C" and "D" to which it gives the highest probability; UnifiedQA, fine-tuned on other question answering datasets, instead predicts the class with the highest token overlap with its text output, and the score is the classification accuracy over all examples and tasks (Section 4.1). The questions are split into a few-shot development set of 5 questions per subject, a validation set of 1,540 questions and a test set of 14,079 questions, and each subject has at least 100 test examples (Section 3).

```quote
We create a massive multitask test consisting of multiple-choice questions from various branches of knowledge. The test spans subjects in the humanities, social sciences, hard sciences, and other areas that are important for some people to learn. There are $57$ tasks in total, [...] We collected $15908$ questions in total, which we split into a few-shot development set, a validation set, and a test set. [...] To measure performance on our multitask test, we compute the classification accuracy across all examples and tasks.
```

## Remarks

- The 15,908 questions counted here include the few-shot development set and the validation set; the test set on which accuracy is reported has 14,079 questions, and the paper says each subject has at least 100 test examples.
- The benchmark is scored in the zero-shot, few-shot and transfer settings; the paper's headline few-shot result is 43.9% for the 175 billion parameter GPT-3, and it estimates expert-level accuracy at about 89.8% (Sections 3, 4.1 and 4.2).
- The paper describes the benchmark as text-only and says that benchmarks should later reflect multimodal inputs (Section 5).
