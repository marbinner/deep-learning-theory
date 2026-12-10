---
type: paper
title: "Measuring compositional generalization: A comprehensive method on realistic data"
authors: [Daniel Keysers, Nathanael Schärli, Nathan Scales, Hylke Buisman, Daniel Furrer, Sergii Kashubin, Nikola Momchev, Danila Sinopalnikov, Lukasz Stafiniak, Tibor Tihon, Dmitry Tsarkov, Xiao Wang, Marc van Zee, Olivier Bousquet]
year: 2020
venue: "International Conference on Learning Representations (ICLR) 2020"
arxiv: "1912.09713"
summary: Defines compositional generalization, builds splits that diverge in compound frequency but not in atom frequency, and reports that three encoder-decoder models fall below 20 per cent on them, from above 95 per cent on a random split.
review: draft
---

## What it shows

- Defines compositional generalization as the ability to generalize to composed test examples of one distribution after the components were seen in training on a different distribution (Section 1).
- Introduces distribution-based compositionality assessment: a split is good for measuring the ability when the distribution of atoms is similar in train and test and the distribution of compounds is as different as possible, measured by an atom divergence and a compound divergence (Section 2).
- Introduces CFQ, a dataset of natural-language questions over Freebase with SPARQL logical forms, generated from 443 rules so that the atoms and compounds of every example are recorded (Section 3).
- On CFQ, three encoder-decoder architectures reach 97.4%, 98.5% and 98.0% on a random split and 14.9%, 17.9% and 18.9% on maximum-compound-divergence splits, with 95% confidence intervals of about one point (Section 5.2, Table 4).
- Across a range of splits, the compound divergence of the split is strongly negatively correlated with accuracy: the squared correlation is between 0.81 and 0.88, against 0.11 to 0.22 for the input and output length ratios (Section 5.2).
- The same analysis on SCAN gives 99.9% to 100% on a random split and 1.1% to 6.1% on the maximum-compound-divergence splits (Section 5.3, Table 4).

## Limits

- The architectures are encoder-decoder models of 2019: an LSTM with attention, a Transformer and a Universal Transformer, trained from scratch on the task.
- The compound divergence is computed from the rule applications that generated each example, which requires a dataset generated from a known grammar; the method is not available for data whose compositional structure is unknown.
- The paper reports accuracy, not a mechanism; its reading that the models capture surface structure and not compositional structure is an interpretation of the error analysis in Section 5.2.
