---
type: paper
title: "The FineWeb Datasets: Decanting the Web for the Finest Text Data at Scale"
authors:
  - "Guilherme Penedo"
  - "Hynek Kydlíček"
  - "Loubna Ben allal"
  - "Anton Lozhkov"
  - "Margaret Mitchell"
  - "Colin Raffel"
  - "Leandro Von Werra"
  - "Thomas Wolf"
year: 2024
venue: "arXiv preprint"
arxiv: "2406.17557"
summary: Introduces FineWeb, 15T tokens of filtered and deduplicated English Common Crawl text from 96 snapshots, and FineWeb-Edu, the 1.3T-token subset that an educational classifier trained on Llama 3 annotations keeps.
review: draft
---

## What it shows

- FineWeb is a 15-trillion token dataset of English text from 96 Common Crawl snapshots, built by extracting the text of the WARC files with trafilatura, filtering with a fastText language filter (score at least 0.65) and MassiveText and C4 heuristics, deduplicating each snapshot on its own with MinHash, and anonymizing email addresses and public IP addresses (Sections 3.2 to 3.7).
- FineWeb-Edu is the 1.3-trillion-token part of FineWeb that an educational quality classifier keeps: a linear regression on top of the frozen Snowflake-arctic-embed-m encoder, fine-tuned on 410,000 synthetic annotations of Llama-3-70B-Instruct, which scores webpages from 0 to 5 with an additive scale and was set to keep documents of score at least 3 (Section 4).
- A threshold of 3 left 1.3T educational tokens, and scoring the 15 trillion tokens of FineWeb took 6,000 H100 GPU hours (Section 4). The paper gives no share of FineWeb that the threshold removed; the dataset card of the released corpus says it removed 92%.
- A 1.71B-parameter Llama model trained on 350 billion tokens of FineWeb-Edu reaches a higher benchmark score than one trained on FineWeb, with MMLU going from 33% to 37% and ARC from 46% to 57% (Section 4).
- The educational classifier favours topics such as "Education, Learning, Teaching" and "History, Culture, Politics" and down-samples "Business, Finance, Law", "Entertainment, Film, Theater" and "Places, Travel, Real Estate" (Section 4.1).
- Both datasets are released under the ODC-By licence, with the educational classifier and the processing code with them (Appendices B and C).

## Limits

- The comparisons between datasets are made with models of 1.71B parameters trained on 28 billion or 350 billion tokens, so they say nothing about larger runs (Sections 3.1 and 4).
- The paper does not state how many documents FineWeb-Edu holds, only the number of tokens; the token counts are measured with the GPT-2 tokenizer.
- The topic distribution is read off 50k samples of each dataset embedded with a sentence-transformer model and projected to 2D with UMAP, then clustered with DBSCAN (Section 4.1); the domain fit off the macro average perplexity of six checkpoints on the domains of Paloma (Section 4.2); and the bias analyses off samples of around 10 billion GPT-2 tokens of each dataset (Appendix G).
