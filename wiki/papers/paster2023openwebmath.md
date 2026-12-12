---
type: paper
title: "OpenWebMath: An Open Dataset of High-Quality Mathematical Web Text"
authors: [Keiran Paster, Marco Dos Santos, Zhangir Azerbayev, Jimmy Ba]
year: 2024
venue: "International Conference on Learning Representations (ICLR 2024)"
arxiv: "2310.06786"
summary: Releases OpenWebMath, 14.7B tokens of English mathematical web text from Common Crawl with the LaTeX of its equations kept, and reports that 1.4B-parameter models trained on it beat models trained on 20 times as many general tokens.
review: draft
---

## What it shows

- A pipeline that extracts the main text of a web page together with its mathematics — from MathJax delimiters, `<math>` tags and other encodings — filters the documents for English, mathematical content and quality, and removes near-duplicates (Sections 3.3 to 3.7).
- The released corpus: 14.7B tokens in 6.3 million documents, from Common Crawl shards gathered between 2013 and 2023, English-only, with no associated figures (Section 4; Appendix A; Appendix E).
- Models of 1.4B parameters trained for 14.7B tokens on OpenWebMath reach lower perplexity on GSM8k and on six of the seven MATH subjects than models trained on the same number of tokens of The Pile or ProofPile — ProofPile is lower on Intermediate Algebra — and a 50/50 mixture of ProofPile and OpenWebMath has the lowest perplexity of the four (Table 1; Table 2 gives the accuracies).

## Limits

The pipeline was run once, so the paper reports no ablation of its filtering choices, and the thresholds were fixed by manual inspection (Appendix A). The analysis of document subjects is an estimate from a 100,000-document sample clustered with k-means and labelled by gpt-3.5-turbo, and the analysis of site types from a sample of 200 documents labelled the same way; the paper says the former is a source of inaccuracy (Section 4). The paper's evaluation is at 1.4B parameters and 14.7B tokens, and reports perplexity on GSM8k and the MATH subjects and accuracies on MATH-Algebra-Easy and LILA-multiarith (Tables 1 and 2), not downstream reasoning at larger scale.
