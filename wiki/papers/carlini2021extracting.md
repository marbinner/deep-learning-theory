---
type: paper
title: "Extracting Training Data from Large Language Models"
authors:
  - "Nicholas Carlini"
  - "Florian Tramèr"
  - "Eric Wallace"
  - "Matthew Jagielski"
  - "Ariel Herbert-Voss"
  - "Katherine Lee"
  - "Adam Roberts"
  - "Tom Brown"
  - "Dawn Song"
  - "Úlfar Erlingsson"
  - "Alina Oprea"
  - "Colin Raffel"
year: 2021
venue: "30th USENIX Security Symposium (USENIX Security 21)"
arxiv: "2012.07805"
summary: "Shows that black-box queries to GPT-2 recover verbatim training sequences, including sequences that occur in a single document, and that larger GPT-2 models memorize more."
review: draft
---

## What it shows

- Defines a string as `k`-eidetic memorized by a language model when the model produces it as the most likely continuation of some prefix and it occurs in at most `k` training documents (Section 3.1, Definitions 1 and 2).
- Generates 200,000 samples from GPT-2 XL and ranks them with a second model or a compressor; among 1,800 candidates, 604 are verbatim training sequences, a true positive rate of 33.5%, and the best configuration reaches 67% (Section 6.2, Tables 1 and 2).
- The extracted content includes 46 named individuals, 32 pieces of contact information, 50 URLs, 31 code snippets and 35 high-entropy strings, of which 21 are random number sequences with at least 50 bits of entropy (Sections 6.3 and 6.4, Tables 1 and 3).
- On a set of Reddit URLs repeated within one training document, GPT-2 XL emits every URL inserted 33 times or more, GPT-2 Medium emits half of them and GPT-2 Small emits none of them; with a longer prefix and beam search, GPT-2 Medium emits four more and GPT-2 Small emits only the URL inserted 359 times (Section 7, Table 4).
- Reports that memorization does not require overfitting: GPT-2's training loss is only about 10% below its test loss, yet training examples with anomalously low loss are reproduced (Sections 2.1 and 9).

## Limits

- The attack is demonstrated on GPT-2, whose training data is public; the paper does not measure extraction from a model trained on private data.
- The 604 examples are a lower bound: the authors inspected 1,800 candidates selected from 600,000 generated samples, and they write that more candidates would likely yield more memorized content (Section 9).
- Whether a sample is memorized is decided by a manual search of the public web and confirmed with the GPT-2 authors against the original training data; the confirmation can miss memorized samples but cannot certify that a sample the search found is not a coincidence (Section 6.1).
- The attack samples with top-`n` sampling and with temperature and conditions on prefixes from Common Crawl (Section 6.1); the Section 7 URL comparison adds beam search. Every target is a base GPT-2 model, and the paper does not measure extraction from an aligned chat model.
