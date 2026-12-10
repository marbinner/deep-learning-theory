---
type: paper
title: "The Quest for the Right Mediator: Surveying Mechanistic Interpretability Through the Lens of Causal Mediation Analysis"
authors: [Aaron Mueller, Jannik Brinkmann, Millicent Li, Samuel Marks, Koyena Pal, Nikhil Prakash, Can Rager, Aruna Sankaranarayanan, Arnab Sen Sharma, Jiuding Sun, Eric Todd, David Bau, Yonatan Belinkov]
year: 2024
venue: "arXiv preprint; accepted for publication by MIT Press"
arxiv: "2408.01416"
summary: A survey of mechanistic interpretability organised by the causal mediator each method intervenes on, which states causal mediation analysis as the common framework and defines the indirect effect of a component.
review: draft
---

## What it shows

- States the framework of **causal mediation analysis** for neural networks: the computation graph of a model is a causal graph from the input to the output, each intermediate node is a potential mediator, and the influence of a mediator on an output is its **indirect effect**, the difference in a target metric between the model as it runs and the model with the mediator set to a counterfactual value.
- Notes that the counterfactual value of a mediator can come from another input, from a mean over many inputs, from a constant such as zero, or from added noise, and that the choice is conceptually distinct from the choice of mediator and affects which components are identified as influential.
- Taxonomises interpretability studies by the kind of mediator they intervene on — full layers and submodules, basis-aligned subspaces such as neurons and attention heads, non-basis-aligned spaces, and non-linear mediators — and by how the search over mediators is carried out.
- Argues that a good mediator trades off sparsity, generality, selectivity and faithfulness, and that the criteria a study should maximise depend on whether its goal is to explain a behaviour, to verify a mechanistic hypothesis, or to localize a component for editing.

## Limits

The paper is a survey and states no new experiments of its own. Its framework is a proposal for how to organise the field, not a claim that every interpretability method is best described by causal mediation analysis; it says that correlational methods such as sparse autoencoders lie outside the causal framing. The version read is an arXiv preprint of an article accepted for publication by MIT Press (accepted 08 September 2025).
