---
type: paper
title: "BASE Layers: Simplifying Training of Large, Sparse Models"
authors: [Mike Lewis, Shruti Bhosale, Tim Dettmers, Naman Goyal, Luke Zettlemoyer]
year: 2021
venue: "Proceedings of the 38th International Conference on Machine Learning (ICML 2021), PMLR 139:6265-6274"
arxiv: "2103.16716"
summary: "Introduces BASE layers, sparse expert layers that route tokens to experts by solving a balanced linear assignment problem, needing no balancing loss and no capacity factor."
review: draft
---

## What it shows

- Token-to-expert assignment during training is formulated as a linear assignment problem that maximizes the total token–expert affinity while every expert receives an equal number of tokens, solved with the auction algorithm; at test time each token is greedily sent to its highest-scoring expert.
- The expert output is mixed into the residual stream softly, with weight the sigmoid of the token–expert affinity, so an expert can learn to specialize without any auxiliary loss.
- In experiments with models of up to 117B parameters trained for about 2.5 days on 128 GPUs, a single BASE layer of 44.4B parameters reaches similar compute efficiency to a re-implemented [[Sparsely-gated mixture of experts]] baseline of 52.5B parameters and a better validation perplexity than a re-implemented Switch baseline of the same size, and a separate ablation finds that interleaving three BASE layers performs best.
- The trained model learns a reasonably balanced assignment with no balancing loss, though the paper reports that its top-1 assignment is less balanced than those of models with an explicit balancing loss and more balanced than the second expert of a [[Sparsely-gated mixture of experts]] model, and that many assignment decisions appear to depend primarily on very local syntactic information.

## Limits

- The balanced assignment is used only during training; at test time the greedy assignment is unbalanced and less efficient.- To mitigate worst-case performance, the auction algorithm is switched to a greedy one after at most 100 iterations.
- Balancing during training can leak information about tokens in the future context, which is why the balanced assignment is not used at test time.
