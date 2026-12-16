---
type: paper
title: "How do Language Models Bind Entities in Context?"
authors: [Jiahai Feng, Jacob Steinhardt]
year: 2024
venue: "International Conference on Learning Representations (ICLR) 2024"
arxiv: "2310.17191"
summary: Identifies the binding ID mechanism in pretrained language models, by which entities and attributes carry binding ID vectors — a pair of vectors for each shared ID — that mark which attribute belongs to which entity.
aliases: ["Feng & Steinhardt 2024", "Feng and Steinhardt 2024"]
review: draft
---

## What it shows

- Defines the binding task (Section 2): a context gives several entities and attributes, and the model must return the attribute bound to the queried entity.
- Identifies the binding ID mechanism (Section 3): entity and attribute activations encode an abstract binding ID, and a query retrieves the attribute that shares the ID with the entity.
- Tests two predictions of the mechanism by causal mediation on LLaMA-30b on the capitals task with two entity-attribute pairs (Sections 3.1 and 3.2): substituting an entity activation from a source context makes the model believe the entity was replaced by the source entity, and substituting an attribute activation makes it believe the attribute was replaced by the source attribute (factorizability), while swapping the positions of the activations changes little (position independence).
- Finds that binding ID difference vectors can be added to and subtracted from entity and attribute activations by mean interventions: on LLaMA-30b with two pairs, the intervention reverses the binding, lowering accuracy under the original belief from above 99% in the control to below 3% when applied to the entity or the attribute, while applying both cancels and restores accuracy above 97%, and random vectors of the same magnitude leave the binding unchanged (Section 4.1, Table 1).
- Finds that linear combinations of binding ID vectors are valid binding IDs, with nearby vectors confused and distant vectors distinguished, so that binding IDs occupy a continuous subspace with a metric (Section 4.2, LLaMA-13b).
- Reports that binding ID interventions work across the Pythia and LLaMA families and several binding tasks, and that binding vectors computed on one task transfer to another (Section 5, Figure 6 and Table 2).
- Reports that binding IDs are not universal: on a multiple-choice question-answering task with tulu-13b, the activations are bound directly rather than through binding IDs (Appendix E).

## Limits

The findings are empirical observations from causal interventions on pretrained models and synthetic binding tasks, not theorems about what a trained transformer must do. The main analyses use LLaMA-30b on the capitals task with two entity-attribute pairs; the geometry analysis uses LLaMA-13b, and the transfer and generality experiments use whichever models the paper lists. The multiple-choice result in Appendix E is reported for a single instruction-tuned model, tulu-13b, and the paper's account of the attention circuit that compares binding IDs is a speculation, not a measured circuit. The paper also notes a position-dependent bias in the log probabilities and calibrates it away with median-calibrated accuracy, and it reports that the one-hop and three-term binding experiments are in the appendix rather than the main text.
