---
type: paper
title: "Capacity of the Hopfield-Hebbian dynamics with correlated patterns"
authors: [Mihailo Stojnic]
year: 2026
venue: "arXiv preprint arXiv:2610.38437"
arxiv: "2610.38437"
summary: Derives a first-level Random Duality Theory estimate of the Hopfield-Hebbian capacity for binary archetypes each replaced by correlated examples.
review: draft
---

## What it shows

- Defines an archetype-example correlated pattern ensemble in which each uniformly random binary archetype is replaced by a fixed number of correlated binary examples, with a correlation parameter controlling their quality, and studies Hopfield-Hebbian sequential sign dynamics with Hebbian outer-product weights.
- Develops a Random Duality Theory framework for this correlated ensemble and, on the first lifting level, obtains an explicit capacity characterization as a function of the number of examples per archetype and the correlation parameter.
- Reports that simulations of the dynamics at problem dimensions of order one thousand agree closely with the first-level characterization over the full correlation range and all fixed numbers of examples, closing a gap where spectral approximations deviate at higher correlations.
- Shows analytically that in the fully correlated limit the first-level estimate reduces to the known independent-pattern value of about 0.1379.

## Limits

- The capacity characterization is an estimate from the first level of the Random Duality Theory lifting, not a rigorous proof of an exact phase transition; higher lifting levels are argued to give small corrections but are not implemented.
- The analysis focuses on the full-rank regime, where the number of archetypes times the number of examples per archetype is held larger than one in the proportional limit; it does not cover all loading scalings.
- The paper studies retrieval of an archetype from correlated examples under a specific Hopfield-Hebbian dynamics and small allowed retrieval error, and simulation agreement is reported at the stated finite dimensions rather than arbitrarily large ones.
