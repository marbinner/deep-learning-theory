---
type: paper
title: "No News is Good News: A Critique of the One Billion Word Benchmark"
authors: [Helen Ngo, João G. M. Araújo, Jeffrey Hui, Nicholas Frosst]
year: 2021
venue: "arXiv preprint"
arxiv: "2110.12609"
summary: Argues that the One Billion Word Benchmark is poorly suited to measuring language modeling ability, and shows that models trained on later Common Crawl scrapes perform worse on it over time because of distributional shift.
review: draft
---

## What it shows

- Models trained solely on Common Crawl web scrapes partitioned by year, with the same 128M-parameter decoder-only transformer, achieve higher perplexity on the One Billion Word Benchmark the further the scrape is from the 2011 source of the benchmark: the 2020 scrape worse than the 2016 one, and the 2016 one worse than the 2013 one (Section 3, Figure 2).
- The benchmark's sentence-level extraction and shuffling removes all long-range structure from the text, and prior work has documented examples of decontextualized hate speech within it (Section 2, citing earlier work).
- The authors argue that the temporal nature of news and its distribution shift over time make the corpus poorly suited for measuring language modeling ability, and that it should be used only to assess a model's ability to learn one specific fixed distribution (Sections 2, 4 and 5).

## Limits

- The critique is an argument about what the benchmark measures, with one experiment behind its distribution-shift claim; it does not revise any published result obtained on the benchmark.
