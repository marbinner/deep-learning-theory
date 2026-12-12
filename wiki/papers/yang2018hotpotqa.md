---
type: paper
title: "HotpotQA: A Dataset for Diverse, Explainable Multi-hop Question Answering"
authors: [Zhilin Yang, Peng Qi, Saizheng Zhang, Yoshua Bengio, William W. Cohen, Ruslan Salakhutdinov, Christopher D. Manning]
year: 2018
venue: "Proceedings of the 2018 Conference on Empirical Methods in Natural Language Processing (EMNLP 2018), pages 2369-2380"
arxiv: "1809.09600"
doi: 10.18653/v1/D18-1259
summary: "Introduces HotpotQA, a dataset of 112,779 Wikipedia-based question-answer pairs whose questions require reasoning over multiple documents, with supporting facts, scored in a distractor and a full-wiki setting."
review: draft
---

## What it shows

- Introduces HotpotQA, a crowdsourced dataset of 112,779 valid Wikipedia-based question-answer examples with four features: questions that require finding and reasoning over multiple supporting documents, diversity not constrained to any knowledge base or schema, sentence-level supporting facts required for reasoning, and a new type of factoid comparison questions (Abstract, Section 2, Section 3).
- Collects the questions through a pipeline over a hyperlink graph of the English Wikipedia: crowd workers write a question about two paragraphs joined by a curated bridge entity (75% of the questions, ratio `r_1 = 0.75`), or compare two entities from one of 42 manually curated lists of similar entities, half of these as yes/no questions (ratio `r_2 = 0.5`) (Section 2, Algorithm 1, Appendix A.2).
- Splits the examples into train-easy (18,089 mostly single-hop), train-medium (56,814 multi-hop questions a baseline model answers with high confidence), train-hard (15,661), dev (7,405), test-distractor (7,405) and test-fullwiki (7,405), constraining the dev and test sets to the hard multi-hop examples (Section 3, Table 1).
- Defines two benchmark settings: distractor, where 8 retrieved tf-idf paragraphs are mixed with the 2 gold paragraphs, and full wiki, where the system answers from the first paragraphs of all Wikipedia articles after retrieval (Section 3).
- Introduces EM, F1 and joint metrics for answer spans and supporting facts, with joint precision and recall the products of the answer and supporting-fact precisions and recalls, and reports the baseline model's scores, from 45.46 EM and 58.99 F1 on answer in the distractor test setting down to 25.23 EM and 34.40 F1 in the full wiki setting (Section 5.2, Table 4).
- Reports an analysis of 100 sampled dev and test examples: 42% of the questions require chain reasoning through a bridge entity, 27% compare two entities, 15% locate the answer by checking multiple properties and 6% infer a property through a bridge entity, with about 6% single-hop and 2% unanswerable (Section 4, Table 3).
- Reports human performance measured on 1,000 random examples: the original crowd worker reaches 83.60 EM and 91.40 F1 on the answer, and the upper bound over annotators 96.80 EM and 98.77 F1 (Section 5.3, Table 8).

## Limits

The paper does not report the license of the dataset within its text. The full-wiki evaluation is not the raw retrieval task: the paper's own pipeline first filters to a candidate pool of at most 5,000 paragraphs with an inverted-index strategy and then keeps the top 10 by bigram tf-idf, and when a gold paragraph is missing from the pool its rank is set to `|S_cand| + 1`, so the reported MAP and Mean Rank are upper bounds of their true values (Appendix C.1). The authors note that a comparison of a model's retrieval performance between train-medium and the hard splits shows the two are of similar difficulty in the full wiki setting (Appendix C.2).
