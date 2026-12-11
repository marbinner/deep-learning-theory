---
type: paper
title: "Probing Classifiers: Promises, Shortcomings, and Advances"
authors: [Yonatan Belinkov]
year: 2022
venue: "Computational Linguistics, 48(1):207–219"
arxiv: "2102.12452"
doi: 10.1162/coli_a_00422
summary: Reviews probing classifiers, the controls and measures proposed to interpret them, and what a probe's accuracy does and does not show about a model.
review: draft
---

## What it shows

- States the framework of probing classifiers: a model `f` trained on an original task, a representation `f_l(x)` at layer `l`, a probing classifier `g` trained to predict a property `z` from the representation, and a performance measure that depends on the probe, the model and their two datasets (Section 2).
- States that good probing performance is often read as the representation having the property, but that the probe may instead memorize information from the probing dataset, and reviews control tasks (Hewitt and Liang 2019), control functions (Pimentel et al. 2020), control datasets (Ravichander, Belinkov and Hovy 2021) and minimum description length (Voita and Titov 2020) as corrections (Section 4.1 and 4.2).
- States that the framework shows correlations between representations and a property, not whether the original model uses the property, and reviews interventions that remove a property from a representation and measure the change in the model's behaviour (Section 4.3).
- Concludes that absolute claims about representation quality are difficult, that relative claims about how extractable a property is are possible with better controls and metrics, and that causal approaches may reveal which properties the model uses (Section 5).

## Limits

The article is a squib: it reviews the framework and the work of others and reports no experiments of its own. Its statements about what the reviewed methods find are summaries, and the primary results are in the papers it cites.