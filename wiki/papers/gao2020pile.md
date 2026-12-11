---
type: paper
title: "The Pile: An 800GB Dataset of Diverse Text for Language Modeling"
authors: [Leo Gao, Stella Biderman, Sid Black, Laurence Golding, Travis Hoppe, Charles Foster, Jason Phang, Horace He, Anish Thite, Noa Nabeshima, Shawn Presser, Connor Leahy]
year: 2020
venue: "arXiv preprint"
arxiv: "2101.00027"
summary: Introduces the Pile, an 825.18 GiB English text corpus of 22 components for training large language models, and evaluates GPT-2 and GPT-3 on it and models trained on it against Common Crawl corpora.
review: draft
---

## What it shows

- The Pile is 825.18 GiB of English text in 22 components, 14 of them introduced by the paper, mixed by weights that give high-quality components up to three epochs each, for an effective 1254.20 GiB (Section 1, Table 1).
- GPT-2 and GPT-3 were not trained on the Pile. On the paper's measure of the change in bits per byte from the Pile-trained GPT-2 to GPT-3, relative to OpenWebText2, GPT-3 performs poorly on research and academic components (PubMed Central, PubMed Abstracts, ArXiv), domain-specific ones (FreeLaw, HackerNews, USPTO Backgrounds) and ones that are not mostly natural language (GitHub, DM Mathematics) (Sections 3.2–3.3, Figures 2–3).
- In a size-controlled comparison of architecturally identical 1.3-billion-parameter models trained on 40 GB subsets, the model trained on the Pile beats the CC-100 and raw Common Crawl models on every component of the Pile (Table 4) and improves on WikiText while changing LAMBADA little (Table 3).
- The Pile is 97.4% English by fastText; most documents are short with a long tail of long ones; and the paper documents the topical distribution, the profanity and the bias co-occurrences of the components (Sections 5–6).

## Limits

- There was no Pile-wide deduplication: only OpenWebText2 and Pile-CC were deduplicated within themselves, at a duplicate rate of 28% and 26% (Appendix D.2).
- The paper removed no overlap between the training set and downstream evaluation data, and asks users to do so for evaluations other than the Pile's own (Appendix D.3).
- The training comparison is of 1.3-billion-parameter models on 40 GB subsets of each corpus, not of the largest models or of the full Pile (Section 4).
