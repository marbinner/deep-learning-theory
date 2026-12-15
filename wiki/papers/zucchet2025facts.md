---
type: paper
title: "How do language models learn facts? Dynamics, curricula and hallucinations"
authors: [Nicolas Zucchet, Jörg Bornschein, Stephanie Chan, Andrew Lampinen, Razvan Pascanu, Soham De]
year: 2025
venue: "Conference on Language Modeling (COLM) 2025"
arxiv: "2503.21676"
summary: Trains small transformers on synthetic biographies, finds that individual-specific knowledge emerges in three phases whose plateau imbalanced individual frequencies shorten, and that hallucinations appear as soon as knowledge does.
aliases: ["Zucchet et al. 2025"]
review: draft
---

> [!notation]
> - $N$ — the number of individuals in the synthetic biography population.
> - $\alpha$ — the exponent of the inverse power law of individual occurrences in the same distribution.

## What it shows

- Trains an 8-layer decoder-only transformer (44M non-embedding parameters, AdamW, cosine schedule without warm-up) on a synthetic biography corpus of $N$ individuals, each described by six attributes drawn from a template pool, with biographies resampled and the sentences permuted (Sections 1.2, 1.4).
- Reports that knowledge acquisition proceeds in three phases: a short first phase learning the generic attribute distribution, a plateau at the no-knowledge baseline whose length grows almost linearly with the number of individuals, then a phase in which subject-attribute associations are learned and knowledge emerges (Section 2).
- Finds that making the individual-occurrence distribution follow an inverse power law with exponent $\alpha$ shortens the plateau, with the optimum between 0.6 and 0.8 irrespective of population size, while excessive imbalance hurts through overfitting (Section 3.1), and that a warm-up on a subset of individuals before uniform training combines the fast transition with full knowledge acquisition (Section 3.2).
- Finds that hallucinations — overconfident predictions on held-out individuals — emerge simultaneously with knowledge of the training individuals, that they are less confident than grounded predictions, and that fine-tuning on new individuals causes a rapid collapse on pre-training individuals, partially mitigated by replay (Section 4).
- Attributes the plateau to the development of attention-based recall circuits and connects the imbalance result to a signal-to-noise account: repetition strengthens the correlation signal between events, speeding up the identification of key relationships (Section 2, Section 5).

## Limits

The experiments run on synthetic biographies with a single template pool and small models; the paper itself calls the data-scheduling result preliminary and task-specific. The hallucination measurement is a preliminary exploration on held-out individuals of one distribution. The connection between the imbalance effect and the frequency of facts in real pre-training corpora is an analogy the paper draws, not a measurement on natural text.