---
type: paper
title: "LiveCodeBench: Holistic and Contamination Free Evaluation of Large Language Models for Code"
authors: [Naman Jain, King Han, Alex Gu, Wen-Ding Li, Fanjia Yan, Tianjun Zhang, Sida Wang, Armando Solar-Lezama, Koushik Sen, Ion Stoica]
year: 2024
arxiv: "2403.07974"
summary: "Introduces LiveCodeBench, a benchmark that evaluates LLMs on code over four scenarios scored by pass@1, using only the problems released after each model's training cutoff."
review: draft
---

## What it shows

- Introduces LiveCodeBench, a benchmark for LLMs on code that collects new problems over time from contests on LeetCode, AtCoder and CodeForces and evaluates models only on problems released after the model's cutoff date, to avoid contamination (Sections 1 and 3.1).
- Evaluates models in four scenarios: code generation, self-repair, code execution and test output prediction (Section 2).
- At the end of May 2024 the benchmark hosts 511 problems (182 Easy, 206 Medium, 123 Hard), with about 17 tests per problem on average, split across AtCoder (267), LeetCode (235) and CodeForces (9) problems (Table 1).
- Scores answers with pass@1: 10 candidate answers per problem, and for code generation and self-repair a program is correct only if it passes all tests (Sections 2 and 4).
- Reports a stark drop in performance of the DeepSeek models on LeetCode problems released after August 2023 and of GPT-4-O after its November 2023 cutoff, evidence of contamination of the older problems, and finds that fine-tuned open models perform well on [[EvalPlus|HumanEval+]] but poorly on LiveCodeBench, suggesting overfitting to HumanEval (Section 5).

## Limits

- The evaluations use only problems released since September 2023, 349 of them; the code generation scenario hosts over 400 instances from problems released between May and February, and the paper estimates 1--1.5% performance variation in code generation from this (Sections 5.2 and 7).
- The benchmark focuses on Python and on competition programming problems from the three platforms; the paper recommends it as a starting point and further domain-specific evaluations alongside (Section 7).
