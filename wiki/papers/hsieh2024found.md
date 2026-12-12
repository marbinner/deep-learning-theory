---
type: paper
title: "Found in the Middle: Calibrating Positional Attention Bias Improves Long Context Utilization"
authors:
  - Cheng-Yu Hsieh
  - Yung-Sung Chuang
  - Chun-Liang Li
  - Zifeng Wang
  - Long T. Le
  - Abhishek Kumar
  - James Glass
  - Alexander Ratner
  - Chen-Yu Lee
  - Ranjay Krishna
  - Tomas Pfister
year: 2024
venue: Findings of the Association for Computational Linguistics ACL 2024, 14982–14995
arxiv: "2406.16008"
doi: 10.18653/v1/2024.findings-acl.890
summary: Connects the lost-in-the-middle effect to a U-shaped positional bias in the attention that models give to documents, and removes the bias by calibrating attention against a dummy document.
review: draft
---

## What it shows

- In a Vicuna-7b-v1.5-16k model on the multi-document question answering setup of [[liu2024lost]], the attention that a document receives, averaged over its tokens, all decoder layers and all heads, is U-shaped in its position: documents at the beginning and the end of the context receive more attention than those in the middle. The curve is the same when the documents are shuffled, so the bias does not depend on their content (Section 2.1, Figure 4).
- The response depends strongly on the document at the first position, whether or not the documents are shuffled (Section 2.1, Figures 2 and 3).
- The attention to a document is modelled as the sum of a term for its relevance to the query and a term for its position, and the two are separated by subtracting the attention given to a fixed dummy document. The resulting calibrated attention ranks the relevant document better than uncalibrated attention, query generation and relevance generation (Section 3, Tables 2 and 3).
- Rescaling the attention on the documents according to the calibrated relevance improves multi-document question answering on NaturalQuestions and SynthWiki for Vicuna-7b-v1.5-16k and tulu-2-7b, by 6 to 15 percentage points when the answering document is in the middle, and in 22 of 24 cases overall (Section 4, Figure 5).
- The authors conjecture that the lost-in-the-middle effect is produced by the positional attention bias (Section 2.2).

## Limits

The attention evidence is correlational: the paper says that attention weights have been shown to correlate with generation but not necessarily causally, and it tests the model of Eq. 1 on 100 sampled examples of one model. The calibration needs extra forward passes that grow with the number of documents, which the paper notes as overhead. The experiments are on 7B open models with 8K and 16K context windows on two question answering datasets.
