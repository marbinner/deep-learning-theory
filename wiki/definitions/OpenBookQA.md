---
type: definition
kind: object
family: benchmark
summary: "A benchmark of 5,957 four-way multiple-choice elementary science questions, each tied to one of 1,326 core science facts that must be combined with broad common knowledge."
source: "[[mihaylov2018suit]]"
locator: "Abstract and Section 3.3"
measures: "A model's understanding of elementary-level science, tested by combining a fact from a provided open book with broad common knowledge to answer a question about a novel situation."
domain: [knowledge, reasoning]
metric: "Accuracy over the four answer choices: a solver scores one point for the correct answer and 1/k of a point for a k-way tie that includes it, and the score is a percentage over all questions."
items: 5957
review: draft
---

**OpenBookQA** is a benchmark of 5,957 four-way [[multiple-choice question]]s about elementary-level science, in which a question is answered by combining one core science fact, taken from an open book of 1,326 facts, with broad common knowledge about the world ([[mihaylov2018suit]], Abstract and Section 3). The questions were written by crowdworkers, each starting from a fact in the book, and were kept only if an information-retrieval solver and a word-association solver both failed on them and at least four of five other crowdworkers answered them correctly; the development and test sets were then filtered by an expert (Section 3.1). The 5,957 questions are split into 4,957 for training, 500 for development and 500 for test, and each has exactly four answer choices, one of which is correct (Section 3.3). A solver scores one point for the correct answer and $1/k$ of a point for a $k$-way tie that includes it, and the score is reported as a percentage, so that a solver that always answers with a four-way tie scores 25% (Section 4). Human accuracy, estimated from the crowdworker answers collected while the questions were made and reported as a conservative lower bound, is 89.3% on the development set and 91.7% on the test set (Sections 3.2 and 5, Table 4).

```quote
We present a new kind of question answering dataset, OpenBookQA, modeled after open book exams for assessing human understanding of a subject. The open book that comes with our questions is a set of 1326 elementary level science facts. [...] OpenBookQA consists of 5957 questions, with 4957/500/500 in the Train/Dev/Test splits.
```

## Remarks

- OpenBookQA also comes with an auxiliary set of about 6,000 second facts written by the crowdworkers, which the paper describes as often incomplete, over-complete or only distantly related to the question, and not as gold additional facts (Section 3).
- In an analysis of 100 training questions, 21% did not need the core science fact they were written from, and these were excluded from the rest of the analysis (Section 3.3).
