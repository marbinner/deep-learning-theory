---
type: paper
title: "Natural Questions: A Benchmark for Question Answering Research"
authors: [Tom Kwiatkowski, Jennimaria Palomaki, Olivia Redfield, Michael Collins, Ankur Parikh, Chris Alberti, Danielle Epstein, Illia Polosukhin, Jacob Devlin, Kenton Lee, Kristina Toutanova, Llion Jones, Matthew Kelcey, Ming-Wei Chang, Andrew M. Dai, Jakob Uszkoreit, Quoc Le, Slav Petrov]
year: 2019
venue: "Transactions of the Association for Computational Linguistics, 7:453–466"
doi: 10.1162/tacl_a_00276
url: "https://aclanthology.org/Q19-1026/"
aliases: [kwiatkowskinatural]
summary: Introduces Natural Questions, a benchmark of real Google search queries paired with Wikipedia pages and annotated with long and short answers, and defines its five-way evaluation measure.
review: draft
---

## What it shows

- Introduces Natural Questions (NQ), an open-domain question answering benchmark whose questions are real anonymized, aggregated queries issued to the Google search engine, filtered to queries of 8 words or more and paired with a Wikipedia page from the top 5 search results (Abstract and Sections 1 and 3.1).
- Each item is annotated with a long answer, an HTML bounding box such as a paragraph or table that contains all the information needed to infer the answer, and, where applicable, a short answer, one or more entities within the long answer or a yes/no answer; both can be NULL (Sections 1 and 3).
- The public release has 307,373 training examples with single annotations, 7,830 development examples with 5-way annotations and 7,842 test examples with 5-way annotations; 49% of the examples have a long answer and 36% a short answer or a yes/no answer (Abstract and Section 3.3).
- Defines an evaluation measure from the five-way annotations with a threshold of two non-null annotations, and reports precision and recall for long and short answers; a super-annotator built from 20 additional annotations reaches 90.0% precision, 84.6% recall and 87.2% F1 on development long answers and 79.1%, 72.6% and 75.7% on development short answers (Section 5 and Table 3).
- Reports baselines on the long- and short-answer tasks, with DecAtt+DocReader at 54.8% F1 on development long answers, the best long-answer baseline, and 31.4% on development short answers, where DocumentQA reaches 35.7%, and argues that the gap to the human upper bound needs advances in natural language understanding (Section 6 and Table 3).
- Studies annotation variability with 25-way annotations on 302 examples: the most popular long answer accounts for 83% of the long-answer annotations and the two most popular for 96%, while the most popular short answer accounts for 64% and the three most popular for 90% (Section 4.4).

## Limits

- The benchmark is single-turn and restricted to questions of at least 8 words that have a Wikipedia page among the top 5 search results; the paper says future collection may add shorter queries, "how to" questions and domains other than Wikipedia (Sections 2 and 3.1).
- The paper calls the super-annotator's performance an effective upper bound on a learned model, measured on a sample of 25-way annotated data, and reports that a model that approximates the annotation distribution can outperform a single annotator (Sections 5.1 and 5.2).
- The paper's baselines focus on long- and short-answer extraction and leave boolean answers to future work (Section 6).
