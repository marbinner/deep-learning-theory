---
type: paper
title: "Spider: A Large-Scale Human-Labeled Dataset for Complex and Cross-Domain Semantic Parsing and Text-to-SQL Task"
authors: ["Tao Yu", "Rui Zhang", "Kai Yang", "Michihiro Yasunaga", "Dongxu Wang", "Zifan Li", "James Ma", "Irene Li", "Qingning Yao", "Shanelle Roman", "Zilin Zhang", "Dragomir Radev"]
year: 2018
venue: EMNLP 2018
arxiv: "1809.08887"
summary: "Introduces Spider, a text-to-SQL dataset of 10,181 questions over 200 multi-table databases in 138 domains, with a task definition that tests generalization to new queries, new schemas and new domains."
review: draft
---

## What it shows

- The Spider dataset: 10,181 questions and 5,693 unique complex SQL queries over 200 multi-table databases covering 138 domains, written and reviewed by 11 computer science students (Abstract and Section 1 call them 11 college students; Section 3; Table 1).
- A task definition in which the test set has different complex SQL queries and different databases from the train set, so that a model must generalize to new queries and new database schemas (Abstract; Sections 1 and 5).
- Exact Matching and Component Matching evaluation metrics; the paper's Abstract reports 12.4% exact matching accuracy on the database split for its best model, and Table 2 gives 12.4% for SQLNet on the Test set of the database split, against 4.1% for the best model's overall (All) accuracy there (Sections 1, 6 and 8).

## Limits

- The paper does not evaluate large language models; the models it experiments with are Seq2Seq variants, SQLNet and TypeSQL.
- Execution Accuracy is defined but not provided in this version of the paper (Section 6).
