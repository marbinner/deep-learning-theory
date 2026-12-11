---
type: paper
title: "Program Synthesis with Large Language Models"
authors: ["Jacob Austin", "Augustus Odena", "Maxwell Nye", "Maarten Bosma", "Henryk Michalewski", "David Dohan", "Ellen Jiang", "Carrie Cai", "Michael Terry", "Quoc V. Le", "Charles Sutton"]
year: 2021
venue: "arXiv preprint"
arxiv: "2108.07732"
summary: "Introduces the MBPP and MathQA-Python benchmarks and evaluates dense decoder-only language models of 244M to 137B parameters on Python program synthesis, both few-shot and fine-tuned."
review: draft
---

## What it shows

- It introduces Mostly Basic Programming Problems (MBPP), 974 short Python programs written by crowdworkers, each with a short description, a reference function and three test cases, 426 of which were inspected, edited and hand-verified by the authors (Section 2.1).
- It measures synthesis as functional correctness: for each problem, 80 samples are drawn at temperature 0.5 and executed against the test cases, and performance is reported as the fraction of problems solved by any sample and the fraction of samples that solve their problem (Section 3).
- The largest model solves 59.6% of the MBPP problems with a few-shot prompt, and fine-tuning on 374 problems adds about 10 percentage points for most model sizes; performance grows approximately linearly in the logarithm of model size (Section 1 and Section 4.1).
- On the 100 problems that occur in both the original and the edited dataset, few-shot performance of the 137B model rises from 63% to 79% (Section 4.9, Table 2).
- Solutions usually generalize beyond the three test cases: on 50 sampled problems, 12% of the counted solutions fail adversarial test cases written for them (Section 4.4).
- Few-shot performance is sensitive to the prompt examples but not to the number of test cases in the prompt (Sections 4.2 and 4.3).
- Human dialog improves synthesis: with four one-sentence hints the fraction of problems solved rises from 30% to over 65% on 50 edited problems (Section 5.1).
- The models are poor at predicting the output of a program on a given input, with accuracy never above 29% in the few-shot experiments (Section 6.1).

## Limits

- The benchmark programs are short and simple, and the paper says that the benchmark "has not yet captured the breadth and complexity of program synthesis" (Section 9).
- The models were not trained on source-code files, though their pretraining data included web pages with code, and the paper reports few-shot and fine-tuning results only for its own dense decoder-only models of up to 137B parameters (Section 3).
- The test cases do not fully specify the semantics of every problem: the paper estimates that about 12% of counted solutions would fail adversarially written tests, and that models occasionally pass the asserts by hard-coding their inputs (Sections 4.4 and 4.5).
- The edited dataset of 426 hand-verified problems is analysed through the 100 problems that also occur in the original dataset, and 50 of its problems are used in the human-dialog experiments (Sections 4.9 and 5.1).
