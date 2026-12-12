---
type: paper
title: "AGIEval: A Human-Centric Benchmark for Evaluating Foundation Models"
authors: [Wanjun Zhong, Ruixiang Cui, Yiduo Guo, Yaobo Liang, Shuai Lu, Yanlin Wang, Amin Saied, Weizhu Chen, Nan Duan]
year: 2024
venue: "Findings of the Association for Computational Linguistics: NAACL 2024"
arxiv: "2304.06364"
doi: 10.18653/v1/2024.findings-naacl.149
summary: "Introduces AGIEval, a benchmark of 8,062 questions in 20 human-centric tasks from admission and qualification exams, and reports that zero-shot chain-of-thought GPT-4 beats average human performance on the SAT, the LSAT and math contests."
review: draft
---

## What it shows

- Introduces AGIEval, a bilingual benchmark of 20 tasks and 8,062 objective questions drawn from official admission and qualification exams: Chinese Gaokao, SAT, GRE and GMAT mathematics questions, LSAT, the Chinese lawyer qualification test and civil service examination, and the AMC and AIME mathematics competitions (Section 3.2, Section 3.3 and Table 1).
- Keeps only objective questions, multiple-choice and fill-in-the-blank, and scores multiple-choice questions by classification accuracy and fill-in-the-blank questions by Exact Match and F1 (Section 3.3.2). The paper also reports average (50%) and top (1%) human performance on each task, gathered from the source publications for MATH, LogiQA and JEC-QA and estimated by scaling scores for AQuA-RAT, LSAT, SAT and Gaokao (Section 3.3.3).
- Evaluates Text-Davinci-003, ChatGPT and GPT-4 under zero-shot, few-shot and chain-of-thought prompting, with temperature zero, greedy search and at most 2,048 generated tokens, and Vicuna-13B under zero-shot and zero-shot chain-of-thought prompting only (Section 4.2.4, Table 4). GPT-4 averages 56.4 zero-shot, 58.4 zero-shot with chain of thought, 59.2 few-shot and 61.3 few-shot with chain of thought, against an average human performance of 67 and a top human performance of 91 (Tables 2 and 3).
- Reports that GPT-4 surpasses average human performance on the LSAT, the SAT and the mathematics competitions, reaching 95.0% on SAT-Math and 92.5% on Gaokao-English in the zero-shot chain-of-thought setting (Table 2 and Section 6).
- Reports that all the models struggle with complex reasoning tasks, such as MATH, LSAT-AR, Gaokao-physics and the Gaokao mathematics tasks, across the evaluation settings, and that few-shot prompting gives only a limited improvement over zero-shot prompting (Section 4.3).
- Reports that chain-of-thought prompting substantially helps the English mathematics exams (MATH, AQuA-RAT and SAT-Math) but degrades performance on several other tasks, including LogiQA-Chinese and the Chinese mathematics tasks of Gaokao (Section 4.4).
- Checks data contamination on six Gaokao subjects by comparing GPT-4 zero-shot accuracy on the full set with that on the subset of entries released in 2022, after the September 2021 training-data timestamp, and finds a minor drop except in the mathematics subjects (Appendix B, Table 5).

## Limits

- The paper evaluates the language-only version of the benchmark, because the models it evaluates have public APIs for language-only tasks, and says that a multimodal version is future work (Section 1, Section 5).
- The human performance baselines are not measured on the benchmark itself: they are taken from the publications of MATH, LogiQA and JEC-QA, and estimated by scaling the scores of the average and top test takers against the full scores for AQuA-RAT, LSAT, SAT and Gaokao, so the paper says they approximate rather than represent human ability (Section 3.3.3).
- The benchmark reuses questions from existing datasets for several tasks, downsamples JEC-QA and MATH to 1,000 instances each, and for JEC-QA takes the first 1,000 training examples as the test set because its test set is not public (Section 3.3.1, Section 4.2.4).
- The contamination check covers six Gaokao subjects only and does not include Chinese, English and History, and the paper says that AGIEval may still encounter contamination (Appendix B).