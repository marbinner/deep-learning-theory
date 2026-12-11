---
type: paper
title: "Mass-Editing Memory in a Transformer"
authors: [Kevin Meng, Arnab Sen Sharma, Alex Andonian, Yonatan Belinkov, David Bau]
year: 2023
venue: "The Eleventh International Conference on Learning Representations (ICLR 2023)"
arxiv: "2210.07229"
summary: Introduces MEMIT, which spreads a batch of memory updates over the range of critical MLP layers of a transformer and reports editing up to ten thousand associations in GPT-J and GPT-NeoX.
review: draft
---

## What it shows

- Applies causal tracing to GPT-J and finds a range of critical MLP layers, layers 3 to 8, that mediate factual recall at the last subject token.
- Derives a batch update for one linear associative memory: given pre-existing keys with an uncentered covariance and a batch of new key-value pairs, the optimal weight change is a least-squares update whose only statistic of the old keys is that covariance, and whose residual is the desired new values minus their values on the old weights.
- Computes a target hidden vector for each requested memory by gradient descent on the probability of the new object, then spreads the residual between it and the current hidden state evenly over the critical layers and applies the batch update at each layer, recollecting activations after each layer.
- Reports that MEMIT edits 10,000 zsRE facts in GPT-J with efficacy 96.7% and specificity 26.6%, and 10,000 CounterFact facts in GPT-J with an editing score of 85.8, against 50.3 for sequential ROME, 67.6 for fine-tuning with weight decay and 23.1 for MEND.
- Reports the same experiment on GPT-NeoX (20B) with an editing score of 82.0 at 10,000 edits.

## Limits

The method is evaluated on directional (subject, relation, object) associations, not on spatial or temporal reasoning, mathematics, linguistic or procedural knowledge, or symmetric relations. Sequential editing at scale is not studied; later work reports gradual and catastrophic forgetting under repeated ROME and MEMIT edits ([[gupta2024model]]).
