---
type: paper
title: "DROP: A Reading Comprehension Benchmark Requiring Discrete Reasoning Over Paragraphs"
authors: [Dheeru Dua, Yizhong Wang, Pradeep Dasigi, Gabriel Stanovsky, Sameer Singh, Matt Gardner]
year: 2019
venue: "Proceedings of the 2019 Conference of the North American Chapter of the Association for Computational Linguistics: Human Language Technologies, Volume 1 (Long and Short Papers), 2368–2378"
arxiv: "1903.00161"
doi: 10.18653/v1/N19-1246
aliases: ["Dua et al. 2019"]
summary: "Introduces DROP, a crowdsourced, adversarially created reading comprehension benchmark of 96,567 questions on Wikipedia passages whose answers require a discrete operation — addition, counting, sorting — over the content of the paragraphs."
review: draft
---

## What it shows

- Introduces DROP, an English reading comprehension benchmark in which a system is given a paragraph and a question and must perform a discrete reasoning — addition, sorting, counting — over the text of the paragraph to answer; the questions were written by crowdworkers who were only allowed to submit questions a real-time BiDAF baseline could not solve (Sections 1 and 3).
- The benchmark holds 96,567 question–answer pairs collected on Amazon Mechanical Turk from about 7,000 Wikipedia passages chosen for a narrative sequence of events and a high proportion of numbers, partitioned by passage into training (80%), development (10%) and test (10%) sets; the answers are spans of the passage or the question, numbers or dates (Sections 1 and 3).
- At least two further answers were collected for each question of the development and test sets; 0.7% of the data was marked invalid and filtered out, and the inter-annotator agreement was Cohen's kappa 0.74 overall, 0.81 for numbers, 0.62 for spans and 0.65 for dates (Section 3).
- Systems are scored by exact match, with the SQuAD implementation, and by a numeracy-focused macro-averaged F1 based on the SQuAD one, defined to be 0 when a number in the prediction mismatches the gold answer regardless of other word overlap; with several annotated answers both metrics take the max over the gold answers (Section 5).
- Of the three families of baselines — heuristics, SQuAD-style reading comprehension models (BiDAF, QANet, QANet+ELMo, BERT) and semantic parsers — the reading comprehension methods perform best: BERT reaches 32.7% F1 and exact match 29.45 on the test set, against 96.42% F1 and 94.09% exact match for the human estimate over 560 test questions (Sections 1, 5.2 and 7, Table 4).
- Proposes NAQANet, a QANet extended with output layers for question spans, counts and addition/subtraction expressions, trained by maximizing the marginal likelihood of every execution that evaluates to the correct answer; it reaches 47.01% F1 and 44.07% exact match on the test set (Sections 6 and 7, Table 4).

## Limits

The paper is a dataset and empirical paper: it describes the benchmark, evaluates 2019-era baselines on it and proposes one model, NAQANet. The dataset statistics are those of the version on arXiv and in the NAACL proceedings; the counts in the entry come from the paper's own reports (96,567 question–answer pairs, 7,000 passages). The paper does not report a licence for the dataset. The human performance is the authors' own estimate over 560 test questions, not an annotation held out from the crowdworkers.
