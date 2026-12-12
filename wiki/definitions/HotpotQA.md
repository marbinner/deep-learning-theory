---
type: definition
kind: object
family: benchmark
summary: "A multi-hop question-answering benchmark of 112,779 Wikipedia-based question-answer pairs, scored by exact match and F1 on the answer and on supporting facts."
source: "[[yang2018hotpotqa]]"
locator: "Section 3 and Section 5.2"
measures: "Whether a QA system can find and reason over several supporting documents to answer a question, and can point to the sentence-level supporting facts the answer is derived from."
domain: [knowledge, reasoning, language]
metric: "Exact match (EM) and F1 on the answer span, exact match and F1 on the set of supporting-fact sentences against the gold set, and joint EM and F1, built from the joint precision and joint recall — the products of the answer and supporting-fact precisions and of the two recalls, the joint F1 being their harmonic mean and the joint EM 1 only if both tasks match exactly — each evaluated per example and averaged."
items: 112779
review: draft
---

**HotpotQA** is a question-answering benchmark of 112,779 valid Wikipedia-based question-answer examples collected on Amazon Mechanical Turk, whose questions require finding and reasoning over multiple supporting documents to answer ([[yang2018hotpotqa]], Section 3). The benchmark defines two settings, both over the hard multi-hop examples of the dev and test sets: in the distractor setting the two gold paragraphs of each example are mixed with 8 paragraphs retrieved with bigram tf-idf, and in the full wiki setting the system must answer from the first paragraphs of all Wikipedia articles after retrieval (Section 3). The paper scores an answer by exact match (EM) and F1, and adds exact match and F1 on the sentence-level supporting facts, together with joint scores that multiply the precision and the recall of the answer by those of the supporting facts (Section 5.2).

```quote
We collected 112,779 valid examples in total [...] The overall setting is that given some context paragraphs (e.g., a few paragraphs, or the entire Web) and a question, a QA system answers the question by extracting a span of text from the context [...] We create two benchmark settings. In the first setting, to challenge the model to find the true supporting facts in the presence of noise, for each example we employ bigram tf-idf [...] to retrieve 8 paragraphs from Wikipedia as distractors, using the question as the query. [...] In the second setting, we fully test the model's ability to locate relevant facts as well as reasoning about them by requiring it to answer the question given the first paragraphs of all Wikipedia articles without the gold paragraphs specified.
```

## Remarks

- The data split (Table 1) is train-easy, 18,089 mostly single-hop examples; train-medium, 56,814 multi-hop examples a baseline model answers correctly with high confidence; train-hard, 15,661; and dev, test-distractor and test-fullwiki, 7,405 each. The three train splits are combined for training, and separate test sets keep the gold paragraphs of the full wiki test set unknown to any model (Section 3).
- The questions come in two kinds: those collected through bridge entities, where an edge of a Wikipedia hyperlink graph joined by a curated entity gives the two paragraphs, and comparison questions, which compare two entities from one of 42 manually curated lists, half of them as yes/no questions (Section 2, Algorithm 1).
- In the paper's analysis of 100 sampled dev and test examples, 42% of the questions require chain reasoning through a bridge entity, 27% compare two entities, 15% locate the answer entity by checking multiple properties and 6% infer a property through a bridge entity, while about 6% are single-hop and 2% unanswerable (Section 4, Table 3).
- The baseline model of the paper, an implementation of the architecture of Clark and Gardner (2017) with a 3-way classifier for yes/no questions and a supporting-fact classifier trained jointly with the QA objective, reaches 45.46 EM and 58.99 F1 on the answer in the distractor test setting and 25.23 EM and 34.40 F1 in the full wiki setting (Section 5.2, Table 4). Human performance, measured on 1,000 random examples with the original crowd worker as the prediction, is 83.60 EM and 91.40 F1 on the answer, with an upper bound over annotators of 96.80 EM and 98.77 F1 (Section 5.3, Table 8).
- The full wiki setting of the paper is not raw retrieval: its pipeline first filters to a candidate pool of at most 5,000 paragraphs with an inverted-index strategy and then keeps the top 10 by bigram tf-idf, and a gold paragraph missing from the pool is given rank `|S_cand| + 1`, so the reported retrieval MAP and Mean Rank are upper bounds of their true values (Appendix C.1).
