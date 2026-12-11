---
type: paper
title: "CCNet: Extracting High Quality Monolingual Datasets from Web Crawl Data"
authors: [Guillaume Wenzek, Marie-Anne Lachaux, Alexis Conneau, Vishrav Chaudhary, Francisco Guzmán, Armand Joulin, Edouard Grave]
year: 2020
venue: "Proceedings of the Twelfth Language Resources and Evaluation Conference (LREC 2020)"
arxiv: "1911.00359"
summary: The paper of the CCNet pipeline, whose first sections describe the Common Crawl archive — its monthly snapshots, its three formats and its size — before filtering it into monolingual corpora.
review: draft
---

## What it shows

- Common Crawl is described as a massive non-curated dataset of webpages in many languages, mixed together in temporal snapshots of the web (Section 1, page 1).
- Every month Common Crawl releases a snapshot of the web obtained by randomly exploring and sampling URLs, each webpage is made available in three formats — raw (WARC), UTF-8 text (WET) and meta-data (WAT) — there is little content overlap between monthly snapshots, and the complete archive consists of petabytes of data collected over 8 years of web crawling (Section 3).
- Each snapshot contains between 20 and 30TB of uncompressed plain text, approximately 3 billion web pages, and the paper counts 60 dumps of Common Crawl at the time of writing (Section 3.1; Section 5.1).
- The paper's subject is not the archive but a pipeline that deduplicates, language-identifies and filters it: on the February 2019 snapshot it obtains 3.2TB of compressed documents in 174 languages, and BERT-BASE models trained on the filtered English corpus outperform those trained on Wikipedia on XNLI (Sections 5 and 5.3).

## Limits

- The paper describes Common Crawl as it stood in 2019, when the archive was 8 years old and 60 snapshots had been released; it states no founding date, no licence and no total number of pages, and its figures are per snapshot.
- It is not the publication that introduced the corpus: Common Crawl is the Common Crawl Foundation's, and the later and current numbers of the archive are taken from the Foundation's page, which the note that cites this paper links by its address.
- The paper is published at LREC 2020 (pages 4003–4012), and the arXiv version of November 2019 that was read here is the same text for the sections cited.
