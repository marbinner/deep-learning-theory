---
type: paper
title: "Demystifying Verbatim Memorization in Large Language Models"
authors: [Jing Huang, Diyi Yang, Christopher Potts]
year: 2024
venue: "Conference on Empirical Methods in Natural Language Processing (EMNLP) 2024"
arxiv: "2407.17817"
doi: "10.18653/v1/2024.emnlp-main.598"
summary: "Continues pretraining of Pythia checkpoints with injected sequences repeated at controlled frequencies, showing that non-trivial repetition is necessary for verbatim memorization and that later checkpoints memorize longer sequences."
review: draft
---

## What it shows

- A controlled sequence-injection framework on Pythia 160m, 2.8b and 6.9b: each injected sequence is repeated uniformly every $m$ training steps from a random offset, replacing one sequence of the corpus stream, so that model quality, sequence content and repetition frequency are varied independently (Section 3).
- Non-trivial amounts of repetition are necessary for verbatim memorization: after a single injection at batch size 128 the 6.9b model reproduces only about 12 tokens of an injected sequence at peak, and shuffled sequences only about 5, so purported single-shot memorization is largely an illusion of templates, variants and inductive patterns (Section 4.2).
- Later checkpoints memorize longer sequences, at fixed injection frequency and for both in-domain and shuffled sequences, so memorization grows with language-model quality rather than only with size (Section 4.3); in-domain sequences are memorized more than shuffled ones (Section 4.4).
- Memorized generation is triggered by distributed abstract states across tokens rather than by a local representation of the trigger, and cross-model interchange interventions show that most layers producing the first memorized token reuse components learned from general language modelling ($R_{i,1}$ above 50% for the majority of attention and MLP layers; Section 4.5 and 4.6).
- Unlearning by gradient ascent, sparse fine-tuning or neuron pruning, evaluated on position- and semantic-perturbed prompts (following Stoehr et al. 2024, on a GPT-Neo 125M model with a 50-token trigger prompt and continuation), extracts 10–15 more tokens of the memorized text on average than on the trained prompt, raising fully extractable sequences from 22% to 56% for gradient ascent and sparse fine-tuning; pruning under position perturbations is the more robust method (Section 5.2).

## Limits

- Experiments are on the Pythia family up to 6.9b parameters on deduplicated Pile data; the paper's limitations note the constraint to fully open models and ask whether the findings generalize to other families.
- Repetition frequency is varied (Section 4.3 continues from checkpoints at two frequencies, every 50K and 10K examples, and Appendix A.1 hand-selects a realistic range of about every 10K to 100K examples), but the spacing between repetitions is held uniform; no experiment compares spaced with blocked repetition, and none measures how much subsequent training would erase a memorized sequence.
