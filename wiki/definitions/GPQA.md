---
type: definition
kind: object
family: benchmark
summary: "A benchmark of 448 graduate-level multiple-choice questions in biology, physics and chemistry, written by experts so that skilled non-experts with web access answer at 34% against 65% for experts."
source: "[[rein2023gpqa]]"
locator: "Sections 1, 2.2, 2.3, 3.1 and 3.2, and Table 5"
measures: "The ability to answer extremely difficult questions at the frontier of human expert knowledge that resist internet search, which the paper designs for scalable oversight experiments in which a non-expert supervises a model's answers."
domain: [knowledge, reasoning]
metric: "Accuracy: the fraction of questions whose correct option the model names, where each question has four options and random guessing yields 25%; the paper reports it closed-book and open-book with an internet search tool."
items: 448
review: draft
---

**GPQA** is a benchmark of [[Multiple-choice question|multiple-choice questions]] in subdomains of biology, physics and chemistry, written by domain experts — people who have or are pursuing a PhD in the field — and validated so that its questions are both objective and "Google-proof": domain experts answer 65% correctly, while highly skilled non-expert validators who spend on average 37 minutes per question with unrestricted access to the internet, except language-model assistants, reach only 34%, against 25% for random guessing ([[rein2023gpqa]], Sections 1 and 3.2). The released set has 546 questions (GPQA Extended); the main set, which the paper recommends for experiments, holds 448, from which questions on which both expert validators answered incorrectly while all three non-expert validators answered correctly are removed, and the diamond set holds the more stringently filtered 198 (Section 2.3). Each question has four answer options and the score is accuracy, on which the paper's strongest 2023 baseline, GPT-4 with an internet search tool and a backoff to its few-shot chain-of-thought answer, reaches 39% on the extended set (Sections 3.1 and 4, Table 5). The paper builds the benchmark for scalable oversight experiments, in which a non-expert supervisor tries to extract truthful information from a model that may be more capable than itself.

```quote
We present GPQA, a challenging dataset of 448 multiple-choice questions written by domain experts in biology, physics, and chemistry. [...] highly skilled non-expert validators only reach 34% accuracy, despite spending on average over 30 minutes with unrestricted access to the web (i.e., the questions are “Google-proof”). [...] In total, we collect 564 questions with the procedure described in Section 2.1. We remove 18 questions to form a small unreleased held-out set, leaving 546 questions. [...] so we remove these questions to form GPQA (composed of 448 questions) as the main set, which we recommend as the primary set for experiments.
```

## Remarks

- The paper released three subsets: GPQA Extended (546 questions), the main set GPQA (448) and GPQA Diamond (198) (Table 2, Section 2.3). The diamond set holds only questions where both expert validators answer correctly and the majority of non-experts answer incorrectly; the paper's Table 5 reports baseline accuracies on all three.
- The benchmark family has no property for a subset, so `items` gives the size of the main set, 448, which the paper recommends as the primary set for experiments and which the abstract reports as the dataset's size; GPQA Diamond, the subset most later evaluations report, is a separate 198-question set.
- The questions are written to be answerable by experts without seeing the options, so that they can also be used in a free-response context, which the paper does not do (Section 2.1).
- The paper states no licence for the dataset; the questions carry a canary string so that training corpora can filter them out (Section 1).
