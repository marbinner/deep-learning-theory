---
type: assumption
summary: "The circuits are found on four variants of the subject-verb agreement task — contrastive pairs that differ only in the grammatical number of the subject — on Pythia-70M and Gemma-2-2B, with autoencoder features and error terms as nodes."
axis: [data, target]
source: "[[marks2024sparse]]"
locator: "Section 3.2; Table 1"
review: draft
---

The behaviour studied is subject-verb agreement on four variants — simple agreement, agreement within a relative clause, across a relative clause and across a prepositional phrase — on two language models, Pythia-70M and Gemma-2-2B. The inputs are contrastive pairs adapted from the data of Finlayson et al. (2021): two inputs that differ only in the grammatical number of the subject, and the model's task is to choose the appropriate verb inflection. The circuits have as nodes the features of a sparse autoencoder applied to the model's residual stream, plus the autoencoder's reconstruction error terms; the circuits are found by a patching method on a train split of the pairs.

```quote
To evaluate our method, we discover sparse feature circuits (henceforth, feature circuits) on Pythia-70M and Gemma-2-2B for four variants of the subject-verb agreement task (Table 1). Specifically, we adapt data from Finlayson et al. (2021) to produce datasets consisting of contrastive pairs of inputs that differ only in the grammatical number of the subject; the model’s task is to choose the appropriate verb inflection.
```

## Remarks

- The assumption names the task, the models and the node type together, because the source states them together: the faithfulness the source reports on held-out pairs is a property of feature circuits on these two models on these four variants.
- It is stronger than "the model is a language model": it fixes the task family and the two model sizes the source evaluates.