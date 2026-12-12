---
type: paper
title: "Can a Suit of Armor Conduct Electricity? A New Dataset for Open Book Question Answering"
authors: [Todor Mihaylov, Peter Clark, Tushar Khot, Ashish Sabharwal]
year: 2018
venue: "Proceedings of the 2018 Conference on Empirical Methods in Natural Language Processing (EMNLP 2018)"
arxiv: "1809.02789"
summary: Introduces OpenBookQA, a benchmark of 5,957 multiple-choice elementary science questions that combine one of 1,326 core science facts with broad common knowledge, and finds humans near 92% and pre-trained solvers near chance.
review: draft
---

## What it shows

- Introduces OpenBookQA, a dataset of 5,957 four-way multiple-choice questions at elementary-school level in science, each associated with one core fact from an open book of 1,326 facts, together with an auxiliary set of about 6,000 second facts written by the crowdworkers (Abstract, Section 3).
- Describes the crowdsourcing pipeline: a worker starts from a core fact and writes a second common fact, a derived assertion, a question and three wrong choices; a question is kept only if an information-retrieval solver and a word-association solver both fail on it, if the top three retrieved sentences are insufficient, and if at least four of five other workers answer it correctly, after which the development and test sets are filtered by an expert (Section 3.1).
- Reports the splits as 4,957 training, 500 development and 500 test questions, each with exactly four choices of which one is correct (Section 3.3).
- Estimates human accuracy from the five worker answers of the generation process, assuming independent answers, and reports a conservative lower bound of 89.3% on the development set and 91.7% on the test set (Section 3.2, Table 4).
- Evaluates pre-trained science question answering systems without retraining, which score between 15.9% and 27.4% on development and between 17.9% and 24.4% on test, close to the 25% of guessing (Section 5, Table 4).
- Trains simple neural baselines without external knowledge and reports test scores of 41.8% for embeddings with similarities, 48.9% for ESIM, 49.6% for a plausible answer detector that ignores the question, and 50.2% for both an odd-one-out solver and a question-match model (Section 5, Table 4).
- Reports oracle experiments that supply the gold core fact and the author's second fact: the core fact alone raises the knowledge-enhanced reader to 55.8% on test, and the core fact with the second fact reaches 76.9%, still below the human level (Section 5, Table 4).

## Limits

- The auxiliary set of second facts is noisy, often incomplete, over-complete or only distantly related to the question, and the paper says it should not be viewed as gold additional facts or as a substitute for broad common knowledge (Section 3).
- The estimate of human accuracy assumes that all answers are independent, although a worker may answer several questions; the paper leaves a formal analysis of this dependence as future work (Section 3.2 and footnote 8).
- In an analysis of 100 training questions, 21% of the questions did not need the core science fact they were written from, and those questions were excluded from the rest of the analysis (Section 3.3).
