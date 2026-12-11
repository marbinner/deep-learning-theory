---
type: paper
title: "BLiMP: The Benchmark of Linguistic Minimal Pairs for English"
authors: ["Alex Warstadt", "Alicia Parrish", "Haokun Liu", "Anhad Mohananey", "Wei Peng", "Sheng-Fu Wang", "Samuel R. Bowman"]
year: 2020
venue: "Transactions of the Association for Computational Linguistics, volume 8, pages 377-392"
arxiv: "1912.00582"
doi: 10.1162/tacl_a_00321
summary: "Introduces BLiMP, a challenge set of 67 minimal-pair paradigms of 1,000 sentence pairs each that tests language models' sensitivity to grammatical acceptability contrasts in English."
review: draft
---

## What it shows

- Introduces The Benchmark of Linguistic Minimal Pairs (BLiMP), a challenge set of 67 datasets of 1,000 minimal pairs each, pairs of minimally different sentences that contrast in grammatical acceptability and isolate a specific phenomenon in syntax, morphology or semantics, generated from linguist-crafted grammar templates, in mainstream American English and organized into 12 phenomenon categories (Abstract, Sections 1 and 3, Table 1).
- Human validation on Amazon Mechanical Turk, with 20 validators rating five pairs from each of the 67 paradigms, puts aggregate human agreement with the annotations at 96.4% overall and individual human agreement at 88.6%; a paradigm was included only if a majority of validators agreed with BLiMP on at least 4 of its 5 examples (Section 3.4).
- Evaluates whether language models assign a higher probability to the acceptable sentence of each minimal pair, on an $n$-gram LM, an LSTM LM (gulordava2019colorless), GPT-2 and Transformer-XL (Abstract, Section 1).
- Finds that the neural LMs it evaluates appear to have robust knowledge of morphological agreement and of some syntactic phenomena such as ellipsis and control/raising, with weaker evidence of knowledge of argument structure, negative polarity item licensing and the semantics of quantifiers, while all the models it evaluates perform at or near chance on extraction islands; GPT-2, the best of them, performs 8 points below humans overall (Section 1).

## Limits

The benchmark covers only English, in mainstream American English, and the paper says its coverage is not exhaustive and that there is no agreed-upon set of core phenomena (Section 3, Section 3.2). The paper chooses its paradigms with the constraints that they be characterizable by grammar templates and yield sentences equal in length that differ in at most one vocabulary item, and its implementation of each phenomenon is often narrower than the linguistic definition (Section 3.2). The evaluation compares sentence probabilities inside a minimal pair only; the paper notes that sentence probability is a proxy for acceptability only when confounds such as length and lexical content are controlled (Section 2.2), and an appendix experiment reports that alternative well-motivated metrics do not differ drastically from the pairs comparison (Section 1).
