---
type: paper
title: "Judging LLM-as-a-Judge with MT-Bench and Chatbot Arena"
authors: [Lianmin Zheng, Wei-Lin Chiang, Ying Sheng, Siyuan Zhuang, Zhanghao Wu, Yonghao Zhuang, Zi Lin, Zhuohan Li, Dacheng Li, Eric P. Xing, Hao Zhang, Joseph E. Gonzalez, Ion Stoica]
year: 2023
venue: "NeurIPS 2023 Datasets and Benchmarks Track"
arxiv: "2306.05685"
review: draft
summary: Introduces MT-bench, a set of 80 multi-turn questions in eight categories, and Chatbot Arena, a crowdsourced battle platform, and compares strong language models used as judges with human preferences.
---

## What it shows

- Introduces [[MT-Bench]], a benchmark of 80 high-quality multi-turn questions, with 10 questions in each of eight categories: writing, roleplay, extraction, reasoning, math, coding, knowledge I (STEM), and knowledge II (humanities/social science) (Section 2.2).
- Introduces [[Chatbot Arena]], a platform on which users pose the same question to two anonymous models and vote for the preferred response (Sections 2.3 and C.2), and reports around 30K votes collected in its first month.
- Studies the use of a strong language model as a judge in three forms, pairwise comparison, single-answer grading and reference-guided grading, and examines position bias, verbosity bias, self-enhancement bias and limited capability in grading math and reasoning questions (Sections 3.1 and 3.3).
- Reports that GPT-4 as a judge agrees with human experts on MT-bench in 85% of non-tied votes in the second turn, compared with 82% agreement among the humans themselves, and similarly high agreement on Chatbot Arena (Section 4.2, Tables 5 and 6).
- Scores MT-bench with GPT-4 single-answer grading, which gives each turn a score on a scale of 10, and reports the average over 160 = 80 x 2 turns (Section 5, Table 9).

## Limits

The paper reports that it emphasizes helpfulness and largely neglects safety, and that accuracy, relevance and creativity are combined into a single metric (Section 6). It reports that LLM judges show position bias, verbosity bias and weaknesses in grading math and reasoning questions, and that its study of self-enhancement bias cannot determine whether the models exhibit it (Section 3.3). Its category-wise analysis by single-answer grading is reported only in Figure 19 (Section D.4).