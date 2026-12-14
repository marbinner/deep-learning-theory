---
type: paper
title: "TriviaQA: A Large Scale Distantly Supervised Challenge Dataset for Reading Comprehension"
authors: [Mandar Joshi, Eunsol Choi, Daniel S. Weld, Luke Zettlemoyer]
year: 2017
venue: "Proceedings of the 55th Annual Meeting of the Association for Computational Linguistics (Volume 1: Long Papers), 2017"
arxiv: "1705.03551"
doi: 10.18653/v1/P17-1147
summary: "Introduces TriviaQA, a reading comprehension dataset of over 650K question-answer-evidence triples from 95K trivia-enthusiast-authored questions and web and Wikipedia evidence documents, with two baselines far below human performance."
review: draft
---

## What it shows

- Introduces TriviaQA, a reading comprehension dataset of over 650K question-answer-evidence triples: 95K question-answer pairs authored by trivia enthusiasts on 14 trivia and quiz-league websites, paired with evidence documents gathered automatically from Bing web search results and Wikipedia pages linked to entities in the questions, six per question on average (Abstract, Section 1, Section 3, Table 2).
- Frames reading comprehension as answering a question written `q` given a set of documents `D`, with the answer `a` assumed to appear as a substring of some document in `D`; because the evidence is gathered automatically it is distant supervision, the assumption that a document containing the answer answers the question holding over 75% of the time (Section 2, Section 4).
- Reports that the questions and the evidence vary widely: in a manual analysis of 100 question-evidence pairs from the Wikipedia domain, which the paper reports the analysis of the web domain to resemble, 69% of questions differ syntactically from their answer sentence, 41% are lexically different, 40% require reasoning over multiple sentences (three times the rate of SQuAD) and 17% require world knowledge (Section 4, Table 5).
- Evaluates a random entity baseline, an entity classifier (LambdaMART over candidate n-grams that are Wikipedia titles) and BiDAF; BiDAF reaches about 40% EM against 23% for the classifier (Section 6.3, Table 7).
- Releases a clean, human-annotated verified subset of 1,975 question-document-answer triples for evaluation (Section 1, Table 6).

## Limits

The paper calls the 79.7% and 75.4% figures "the human baseline" (Section 6.3), but they are the share of questions whose evidence contains the answer, measured by a qualitative analysis (Section 4); the accuracy of the human annotator answering from the evidence, evaluated using the original answers, was 79.6% and 75.3% on the 986 and 1345 dev and test questions of the two domains (Section 4). The abstract quotes human performance as 80%. The evidence documents of the web domain are not guaranteed to contain the answer (distant supervision), and the BiDAF baseline trains only on documents where the answer appears in the first 400 tokens (Section 6.2).
