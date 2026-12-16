---
type: paper
title: "The Geometry of Truth: Emergent Linear Structure in Large Language Model Representations of True/False Datasets"
authors: [Samuel Marks, Max Tegmark]
year: 2024
venue: "Conference on Language Modeling, 2024"
arxiv: "2310.06824"
summary: Finds linear structure in LLaMA-2 representations of simple true/false statements, shows that probes transfer across datasets and scale, and reports that shifting along probe directions changes the model's true/false judgments.
review: draft
---

## What it shows

- Curates datasets of simple, unambiguous true/false factual statements and uses patching to localize a group of hidden states over the final token of the statement and end-of-sentence punctuation whose activations are causally implicated in the model's TRUE/FALSE prediction (Sections 2 and 3).
- Visualizes these hidden states with principal component analysis and finds that true and false statements separate linearly in LLaMA-2-13B and 70B, with some cases of misalignment between datasets resolving in larger models (Section 4).
- Defines mass-mean probing, which uses the difference between the mean representations of true and false statements as the probe direction, and finds that truth probes generalize across structurally and topically different datasets, with logistic regression, mass-mean probing and contrast-consistent search reaching similar accuracy in the larger models (Section 5, Figures 5 and 9 to 11).
- Reports causal intervention experiments: adding or subtracting a linear probe's truth direction at the localized hidden states changes the model's probability of TRUE versus FALSE on held-out statements from a different dataset, and mass-mean probe directions are more causally effective than logistic regression or contrast-consistent search directions in 7 of 8 conditions despite similar classification accuracy (Section 6 and Table 2).

## Limits

The datasets are curated for simple, unambiguous factual statements and the paper's limitation section says it cannot disambiguate truth from related features such as being commonly believed or verifiable. Only models in the LLaMA-2 family are studied. The interventions act on the localized hidden states of the simple statement templates. The paper also reports that probes trained on `likely` perform poorly on some datasets and that training on `larger_than` with `smaller_than` raised accuracy on `sp_en_trans` without helping the interventions as it did for `cities` (Sections 5 and 6.2).
