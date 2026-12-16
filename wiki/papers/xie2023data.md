---
type: paper
title: "Data Selection for Language Models via Importance Resampling"
authors: [Sang Michael Xie, Shibani Santurkar, Tengyu Ma, Percy Liang]
year: 2023
venue: "Advances in Neural Information Processing Systems 36 (NeurIPS 2023)"
arxiv: "2302.03169"
doi: 10.52202/075280-1482
summary: Selects pretraining data by importance resampling to match a target distribution in hashed n-gram features; the KL reduction of the selected data correlates with downstream accuracy.
review: draft
---

## What it shows

- The paper formalizes data selection as matching a target distribution: given a large raw corpus and a smaller unlabeled target sample, it selects a subset of the raw corpus whose distribution in a reduced feature space is close to the target's, and estimates the importance weights in hashed n-gram feature space for tractability (Section 1 and Section 4).
- The selection is done by importance resampling rather than top-$k$ selection: examples are drawn with probability proportional to their importance weight, which balances diversity and relevance and, in expectation, matches the target distribution rather than over-sampling its mode (Section 1 and the coin-flip example in the appendix).
- On hashed n-gram features, the KL reduction of a selected dataset — its average, over the 8 target feature distributions of Section 5, of how much selection lowers the KL divergence to the target relative to random selection — correlates strongly with downstream accuracy: across 8 data selection methods including expert curation, the Pearson correlation is $\rho = 0.82$ (Section 6 and Figure 3).

> [!notation]
> - $\rho$ — the Pearson correlation of the KL reduction of a selected dataset with its average downstream F1, over the 8 selection methods of Figure 3; the source writes it `r`.
- For continued pretraining of a RoBERTa-base model on 25M selected examples from The Pile, followed by fine-tuning on 8 downstream datasets, DSIR reaches 83.76 average F1, above random selection (82.58), heuristic classification (82.88) and manual curation (83.46), at equal training compute and over 5 seeds (Section 5, Table 1).
- For general-domain training from scratch with a BERT-base model on 51.2M selected examples from The Pile, DSIR reaches 82.30 per cent average GLUE accuracy against 80.25 for random selection and 79.85 for heuristic classification, gains the paper reports as 2 per cent and 2.5 per cent; heuristic classification is 0.5 per cent below random selection, which the paper hypothesizes is because The Pile was already filtered once that way (Section 7 and Table 3).
- 100M documents from the whole Pile — over 1.6B examples — are selected in 4.5 hours with hashed n-gram features on a 96-core CPU node, which the paper contrasts with methods that need a neural forward pass, gradients or a reference model per example (Abstract, Section 4 and Section 8).
- A pretraining dataset selected for one domain transfers better to targets within the same domain than across domains: the within-domain F1 is 1.7 per cent higher on average than the cross-domain F1, and choosing the worst pairing rather than the best costs 6 per cent of F1 on average (Section 6).
- The KL reduction can be computed without training a language model, which the paper proposes as a cheap sanity check for data-selection methods (Section 6).

## Limits

- The paper measures downstream accuracy of fine-tuned models, not learning-curve exponents: it does not measure how the test error scales with the number of retained examples, and so does not test whether selection changes a scaling law.
- The n-gram features capture word-level overlap; the paper says a neural feature space may capture semantics better, and its neural-feature variant improves over random selection and heuristic classification but not over the n-gram variant, at much higher feature-extraction cost (Section 9).
- The target distribution for general-domain models is a heuristic (formal text from Wikipedia and books as a proxy for quality); the paper leaves the choice of target distribution to future work (Section 9).
- The general-domain experiments are one architecture (BERT-base), one corpus (The Pile) and one training recipe (50k steps, batch 4096, token length 128); the paper reports no scaling in model size.