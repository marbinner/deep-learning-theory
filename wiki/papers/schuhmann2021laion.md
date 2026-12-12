---
type: paper
title: "LAION-400M: Open Dataset of CLIP-Filtered 400 Million Image-Text Pairs"
authors: ["Christoph Schuhmann", "Richard Vencu", "Romain Beaumont", "Robert Kaczmarczyk", "Clayton Mullis", "Aarush Katta", "Theo Coombes", "Jenia Jitsev", "Aran Komatsuzaki"]
year: 2021
venue: "Data Centric AI NeurIPS Workshop 2021"
arxiv: "2111.02114"
summary: "Introduces LAION-400M, an open dataset of CLIP-filtered image-text pairs collected from Common Crawl, with their CLIP embeddings, kNN indices and a web demo, and shows that a DALL-E model trains on a subset of it."
review: draft
---

## What it shows

- LAION-400M: 400 million image-text pairs collected from Common Crawl, filtered by CLIP cosine similarity of the image and the alt-text (below 0.3 dropped), released with the pairs' URLs, metadata, CLIP embeddings and kNN indices (Section 2).
- A DALL-E model trained with DALL-E-pytorch on a subset of about 7.2 million randomly picked LAION-400M samples for one epoch produces samples of sufficient quality, as a proof of concept that the dataset can train a text-to-image model (Section 3).

## Limits

- The filtering keeps images whose CLIP cosine similarity with their alt-text is at least 0.3, a threshold the authors selected based on human inspections (Section 2.1.1); the paper does not name the CLIP model of the filter, and reports no measurement of how well each kept pair's text describes its image.
- The release consists of URLs, metadata, CLIP embeddings and kNN indices; users obtain the images themselves with the `img2dataset` library, which downloads them from the URLs (Section 2.1.2).
