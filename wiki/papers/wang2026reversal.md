---
type: paper
title: "Is the Reversal Curse a Binding Problem? Uncovering Limitations of Transformers from a Basic Generalization Failure"
authors: [Boshi Wang, Huan Sun]
year: 2026
venue: "International Conference on Learning Representations (ICLR) 2026; the arXiv:2504.01928 preprint was posted in 2025, latest version 2026-02-09"
arxiv: "2504.01928"
summary: Conjectures that the reversal curse is a manifestation of the binding problem, finds that concept representations in transformers are inconsistent and entangled, and proposes a JEPA design that breaks the curse without augmentation.
aliases: ["Wang & Sun 2026"]
review: draft
---

## What it shows

- Conjectures that the reversal curse in language models is a manifestation of the binding problem in cognitive science and AI, and hypothesizes two causes from transformers' limitations in conceptual binding: the inconsistency and the entanglement of concept representations (Section 1).
- Confirms that transformers trained with standard language-modelling objectives fail entirely (0.0% accuracy) to learn reversal from surface-level predictions, regardless of architectural variants such as depth or tied versus untied embeddings (Section 3.3).
- Finds experimentally that concept representations of the same entity are inconsistent across positions and entangled with other concepts in the representations, supporting the two hypothesized causes (Sections 3.1 to 3.3).
- Proposes a model design based on JEPA (Joint-Embedding Predictive Architecture) that, in the paper's report, breaks the reversal curse without specialized data augmentation or non-causal masking, and notes that special memory layers supporting disentangled concept representations further improve generalization (Sections 1 and 6).

## Limits

The two causes are conjectures supported by experiments, not theorems; the JEPA design is a proposal evaluated on the paper's own tasks. The paper builds on the reversal-curse literature (Berglund et al. 2023; Golovneva et al. 2024; Allen-Zhu 2024; Zhu et al. 2024; Lin et al. 2024) and positions itself against the data-augmentation and non-causal-objective remedies.