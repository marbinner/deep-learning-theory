---
type: paper
title: "RedPajama: an Open Dataset for Training Large Language Models"
authors: [Maurice Weber, Daniel Y. Fu, Quentin Anthony, Yonatan Oren, Shane Adams, Anton Alexandrov, Xiaozhong Lyu, Huu Nguyen, Xiaozhe Yao, Virginia Adams, Ben Athiwaratkun, Rahul Chalamala, Kezhen Chen, Max Ryabinin, Tri Dao, Percy Liang, Christopher Ré, Irina Rish, Ce Zhang]
year: 2024
venue: "NeurIPS 2024 Datasets and Benchmarks Track"
arxiv: "2411.12372"
summary: Releases RedPajama-V1, an open reproduction of the LLaMA training corpus of 1.2 trillion tokens from seven sources, and RedPajama-V2, a web-only corpus of 113 billion documents with quality signals for a 50-trillion-token subset.
review: draft
---

## What it shows

- RedPajama-V1 reproduces the seven sources that the LLaMA-1 technical report names — English Common Crawl, C4, GitHub, Wikipedia, books from Project Gutenberg and Books3, arXiv and Stack Exchange — and holds about 1.2 trillion tokens: 878 billion from Common Crawl, 175 billion from C4, 59 billion from GitHub, 26 billion from books, 28 billion from arXiv, 24 billion from Wikipedia and 20 billion from Stack Exchange (Section 3.1, Table 2).
- Each source is rebuilt from the LLaMA report with the paper's own choices where the report leaves a gap: five English Common Crawl snapshots from 2019 to 2023 filtered with CCNet and a fastText Wikipedia-reference classifier that keeps documents scoring at least 0.25, the English C4 from Hugging Face, GitHub files under Apache, BSD or MIT licences filtered by line length, alphanumeric proportion and extension, the Wikipedia dump of 2023-03-20, the PG19 subset of Gutenberg with SimHash near-duplicate removal (Books3 was taken down for copyright), arXiv LaTeX sources with preambles, comments and bibliographies removed and macros expanded, and the 28 largest Stack Exchange sites as question–answer pairs (Section 3.1, Appendix C.1).
- RedPajama-INCITE is a family of 3B and 7B base and instruction-tuned language models trained on RedPajama-V1 on the Summit supercomputer: 800B tokens for the 3B model and 1.001T for the 7B model, at a global batch size of 4M tokens, in fp16 with loss scaling and a linearly decaying learning rate after warmup (Section 3.2).
- RedPajama-V2 is a web-only corpus built from the web-extracted text of all 84 monthly Common Crawl snapshots between 2014 and April 2023, passed through the CCNet pipeline with all perplexity buckets kept and five languages retained (English, German, French, Spanish and Italian); it holds 113.3 billion documents and an estimated 123.7 trillion tokens, counted on a 100-million-document sample with the Mistral BPE tokenizer, and publishes, for a 50-trillion-token subset of the documents, the 46 quality signals used in C4, Gopher, RefinedWeb, the Pretrainer's Guide and DSIR (Section 4, Table 3).
- Ablations with 468M- and 1.6B-parameter decoder-only Llama-2 architectures trained for 100B and 350B tokens show that filtering RedPajama-V2 with the Gopher rules and fuzzy deduplication gives the best aggregated benchmark score among the RedPajama-V2 recipes tried, and comes close to a model trained on RefinedWeb (Section 4.3, Tables 5 and 6).

## Limits

- The ablations are at 468M and 1.6B parameters, and the paper says that larger-scale explorations are required (Conclusion).
- The paper did not run a thorough decontamination analysis against common benchmarks or an analysis of personally identifiable information in the corpus, which it names as limitations (Conclusion).
- The construction of RedPajama-V1 rests on a technical report that leaves several details unstated, and the paper lists the uncertainties it had to resolve (Section 3.1, Appendix C.3).
- RedPajama-V2's token counts are estimates from a 100-million-document sample with the Mistral tokenizer, not an exact count of the corpus (Section 4.2).
- The 7B RedPajama-INCITE model is reported to trail LLaMA-7B on HELM-classic by 4.1 points, which the paper attributes partly to training in fp16 and partly to differences in the reconstructed corpus (Section 3.2.2).
