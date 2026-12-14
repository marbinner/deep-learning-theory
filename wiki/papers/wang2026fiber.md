---
type: paper
title: "Fiber Fingerprints of Hidden Learning-State Dynamics"
authors: ["Qinyou Wang"]
year: 2026
venue: "arXiv preprint"
arxiv: "2608.15976"
summary: "Groups learning states by the distributions of their responses to specified future training sequences and studies how much those responses can differ at matched present behavior."
review: draft
---

## What it shows

- Section 2 specifies which outputs are visible now and which sequences of training actions can be applied later. The construction identifies states that give the same future response laws under the specified tests.
- The paper studies what extra information can remain in optimizer memory and examines finite collections of interventions in language models trained with low-rank adapters.

## Limits

The comparison depends on the allowed interventions, horizon and observables. Indistinguishability on a finite set of interventions leaves open what happens on other sequences. The paper also distinguishes exact equality of response laws from agreement up to a tolerance.
