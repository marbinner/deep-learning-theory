---
type: paper
title: "MMMU: A Massive Multi-discipline Multimodal Understanding and Reasoning Benchmark for Expert AGI"
authors: [Xiang Yue, Yuansheng Ni, Kai Zhang, Tianyu Zheng, Ruoqi Liu, Ge Zhang, Samuel Stevens, Dongfu Jiang, Weiming Ren, Yuxuan Sun, Cong Wei, Botao Yu, Ruibin Yuan, Renliang Sun, Ming Yin, Boyuan Zheng, Zhenzhu Yang, Yibo Liu, Wenhao Huang, Huan Sun, Yu Su, Wenhu Chen]
year: 2024
venue: "IEEE/CVF Conference on Computer Vision and Pattern Recognition (CVPR 2024, Oral)"
arxiv: "2311.16502"
summary: "Introduces MMMU, a benchmark of 11.5K college-level multimodal questions in 30 subjects and 6 disciplines, and finds that GPT-4V and Gemini Ultra reach only 56% and 59% accuracy on the validation set."
review: draft
---

## What it shows

- Introduces MMMU, a benchmark of 11.5K meticulously collected multimodal questions from college exams, quizzes and textbooks, covering six disciplines, 30 subjects and 183 subfields, with 30 image types (Abstract and Section 3.1).
- The benchmark is split into a few-shot development set of 5 questions per subject, a validation set of approximately 900 questions for hyperparameter selection, and a test set of 10.5K questions; Table 1 counts 11,550 questions in total, 94.03% multiple-choice and 5.97% open (Section 3.1 and Table 1).
- The questions were manually collected by a team of 50 college students from online sources, textbooks and lecture materials, under copyright and license rules, and avoiding questions with answers that are immediately available (Section 3.1, Section 3.2 and Appendix H).
- Evaluation is zero-shot and uses micro-averaged accuracy, with rule-based response processing: regular expressions extract the answer from long responses, a random option is chosen for multiple-choice questions with no valid answer, and an invalid open answer counts as incorrect (Section 4).
- GPT-4V reaches 55.7% on the test set and the best human expert 88.6% on the validation set, while leading open-source models reach about 34% (Section 4.2 and Table 2).
- An error analysis of 150 GPT-4V errors attributes 35% to perception, 29% to lack of knowledge and 26% to reasoning (Section 5).

## Limits

- The paper states that MMMU is not a sufficient test for Expert AGI, because there is no direct mapping between performance on MMMU and the 90th percentile of skilled adults (Section 1).
- The authors note that the manual curation process may carry biases, and that the focus on college-level subjects might not be sufficient for testing Expert AGI (Section 6).
