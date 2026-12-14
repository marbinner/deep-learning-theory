---
type: definition
kind: object
family: benchmark
summary: "A bilingual benchmark of 8,062 objective questions in 20 tasks from human-centric examinations, including the Chinese Gaokao, the SAT, the LSAT, the Chinese lawyer qualification test and mathematics competitions."
source: "[[zhong2023agieval]]"
locator: "Section 1, Section 3.3 and Table 1"
built-from: "[[MATH]]"
measures: "Whether a foundation model can answer the objective questions of official admission and qualification examinations set for human test-takers, a measure intended to reflect its general ability on human-level tasks."
domain: [knowledge, reasoning, mathematics, language, multilingual]
metric: "Classification accuracy for multiple-choice questions; Exact Match and F1 for fill-in-the-blank questions."
items: 8062
review: draft
---

**AGIEval** is a bilingual benchmark of 8,062 objective questions drawn from 20 tasks of human-centric admission and qualification examinations: nine tasks from the Chinese Gaokao, the English and mathematics sections of the SAT, the analytical reasoning, logical reasoning and reading comprehension sections of the LSAT, the Chinese lawyer qualification test, the Chinese civil service examination, GRE and GMAT mathematics questions, and the AMC and AIME mathematics competitions ([[zhong2023agieval]], Sections 3.2 and 3.3 and Table 1). It keeps only the objective questions, multiple-choice and fill-in-the-blank, so that answers are scored automatically and consistently: a multiple-choice question is scored by classification accuracy, and a fill-in-the-blank question by Exact Match and F1 (Sections 3.3.1 and 3.3.2). Where a suitable dataset exists it reuses it: the mathematics competitions come from [[MATH]], the GRE and GMAT questions from AQuA-RAT, the civil service questions from LogiQA and the lawyer qualification questions from JEC-QA, and JEC-QA and MATH are downsampled to 1,000 instances each; the LSAT questions are taken from earlier work on the LSAT, and the Gaokao and SAT questions are gathered from publicly available online sources (Section 3.3.1). The paper releases the language-only version of the benchmark, because the models it evaluates have public APIs for language-only tasks (Section 1).

```quote
In this paper, we introduce a human-centric benchmark AGIEval specifically designed to evaluate the general abilities of foundation models in tasks pertinent to human cognition and problem-solving. This benchmark is derived from official, public, and high-standard admission and qualification exams intended for general human test-takers, such as general college admission tests (e.g., Chinese College Entrance Exam (Gaokao) and American SAT), law school admission tests, math competitions, lawyer qualification tests, and national civil service exams. [...] Finally, the released AGIEval includes 20 human-centric tasks across a wide variety of subjects.
```

## Remarks

- The 20 tasks and their numbers of questions, from Table 1, are: Gaokao-geography 199, Gaokao-biology 210, Gaokao-history 243, Gaokao-chemistry 207, Gaokao-physics 200, Gaokao-English 306, Gaokao-Chinese 246, Gaokao-Math-QA 351 and Gaokao-Math-Cloze 118; SAT-English 206 and SAT-Math 220; JEC-QA-KD 1,000 and JEC-QA-CA 1,000; LSAT-AR 230, LSAT-LR 510 and LSAT-RC 260; LogiQA-English 651 and LogiQA-Chinese 651; AQuA-RAT 254; and MATH 1,000.
- The questions are bilingual, in Chinese and English, and the LSAT questions are drawn from tests administered between 1991 and 2016 (Sections 2.2 and 3.3.1). LogiQA's English version is a translation of its original Chinese version (Section 3.3.1).
- The paper reports average and top human performance as human-level boundaries for each task; the Gaokao, SAT, LSAT and AQuA-RAT figures are estimated by scaling the scores of the average (50%) and top (1%) test takers against the full scores to 100, the lawyer qualification test uses the top 10% rather than the top 1%, and the MATH, LogiQA and JEC-QA figures are taken from their publications (Section 3.3.3, Figure 1).
- The paper's own evaluation uses zero-shot, few-shot and chain-of-thought prompting of Text-Davinci-003, ChatGPT and GPT-4 (Sections 4.2.1 and 4.2.2), with temperature zero, greedy search and at most 2,048 generated tokens (Section 4.2.4), and zero-shot and zero-shot chain-of-thought prompting of [[Vicuna-13B]] (Table 4). Its contamination check compares GPT-4 zero-shot accuracy on the full Gaokao set with that on the 2022 entries that postdate the September 2021 training-data timestamp for six subjects, and finds a minor drop except in the mathematics subjects (Appendix B).