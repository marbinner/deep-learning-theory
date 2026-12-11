---
type: definition
kind: object
family: benchmark
summary: "A benchmark of 7,787 grade-school science questions, partitioned into a Challenge Set of 2,590 questions that both a retrieval-based and a word co-occurrence solver answer incorrectly, and an Easy Set of 5,197."
source: "[[clark2018think]]"
locator: "Abstract, the section The ARC Dataset and the section Identifying Challenge Questions"
measures: "How much knowledge and reasoning a system brings to science questions: the paper presents ARC as requiring far more powerful knowledge and reasoning than previous challenges such as SQuAD or SNLI, and designs the Challenge Set so that retrieval-style and word co-occurrence methods fail on it."
domain: [knowledge, reasoning]
metric: A system receives 1 point for each question it answers correctly and $1/k$ for each $k$-way tie that includes the correct answer; the overall score is the sum of the points over all questions, divided by the number of questions and reported as a percentage.
items: 7787
review: draft
---

**ARC**, the AI2 Reasoning Challenge, is a benchmark of 7,787 natural science questions, all non-diagram and multiple choice (typically 4-way), drawn from standardized tests for students from 3rd to 9th grade, and released with a supporting corpus of 14M science sentences. The question set is partitioned into a Challenge Set of 2,590 "hard" questions and an Easy Set of 5,197; a question is in the Challenge Set only if both a retrieval-based algorithm and a word co-occurrence algorithm answer it incorrectly, a filter the paper gives as an operational definition that "only approximates the informal goal of it being a 'hard' question". The train, dev and test partitions of the Challenge Set hold 1,119, 299 and 1,172 questions, and those of the Easy Set 2,251, 570 and 2,376. The dataset, the corpus, three baseline neural models and a leaderboard were released at the Allen Institute for Artificial Intelligence.

```quote
The ARC dataset consists of 7787 science questions, all non-diagram, multiple choice (typically 4-way multiple choice). They are drawn from a variety of sources, and sorted into a Challenge Set of 2590 “hard” questions (those that both a retrieval and a co-occurrence method fail to answer correctly) and an Easy Set of 5197 questions. [...] Operationally, we define a Challenge question as one that is answered incorrectly by both of two baseline solvers, described below. Although this only approximates the informal goal of it being a “hard” question, this definition nevertheless serves as a practical and useful filter, as reflected by the low scores of various baselines on the Challenge Set.
```

## Remarks

- The name ARC belongs to this benchmark and to the Abstraction and Reasoning Corpus ([[ARC-AGI]]), which is a different benchmark of abstract grid tasks.
- The partition into Challenge and Easy Sets is relative to two particular 2018 baseline solvers, an information-retrieval solver over a web corpus and a word co-occurrence (PMI) solver; a question that both answer correctly is in the Easy Set without the paper claiming it is easy in any other sense.
- The paper reports that no baseline tested, including two neural models with near state-of-the-art performance on SNLI and SQuAD, significantly outperforms a random baseline on the Challenge Set, while baselines reach up to 61% on the Easy Set (Abstract and Introduction); the difficulty it documents is that of the systems tested in 2018.
- The scoring rubric above awards $1/k$ for a $k$-way tie that includes the correct answer, so a system that selects every answer option scores the same as one that guesses at random (Section "Baseline Performance").
- Pages that use the benchmark by other names: [[Multiple-choice question]] and [[lanham2023measuring]] call the two sets ARC Challenge and ARC Easy, and [[penedo2024fineweb]] reports its filtered corpus as raising the score on ARC.