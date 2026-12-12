---
type: definition
kind: object
family: benchmark
aliases: [MMMU benchmark]
summary: "A benchmark of 11,550 college-level multimodal questions in 30 subjects and 6 disciplines, with 30 image types, scored by micro-averaged accuracy."
source: "[[yue2024mmmu]]"
locator: "Abstract, Table 1, Section 3.1 and Section 4"
measures: "The expert-level multimodal understanding of a model: how well it perceives and understands images and text and applies reasoning with subject-specific knowledge to derive a solution."
domain: [knowledge, reasoning, vision]
metric: "Micro-averaged accuracy over the questions, with rule-based answer extraction: regular expressions pull the answer from a long response, a multiple-choice question with no valid answer gets a random option, and an invalid open answer counts as incorrect."
items: 11550
review: draft
---

**MMMU** (Massive Multi-discipline Multimodal Understanding and Reasoning) is a benchmark of 11,550 college-level multimodal questions from exams, quizzes and textbooks, covering six disciplines — Art & Design, Business, Science, Health & Medicine, Humanities & Social Science, and Tech & Engineering — 30 subjects, 183 subfields and 30 heterogeneous image types such as charts, diagrams, maps, tables, music sheets and chemical structures ([[yue2024mmmu]], Abstract and Section 3.1). The questions were manually collected by a team of 50 college students from online sources, textbooks and lecture materials, under copyright and license rules and avoiding questions with answers that are immediately available, and were split into a few-shot development set of 5 questions per subject (150 questions), a validation set of about 900 questions for hyperparameter selection, and a test set of 10.5K questions (Section 3.1 and Table 1). The paper reports 10,861 multiple-choice questions (94.03%) and 689 open questions (5.97%); 2,035 questions (17.62%) come with an explanation, 97.52% have an image in the question, 7.39% have several images, and the questions run 28% easy, 45% medium and 27% hard by the authors' own categorisation (Table 1; Section 3.2 categorises the collected problems into four difficulty levels and excludes the roughly 10% that are very easy, leaving the three levels Table 1 reports). Evaluation is zero-shot, with each model's default prompt or, where it provides none, a prompt engineered on the validation set, and the score is micro-averaged accuracy, with a rule-based pipeline that extracts the answer from the response by regular expressions and treats a response with no valid answer as incorrect for an open question and as a random option for a multiple-choice one (Section 4). The best human expert reaches 88.6% on the validation set, GPT-4V reaches 55.7% on the test set and Gemini Ultra 59.4% on the validation set; the paper reports no test-set score for Gemini Ultra (Table 2, Section 4.2 and Appendix B.1).

```quote
We introduce MMMU: a new benchmark designed to evaluate multimodal models on massive multi-discipline tasks demanding college-level subject knowledge and deliberate reasoning. MMMU includes 11.5K meticulously collected multimodal questions from college exams, quizzes, and textbooks, covering six core disciplines: Art & Design, Business, Science, Health & Medicine, Humanities & Social Science, and Tech & Engineering. These questions span 30 subjects and 183 subfields, comprising 30 highly heterogeneous image types, such as charts, diagrams, maps, tables, music sheets, and chemical structures.
```

## Remarks

- The number of questions counted here is the 11,550 of Table 1, the total the paper's few-shot development, validation and test sets sum to; the paper's text says "11.5K" (Table 1, Section 3.1).
- The paper counts the questions of the development set as 5 per subject (150 in all) and of the validation set as approximately 900, and the test set as 10.5K (Section 3.1, Table 1).
- The paper's error analysis of 150 GPT-4V errors attributes 35% to perception, 29% to lack of knowledge and 26% to flawed reasoning (Section 5).
- The paper states that MMMU is not a sufficient test for Expert AGI on its own, because there is no direct mapping between performance on MMMU and the 90th percentile of skilled adults (Section 1).
