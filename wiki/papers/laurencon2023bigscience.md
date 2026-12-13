---
type: paper
title: "The BigScience ROOTS Corpus: A 1.6TB Composite Multilingual Dataset"
authors: ["Hugo Laurençon", "Lucile Saulnier", "Thomas Wang", "Christopher Akiki", "Albert Villanova del Moral", "Teven Le Scao", "Leandro Von Werra", "Chenghao Mou", "Eduardo González Ponferrada", "Huu Nguyen", "Jörg Frohberg", "Mario Šaško", "Quentin Lhoest", "Angelina McMillan-Major", "Gérard Dupont", "Stella Biderman", "Anna Rogers", "Loubna Ben allal", "Francesco De Toni", "Giada Pistilli", "Olivier Nguyen", "Somaieh Nikpoor", "Maraim Masoud", "Pierre Colombo", "Javier de la Rosa", "Paulo Villegas", "Tristan Thrush", "Shayne Longpre", "Sebastian Nagel", "Leon Weber", "Manuel Muñoz", "Jian Zhu", "Daniel Van Strien", "Zaid Alyafeai", "Khalid Almubarak", "Minh Chien Vu", "Itziar Gonzalez-Dios", "Aitor Soroa", "Kyle Lo", "Manan Dey", "Pedro Ortiz Suarez", "Aaron Gokaslan", "Shamik Bose", "David Adelani", "Long Phan", "Hieu Tran", "Ian Yu", "Suhas Pai", "Jenny Chim", "Violette Lepercq", "Suzana Ilić", "Margaret Mitchell", "Sasha Alexandra Luccioni", "Yacine Jernite"]
year: 2022
venue: "Thirty-sixth Conference on Neural Information Processing Systems Datasets and Benchmarks Track (NeurIPS 2022 Datasets and Benchmarks Track)"
arxiv: "2303.03915"
summary: Documents the creation of the ROOTS corpus, the 1.6TB multilingual dataset of 59 languages that the BigScience workshop assembled to train BLOOM.
review: draft
---

## What it shows

- ROOTS is a 1.6 TB dataset spanning 59 languages — 46 natural languages and 13 programming languages — assembled by the BigScience workshop and used to train the 176-billion-parameter BLOOM model (abstract, Section 1.1).
- 62% of the corpus by bytes comes from a community-selected and documented list of language data sources, gathered through the BigScience Catalogue, from the Masader repository, from pseudo-crawled websites and from GitHub code; 38% is text extracted from a pre-processed web crawl, OSCAR version 21.09 based on the Common Crawl snapshot of February 2021, filtered with native speakers (Section 1.1, Section 3).
- The catalogue effort yielded 252 sources, and pseudo-crawling 614 seed domain names gave text datasets for 539 domain names; after merging, deduplication and selection the corpus holds 517 datasets including all three pipelines, and 485 of them are non-empty after quality filtering; the paper names 498 constituent datasets as the ones that come together to constitute ROOTS, without tying that count to the 517 of Section 2 (Sections 1, 2 and 2.2).
- English makes up 30.03% of the corpus by bytes, then Simplified Chinese (16.16%), French (12.9%), Spanish (10.85%), Portuguese (4.91%) and Arabic (4.6%); the code subset spans 13 programming languages with Java, PHP and C++ over half of all documents (Sections 4.1 and 4.2).
- The median size of a document in the corpus is 1,129 bytes (Section 4.1).
- The OSCAR part is filtered on six quality indicators whose cutoffs native speakers set per language, deduplicated with SimHash and substring deduplication, and redacted of four kinds of personally identifiable information by rule (Section 3).

## Limits

- The paper describes a gated preliminary release of a subset of the corpus under the BigScience ethical charter, together with the data tools; the complete release strategy was still being implemented at the time of writing (Sections 1 and 5).
- The corpus is drawn from Common Crawl for 38% of its size, which the authors call a point of tension between comparability with earlier work and values of consent and privacy; the PII pre-processing removes some categories but is far from exhaustive (Appendix A).
- Reliance on medium to large digitized sources over-represents privileged voices and language varieties (Appendix A).
- The language choice was driven by the communities that took part in the effort rather than by a sampling of languages (Section 1.1).
- The numbers above are of the corpus as this paper describes it; the paper gives no token count, only bytes, document counts and sizes.
