---
type: paper
title: "BeyondWeb: Lessons from Scaling Synthetic Data for Trillion-scale Pretraining"
authors:
  - "DatologyAI"
  - ":"
  - "Pratyush Maini"
  - "Vineeth Dorna"
  - "Parth Doshi"
  - "Aldo Carranza"
  - "Fan Pan"
  - "Jack Urbanek"
  - "Paul Burstein"
  - "Alex Fang"
  - "Alvin Deng"
  - "Amro Abbas"
  - "Brett Larsen"
  - "Cody Blakeney"
  - "Charvi Bannur"
  - "Christina Baek"
  - "Darren Teh"
  - "David Schwab"
  - "Haakon Mongstad"
  - "Haoli Yin"
  - "Josh Wills"
  - "Kaleigh Mentzer"
  - "Luke Merrick"
  - "Ricardo Monti"
  - "Rishabh Adiga"
  - "Siddharth Joshi"
  - "Spandan Das"
  - "Zhengping Wang"
  - "Bogdan Gaza"
  - "Ari Morcos"
  - "Matthew Leavitt"
year: 2025
venue: "arXiv preprint"
arxiv: "2508.10975"
summary: "The BeyondWeb paper of DatologyAI: a synthetic data generation framework for pretraining, tested on 1B-8B models, with one paragraph stating that its curation platform curated the 7T-token pretraining dataset of Arcee AI's AFM-4.5B."
review: draft
---

## What it shows

- BeyondWeb is a synthetic data generation framework that rephrases web documents into diverse, information-dense pretraining data; on 8B models trained for 180B tokens it exceeds RedPajama and the high-quality synthetic subset of Nemotron-CC by +7.1pp and +2.6pp on a suite of 14 benchmarks, with training speedups of 7.7x and 2.7x (Section 1).
- A 3B model trained for 180B tokens on BeyondWeb surpasses all but the strongest of the 8B baseline models trained for the same token budget, among them Cosmopedia, and the gains are consistent across 1B, 3B and 8B scales (Section 1, Section 3).
- Seven lessons about synthetic pretraining data: summarization nearly matches generator-driven approaches; naive continuations cannot breach the data wall; higher-quality seed data helps but is not enough; style matching saturates; diversity in generation strategies matters at trillion-token budgets; rephraser family hardly matters; and rephraser quality does not predict synthetic data quality (Section 1, Section 4).
- BeyondWeb is one part of DatologyAI's full curation platform, which was used to curate the 7T-token pretraining dataset for ArceeAI's AFM4.5B model (Section 1).

## Limits

- The paper is a study of synthetic data generation, not a report on AFM-4.5B: it names AFM-4.5B in one sentence, states that its platform curated a 7T-token dataset for it, and reports no number about AFM-4.5B itself.
- Its experiments train LLaMA-architecture models of 1B, 3B and 8B parameters, not the model it names as a customer.
- It does not describe the curation platform in detail, pointing to its earlier technical deep-dive for the data-selection methods.