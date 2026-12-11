---
type: paper
title: "Measuring Coding Challenge Competence With APPS"
authors: [Dan Hendrycks, Steven Basart, Saurav Kadavath, Mantas Mazeika, Akul Arora, Ethan Guo, Collin Burns, Samir Puranik, Horace He, Dawn Song, Jacob Steinhardt]
year: 2021
venue: "Proceedings of the Neural Information Processing Systems Track on Datasets and Benchmarks 1 (NeurIPS Datasets and Benchmarks 2021)"
arxiv: "2105.09938"
summary: "Introduces APPS, a benchmark of 10,000 Python programming problems posed in natural language and scored by running the generated code on test cases, and evaluates GPT-2, GPT-3 and GPT-Neo on it."
review: draft
---

## What it shows

- Introduces APPS (the Automated Programming Progress Standard), a benchmark of 10,000 Python programming problems collected from open-access coding websites, with 131,777 test cases and 232,421 human-written ground-truth solutions, split evenly into 5,000 training and 5,000 test problems (Section 3; [[APPS]]).
- Places the problems on three difficulty levels: 3,639 introductory problems, of which 1,000 are in the test set, 5,000 interview problems, of which 3,000 are in the test set, and 1,361 competition problems, of which 1,000 are in the test set (Section 3).
- Defines two metrics: the test case average, the mean over problems of the fraction of a problem's test cases that the generated program passes, and strict accuracy, the fraction of problems whose generated program passes every test case (Section 4.2).
- Reports that GPT-Neo 2.7B, fine-tuned on APPS, does best of the models it evaluates, with a test case average of 10.15% and a strict accuracy of 1.12% over the test set, and 14.68% and 3.90% on introductory problems, rising to 19.9% and 5.5% when the best of five beam-search samples is taken (Tables 2 and 3).
- Reports that GPT-3 175B, evaluated in a few-shot setting, solves 3 problems out of the 5,000 in the test set, and that about 59% of its generated solutions to introductory problems have syntax errors, against about 3% for GPT-Neo (Section 4.3, Appendix D).
- Reports that BLEU scores rise with problem difficulty while test case accuracy falls, so that BLEU is anticorrelated with the benchmark's accuracy and wrongly suggests that GPT-Neo 2.7B is the worse model (Section 4.3, Figure 6).
- Reports that GPT-2 was further pretrained on 30 GB of Python code from GitHub, filtered of repositories matching keywords that suggest coding-challenge problems and of functions with the same signatures as starter code in APPS, because GPT-2 was not pretrained on code (Section 4.1).

## Limits

The models evaluated are GPT-2 at 0.1B and 1.5B parameters, GPT-Neo at 2.7B and GPT-3 at 175B; the first two are fine-tuned on APPS, and GPT-3 is evaluated without fine-tuning, with two example questions and solutions in each prompt (Sections 4.1 and 4.3, Appendix D). The paper reports that some problems, mainly from Kattis, have only two test cases, so that a lucky program can pass both: of 12 problems with two test cases that GPT-Neo 2.7B passed, 8 were false positives, and of 6 problems with three test cases that it passed, 1 was a false positive (Section 3). It assumes false negatives are absent because the test cases come from websites with many users, and estimates the false positive rate at under 1% for two- and three-test-case problems (Section 3). The benchmark is Python only, and the paper does not report a human baseline on it.
