---
type: paper
title: "C-Eval: A Multi-Level Multi-Discipline Chinese Evaluation Suite for Foundation Models"
authors: [Yuzhen Huang, Yuzhuo Bai, Zhihao Zhu, Junlei Zhang, Jinghan Zhang, Tangjun Su, Junteng Liu, Chuancheng Lv, Yikai Zhang, Jiayi Lei, Yao Fu, Maosong Sun, Junxian He]
year: 2023
venue: "Thirty-seventh Conference on Neural Information Processing Systems Datasets and Benchmarks Track"
arxiv: "2305.08322"
summary: "Introduces C-Eval, a Chinese evaluation suite of 13,948 four-choice examination questions in 52 disciplines at four difficulty levels, and C-Eval Hard, and reports that only GPT-4 exceeds 60% average accuracy on C-Eval."
review: draft
---

## What it shows

- Introduces C-Eval, 13,948 four-choice multiple-choice questions in 52 disciplines, collected from middle-school, high-school, college and professional examinations and grouped into STEM, humanities, social science and other areas (Section 1, Section 2.1, Table 1 and Table 8). The questions are split into 260 development, 1,346 validation and 12,342 test items, and the test labels are not released (Section 2.1, Table 1 and Section 2.4).
- Introduces C-Eval Hard, a subset of eight challenging mathematics, physics and chemistry subjects from C-Eval (Section 2.3).
- Scores a model by accuracy over the four choices, with the answer extracted from its response by regular expressions, and evaluates eleven models in zero-shot and five-shot answer-only settings and nine of them in a five-shot chain-of-thought setting (Sections 2.4, 3.1 and 3.2, Tables 3, 4 and 5).
- Reports that GPT-4 is the only evaluated model above 60% average accuracy on C-Eval, at 66.4% zero-shot and 68.7% five-shot in the answer-only setting, and that on C-Eval Hard it reaches 53.3% zero-shot answer-only, 54.9% five-shot answer-only and 56.8% five-shot chain-of-thought (Section 1, Section 3.3, Tables 3, 4 and 6).
- Reports that chain-of-thought prompting gives comparable or lower average accuracy than answer-only prompting for every model whose chain-of-thought results are reported, while improving some models on particular subjects (Section 3.3 and Table 5).

## Limits

- The test labels are kept private; a user obtains the test accuracy only by submitting predictions to the benchmark's website (Section 2.4).
- The questions are collected from mock examinations and small local examinations rather than the official national examinations, to reduce the risk of contamination, but the paper reports no measurement of how much contamination remains (Section 2.1).
- The evaluation covers eleven models that could process Chinese input and were accessible at the time; closed Chinese models such as Wenxin Yiyan, Tongyi Qianwen and Xunfei Xinghuo are not evaluated because their developers did not authorize it (Section 3.2).
- The benchmark measures accuracy on multiple-choice questions only, and the paper says that abilities such as reasoning over and calling APIs, and aspects such as safety, bias and robustness, are left to future work (Section 5).