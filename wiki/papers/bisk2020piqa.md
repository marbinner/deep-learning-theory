---
type: paper
title: "PIQA: Reasoning about Physical Commonsense in Natural Language"
authors: [Yonatan Bisk, Rowan Zellers, Ronan Le Bras, Jianfeng Gao, Yejin Choi]
year: 2020
venue: "Proceedings of the AAAI Conference on Artificial Intelligence (AAAI 2020), Vol. 34"
arxiv: "1911.11641"
doi: 10.1609/aaai.v34i05.6239
summary: Introduces PIQA, a benchmark of two-way multiple-choice questions about physical commonsense, and reports that large pretrained language models score far below humans on it.
review: draft
---

## What it shows

- Defines the task of physical commonsense reasoning as two-way multiple choice question answering: given a goal and two candidate solutions, a model or a human chooses the most appropriate solution, of which exactly one is correct (the section "Dataset"); the caption of Figure 2 notes that in one of its two categories of examples both answers may be technically correct but one is more convenient and preferable.
- Introduces the dataset PIQA, built from goal and solution pairs inspired by instructables.com, with the wrong solution supplied by the annotator as a permutation of the right one that makes it invalid, often subtly, and filtered with the AFLite algorithm to remove annotation artifacts (the section "Dataset").
- Reports that over 16,000 training questions, with about 2,000 for development and about 3,000 for testing, are collected, and that goals average 7.8 words and both correct and incorrect solutions average 21.3 words (the subsection "Statistics").
- Reports accuracies in Table 1: RoBERTa-Large 79.2 on validation and 77.1 on test, OpenAI GPT 70.9 and 69.2, BERT-Large 67.1 and 66.8, against 94.9 for humans on the development set and 50.0 for random chance (the subsection "Results").
- Analyses the errors of RoBERTa by the edit distance between the two solutions and by the word that separates them, finding that it is near chance on relations such as "before", "after", "top" and "bottom" (the section "Analysis").

## Limits

- The benchmark is English and text-only: the paper's premise is that physical commonsense is rarely stated in text, so the task tests what a model can learn about the physical world from language (the Abstract and the Introduction).
- The human baseline is a majority vote of crowdworkers on the development set, and the paper notes that some development errors were in fact correct but needed a web search to verify (the section "Experiments").
- The paper does not report the exact sizes of the three splits: it gives "over 16,000" training pairs and about 2,000 and about 3,000 held out for development and testing (the subsection "Statistics").
- The error analysis is of RoBERTa on the development set, not of every model the paper evaluates (the section "Analysis").
