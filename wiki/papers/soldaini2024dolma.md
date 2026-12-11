---
type: paper
title: "Dolma: an Open Corpus of Three Trillion Tokens for Language Model Pretraining Research"
authors: [Luca Soldaini, Rodney Kinney, Akshita Bhagia, Dustin Schwenk, David Atkinson, Russell Authur, Ben Bogin, Khyathi Chandu, Jennifer Dumas, Yanai Elazar, Valentin Hofmann, Ananya Harsh Jha, Sachin Kumar, Li Lucy, Xinxi Lyu, Nathan Lambert, Ian Magnusson, Jacob Morrison, Niklas Muennighoff, Aakanksha Naik, Crystal Nam, Matthew E. Peters, Abhilasha Ravichander, Kyle Richardson, Zejiang Shen, Emma Strubell, Nishant Subramani, Oyvind Tafjord, Pete Walsh, Luke Zettlemoyer, Noah A. Smith, Hannaneh Hajishirzi, Iz Beltagy, Dirk Groeneveld, Jesse Dodge, Kyle Lo]
year: 2024
venue: ACL 2024
arxiv: "2402.00159"
summary: Curates and releases Dolma, a three-trillion-token English pretraining corpus of web text, code, papers, books, social media and encyclopedic materials, documenting each curation decision with data ablations.
review: draft
---

## What it shows

- Dolma v1.6, as the paper describes it, holds 3,059 billion Llama tokens in 4,367 million documents over six sources — web text from Common Crawl (2,479B tokens), code from GitHub (411B), social media from Reddit (89B), academic papers from Semantic Scholar (70B), books from Project Gutenberg (6.0B) and encyclopedic materials from Wikipedia and Wikibooks (4.3B) — curated from about 200 TB of raw text down to 11 TB (Table 1).
- Each subset is curated with filters chosen by data ablations on 1.2-billion-parameter OLMo-family models trained up to 150 billion tokens: for the web subset (2.28T tokens, §5) the combination of the Gopher and C4-NoPunc quality rules is best and the quality, content and deduplication filters compound one another (Figures 1–3); for the code subset (411B tokens, §6) the [[RedPajama|RedPajama v1]] and StarCoder rules together give lower perplexity on code than the RedPajama v1 rules alone; for the social subset (80B tokens, §7) treating Reddit posts and comments as independent documents beats thread linearizations (Figure 4).
- Training 1.2B-parameter models on 150B-token samples of other open corpora, the model trained on Dolma nearly matches the perplexity of the model trained on the Pile over the diverse domains of Paloma, while holding a much larger fraction of web data (Figure 5).
- The paper validates the corpus end to end by training and releasing OLMo-1B, a 1.2B-parameter decoder-only model, which on the paper's eight-dataset evaluation suite outperforms the most comparable model, TinyLlama, on average (Table 2).

## Limits

- The corpus is English-only by design; language identification may leave a small fraction of non-English text (Limitations).
- The curation decisions were validated only with 1.2-billion-parameter dense autoregressive transformer models and may not hold at larger sizes or other architectures (Limitations).
- The corpus is too large to inspect by hand, so the paper cannot fully describe its content, quality and potential harms (Limitations).
- The numbers in the paper are for Dolma v1.6; the Hugging Face release has moved on to v1.7, whose composition the paper does not describe.
