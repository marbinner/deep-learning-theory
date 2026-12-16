---
type: paper
title: "Memorization Sinks: Isolating Memorization during LLM Training"
authors: [Gaurav R. Ghosal, Pratyush Maini, Aditi Raghunathan]
year: 2025
venue: "International Conference on Machine Learning (ICML), 2025"
arxiv: "2507.09937"
summary: "Shows that memorization of natural repeated sequences is entangled with general language abilities and hard to remove post hoc, and introduces MemSinks, which isolates memorization in sequence-tied sink neurons."
review: draft
---

## What it shows

- Memorization of natural text sequences repeated during pretraining (100 TinyStories stories repeated 128 times, and at the 360M and 1.7B scale on SlimPajama) is hard to remove after the fact: pruning and integrated-gradients localization remove it only partially, and removing natural sequences degrades the model more than removing atypical canaries (Section 3).
- Gradient flow on a two-layer linear network has an implicit bias toward entangled memorizing solutions: with orthogonal feature initialization and squared loss, it does not converge to the disentangled solution that would isolate the memorized sequence in a direction orthogonal to the generalizing subspace (Theorem 3.1, formalized as Theorem D.3, proved by comparing Frobenius norms with the minimum-norm bias of Theorem D.5).
- Forced localization by gradient masking both weakens generalization and fails to make removal degradation-free: in a simplified two-block SGD setting, dropping the memorization block leaves predictions at least a constant times the number of intervening steps $r$ away from a model trained without the sequence (Theorem 4.1, informal), and at least $r\gamma(1-\gamma)^{r}c^{2}$ times the norm of the input in the formal statement (Theorem F.1).
- In standard training the logit of a memorized example's next token decays linearly in the number $r$ of subsequent gradient steps on other examples, at a rate set by the similarity of their activations to the memorized example's (Theorem H.2), whose bound the paper presents beside the observed learning-forgetting cycles (Section 5.4).
- MemSinks — memorization-sink neurons activated by a sequence identifier, so that each repeated sequence reinforces a different, less-interfered-with subset — accumulates memorization in the sink neurons in the model of Theorem H.3, and empirically removes over 50% of the memorization loss gap of standard training while matching its validation loss, at 360M and 1.7B scale and robust to up to 10% noise in the sequence IDs (Section 5).

## Limits

> [!notation]
> - $r$ — the number of gradient steps taken after the observation of the memorized sequence; the source writes the step count `N` in Theorems 4.1 and F.1 and `m` in Theorem H.2, and the wiki reserves `m` for a width, so this note writes both counts $r$.
> - $\gamma$ — the learning rate of the simplified SGD analysis; the wiki reserves $\eta$ for the learning rate, but this note quotes the source's `gamma`.
> - $c$ — a constant set by the smallest similarity of two sequence embeddings in the source's two-block analysis.

- The theory is for two-layer linear networks with a block-partitioned hidden space, orthogonal output embeddings, bounded weight norms and specific initialization or masking schemes; the transformers it trains are not analyzed.
- The experiments are controlled: 100 TinyStories stories repeated 128 times, or 5,000 repeated documents inside SlimPajama, at up to 1.7B parameters; the paper's own limitations section notes that the impact at larger scales and under adversarial extraction is untested, and that MemSinks needs sequence-ID metadata grouping duplicates.
- MemSinks changes the training procedure; the paper does not measure how much subsequent training a *standardly* trained model needs to erase a repeated sequence, and it varies the number of repetitions, not their spacing.
