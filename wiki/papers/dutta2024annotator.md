---
type: paper
title: "ARTICLE: Annotator Reliability Through In-Context Learning"
authors: [Sujan Dutta, Deepak Pandita, Tharindu Cyril Weerasooriya, Marcos Zampieri, Christopher M. Homan, Ashiqur R. KhudaBukhsh]
year: 2024
venue: "arXiv preprint"
arxiv: "2409.12218"
summary: Proposes ARTICLE, which scores human annotators by how well an in-context language model predicts their remaining labels from ten of their annotations.
review: draft
---

## What it shows

- Proposes ARTICLE to estimate annotator quality from self-consistency: for each annotator, 10 of their annotations are placed in an in-context prompt to Mistral-7B-instruct, the model predicts the labels of the annotator's remaining comments, and the F1 score is used as a proxy for consistency (Section 3.1).
- Removes annotators whose F1 score is below a threshold $k$ and then models group-level offense perception with in-context learning (Sections 3.1 and 3.2).
- Evaluates on Toxicity Ratings — 20,000 sampled comments with five annotators each — and VOICED — 2,338 YouTube comments with 726 annotators — finding that in almost all instances the group-level F1 at $k=0.45$ surpasses keeping all annotators, and that ARTICLE outperforms CrowdTruth filtering, while retaining about 70% and 55% of annotators respectively (Sections 4, 6.1, 6.2 and 6.3, Tables 2 and 3).
- Finds that Mistral-7B, Llama3-8B-instruct and GPT-3.5-turbo identify overlapping sets of inconsistent annotators (Jaccard similarity at least 0.60), while their overlap with CrowdTruth is at most 0.40 (Section 6.4, Tables 4 and 5).
- Notes that relying on an LLM can import model bias, that the method does not separate justified disagreement from inconsistency, and that it needs enough annotations per annotator (Section 7).

## Limits

The method measures consistency of one annotator across their own labels, not relative accuracy among several noisy demonstrators; it does not use overlap between annotators on common items to estimate error rates. The paper has no trusted ground-truth labels or theoretical analysis of identifiability, and it evaluates subjective offensive-speech annotation where disagreement can be justified.
