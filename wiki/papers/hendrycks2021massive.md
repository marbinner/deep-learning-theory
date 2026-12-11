---
type: paper
title: "Measuring Massive Multitask Language Understanding"
authors: [Dan Hendrycks, Collin Burns, Steven Basart, Andy Zou, Mantas Mazeika, Dawn Song, Jacob Steinhardt]
year: 2021
venue: "International Conference on Learning Representations (ICLR 2021)"
arxiv: "2009.03300"
summary: "Introduces MMLU, a benchmark of 15,908 multiple-choice questions in 57 subjects from the humanities, social sciences, STEM and other areas, and finds that few-shot GPT-3 moves beyond random chance only at 175 billion parameters."
review: draft
---

## What it shows

- Introduces a multitask test of multiple-choice questions from 57 subjects in the humanities, social sciences, STEM and other areas, at levels from elementary to professional, with 15,908 questions in total split into a few-shot development set of 5 questions per subject, a validation set of 1,540 and a test set of 14,079 (Section 3).
- Evaluates GPT-3 in the zero-shot and few-shot settings and UnifiedQA in a transfer setting, scoring classification accuracy across all examples and tasks; the three smaller GPT-3 variants have near random accuracy of about 25%, while the 175 billion parameter GPT-3 X-Large reaches 43.9% few-shot and about 37.7% zero-shot (Sections 4.1 and 4.2, Table 1).
- Reports that UnifiedQA, fine-tuned on other question answering datasets, reaches 48.9% with 11 billion parameters, more than few-shot GPT-3 X-Large despite an order of magnitude fewer parameters (Section 4.2, Table 1).
- Finds that performance is lopsided: GPT-3 ranges from 69% on US Foreign Policy to 26% on College Chemistry, and 9 of its 10 lowest-accuracy tasks are calculation-heavy STEM subjects (Section 4.2, Figure 6).
- Reports that GPT-3 is poorly calibrated, with the difference between its confidence and its accuracy reaching up to 24% for some subjects in the zero-shot setting (Section 4.2, Figure 8).
- Estimates expert-level accuracy at about 89.8% from the 95th percentile of human test takers on the examinations the questions are drawn from, and finds that no model reaches it on any subject (Section 3, Section 5).

## Limits

- The paper evaluates text-only models on a text-only benchmark, and says that benchmarks should later reflect multimodal inputs (Section 5).
- The paper notes that there is some chance that models saw the exact questions and answers during pretraining, and that models encountered text related to the questions through Wikipedia, though it finds that accuracy and question entropy are not positively correlated, which it takes to suggest that the exact questions were not memorized (Appendix B.2).
- The estimate of expert-level accuracy is built partly by educated guess where the 95th percentile human accuracy is unavailable (Section 3).
- The paper reports that different question formatting choices often lead to similar GPT-3 accuracies but that UnifiedQA is more sensitive, its accuracy falling by several percentage points when the `</s>` token is removed from the input (Appendix A.3).
