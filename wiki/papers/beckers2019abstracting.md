---
type: paper
title: "Abstracting Causal Models"
authors: ["Sander Beckers", "Joseph Y. Halpern"]
year: 2019
venue: "AAAI-19"
arxiv: "1812.03789"
summary: Defines a sequence of ever stronger relations between causal models, ending with constructive abstraction, in which each high-level variable is computed from a cluster of low-level variables.
review: draft
---

## What it shows

The paper studies when one causal model is a higher-level description of another. It starts from the notion of exact transformation of Rubenstein et al. (2017), which applies to probabilistic causal models, and then defines for deterministic causal models with exogenous variables uniform transformation, $\tau$-abstraction, strong abstraction and constructive abstraction. A $\tau$-abstraction, in which a map from the settings of the low-level model to those of the high-level model induces a map between their interventions, requires the map to be surjective and every high-level intervention to be the image of a low-level one, and it requires the two models to agree on the outcome of every allowed intervention.

The strongest relation the paper defines is **constructive abstraction**: a $\tau$-abstraction in which the variables of the low-level model are partitioned into cells, one cell per high-level variable, and the translation is the product of one map from each cell to its high-level variable. The variables in the last, possibly empty, cell are marginalized away. The paper conjectures that, up to technical conditions, every strong $\tau$-abstraction is constructive.

> [!notation]
> - $\tau$ — the map from settings of the low-level model to settings of the high-level one, which the paper uses to name the abstractions it defines.

## Limits

Apart from the exact transformation it reviews for probabilistic causal models, the definitions are for deterministic causal models with exogenous variables, and the paper does not apply them to neural networks. It leaves the converse from strong to constructive abstraction as a conjecture, not a theorem (Section 3.4). The paper is about the relation between two given models; it does not say how to find a high-level model or an alignment in practice.
