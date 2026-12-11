---
type: paper
title: "Statistical physics of inference: Thresholds and algorithms"
authors: [Lenka Zdeborová, Florent Krzakala]
year: 2016
venue: "Advances in Physics 65(5), 2016"
arxiv: "1511.02476"
doi: 10.1080/00018732.2016.1211393
summary: "A review of inference as a disordered physical system: the posterior as a Boltzmann measure, the quenched and annealed averages, the planted spin glass, phase transitions and thresholds, and the algorithms they suggest."
review: draft
---

## What it shows

- A dictionary between Bayesian inference and statistical mechanics: the posterior is a Boltzmann distribution, the partition function normalizes it, the observations are quenched disorder and the inverse temperature is an auxiliary parameter, equal to one at the posterior (Section I.3.1).
- The high-dimensional limit in which the number of variables and the number of observations grow together, and the three regimes of an inference problem that the phase diagram separates: impossible, possible but hard, and possible and easy (Section I.2.5).
- The free energy density of a disordered system, the quenched average of its logarithm and the annealed average of the partition function, with the proof that the annealed one is at most the quenched one by the concavity of the logarithm (Sections I.3.4 and II.5.1).
- The planted spin glass as the paradigm: its definition, its Nishimori line, and the relation of the planted ensemble to the randomly quenched and annealed ones (Sections II.1 and II.5).
- The replica free energy of linear estimation, its state evolution, and the phase transitions that the free energy and the state evolution locate (Section VI.4).
- The claim that the physics calculations translate into algorithms: belief propagation, approximate message passing, spectral methods, and the computational hardness of the phases the phase diagram identifies (Sections III to V).

## Limits

- The review is pedagogical and organizes results of many papers; the derivations by the replica and cavity methods are heuristic, and the review says where a result has been proved and where self-averaging remains an assumption (Sections I.3.4 and II.5.1).
- Its setting is the teacher-student scenario with a Bayesian student and a known model; it does not treat learning problems in which no model of the data is assumed, nor model selection (Section I).
- The algorithms it reviews are analysed in the same high-dimensional limit; the review says it does not review the literature that solves each problem in practice (Section I).