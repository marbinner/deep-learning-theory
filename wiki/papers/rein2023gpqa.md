---
type: paper
title: "GPQA: A Graduate-Level Google-Proof Q&A Benchmark"
authors: [David Rein, Betty Li Hou, Asa Cooper Stickland, Jackson Petty, Richard Yuanzhe Pang, Julien Dirani, Julian Michael, Samuel R. Bowman]
year: 2024
venue: "First Conference on Language Modeling (COLM 2024)"
arxiv: "2311.12022"
summary: "Introduces GPQA, 448 multiple-choice questions in biology, physics and chemistry that experts answer at 65% while skilled non-experts with web access reach 34%."
review: draft
---

## What it shows

- GPQA, a dataset of 448 multiple-choice questions written by domain experts in subdomains of biology, physics and chemistry, that is "Google-proof": experts who have or are pursuing PhDs in the domains reach 65% accuracy, while highly skilled non-expert validators with unrestricted web access, spending on average over 30 minutes per question, reach 34% (Abstract).
- The questions are objective: a conservative estimate puts the proportion with uncontroversially correct answers at 74% on the extended set of 546 questions (Section 3.1).
- The strongest GPT-4 based baseline achieves 39% accuracy on GPQA, against 65% for the expert validators (Abstract, Table 5).
- The dataset is built for scalable oversight experiments: a non-expert supervisor interacts with a model to try to reach accuracy close to that of the expert validators (Section 4, Discussion).

## Limits

The paper reports its own limitations: the main set is small at 448 examples, so it is not ideal for training and gives little statistical power for accuracy comparisons; the non-expert numbers come from highly skilled validators and may not translate to realistic settings; the experts are sourced through Upwork without any claim of representativeness; and the dataset is an imperfect proxy for supervising superhuman systems (Section 6).
