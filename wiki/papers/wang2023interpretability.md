---
type: paper
title: "Interpretability in the Wild: a Circuit for Indirect Object Identification in GPT-2 small"
authors: [Kevin Wang, Alexandre Variengien, Arthur Conmy, Buck Shlegeris, Jacob Steinhardt]
year: 2023
venue: "International Conference on Learning Representations (ICLR) 2023"
arxiv: "2211.00593"
aliases: [wang2022interpretability]
summary: Finds a circuit of 26 attention heads in seven classes that carries out indirect object identification in GPT-2 small, and tests it for faithfulness, completeness and minimality.
review: draft
---

## What it shows

- Defines a circuit as a subgraph of a model's computational graph and associates each circuit with a function by knocking out every node outside it, using mean ablation over a reference distribution.
- Studies **indirect object identification** (IOI) on sentences such as "When Mary and John went to the store, John gave a drink to", where the model should predict the name that is not the repeated subject, over 15 templates with random single-token names.
- Finds a circuit of 26 attention heads, 1.1% of the (head, token position) pairs, in seven classes: Name Mover Heads, Negative Name Mover Heads, S-Inhibition Heads, Duplicate Token Heads, Induction Heads, Previous Token Heads and Backup Name Mover Heads.
- Traces the circuit back from the logits with **path patching**, a causal intervention that replaces the activations of one head along a set of paths with those from a counterfactual input, and characterises each class with attention patterns, projections and copy scores.
- Reports that the circuit falls short of the model's mean logit difference of 3.56 by 0.46, or 13% of it, so it reaches 87% of the model's performance; that every node in it has a nontrivial minimality score (at least 1% of the original logit difference); and that randomly chosen or class-sized knockouts leave its incompleteness score small but greedily chosen knockouts reach an incompleteness score of 87% of the original logit difference.
- Uses the circuit to build adversarial examples: passages in which both the subject and the indirect object occur twice lower the logit difference from 3.55 to 1.23 and make the model predict the subject 23.4% of the time.
- Finds that knocking out all Name Mover Heads at once leaves the circuit working with a 5% drop, because Backup Name Mover Heads take over; the paper suggests dropout during training as a possible cause.

## Limits

The analysis covers attention heads only: MLPs, layer normalization and the embedding matrices are not intervened on, and knocking out all MLPs after the first layer breaks the task, so their role is left open. The completeness criterion fails under a greedy search for knockouts. GPT-2 small has 12 layers and 12 attention heads per layer, and the paper reports only a preliminary analysis of GPT-2 medium. The negative and backup heads, the attention patterns of the S-Inhibition Heads and the adversarial behaviour are not fully explained.
