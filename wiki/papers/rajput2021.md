---
type: paper
title: "An Exponential Improvement on the Memorization Capacity of Deep Threshold Networks"
authors: [Shashank Rajput, Kartik Sreenivasan, Dimitris Papailiopoulos, Amin Karbasi]
year: 2021
venue: "Advances in Neural Information Processing Systems 34 (NeurIPS 2021)"
arxiv: "2106.07724"
summary: Improves the dependence of the memorization size of threshold networks on the minimum distance between points from exponential to almost linear, and proves lower bounds on the neurons and bits needed to memorize.
review: draft
---

## What it shows

- Defines memorization of a dataset by a learning algorithm as the ability to fit any arbitrary labelling of its feature vectors (Definition 1), and studies threshold networks, whose activation outputs one when its argument is positive and zero otherwise. See [[Memorization of a dataset (definition)]] and [[Threshold network (definition)]].
- Proves that a threshold network with almost-linearly many neurons and weights memorizes any dataset of points whose pairwise distances are at least a fixed separation, where the separation is angular or a normalized minimum distance (Theorem 1). The construction has real Gaussian weights only in the first layer; the rest are binary or integer weights. See [[A threshold network memorizes any separated dataset with almost linearly many neurons]].
- Proves that for every separation at most one half there is a dataset of that separation which any threshold network memorizing it needs many first-layer neurons for (Theorem 2). See [[A separated dataset forces a threshold network to use many first-layer neurons]].
- Shows that any learning algorithm that memorizes every sufficiently separated dataset of feature vectors needs at least a linear number of bits to represent its models, and that a matching number of bits suffices (Theorems 3 and 4). On the unit sphere these give a logarithmic dependence on the dimension and on the separation (Corollaries 1 and 2).

> [!notation]
> - $\delta$ — the minimum distance between two training inputs, a positive number.
> - $\mathcal{P}_\delta$ — the packing number of the set of datasets at separation $\delta$.
> - $\mathcal{C}_\delta$ — the covering number of the set of datasets at separation $\delta$.

## Limits

The paper states that it studies memorization only and does not discuss generalization: the authors write that they do not believe their results explain anything about generalization (Section 2). The upper and lower bounds are for threshold networks; the bit-complexity bounds of Theorems 3 and 4 are for any learning algorithm that memorizes separated datasets. The lower bound of Theorem 2 is on the number of neurons in the first layer, not on the total number.
