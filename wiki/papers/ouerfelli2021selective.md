---
type: paper
title: "Selective Multiple Power Iteration: from Tensor PCA to gradient-based exploration of landscapes"
authors: ["Mohamed Ouerfelli", "Mohamed Tamaazousti", "Vincent Rivasseau"]
year: 2021
venue: "arXiv preprint"
arxiv: "2112.12306"
summary: "Runs tensor power iteration from many random starts with large steps and sees that the runs that find the planted direction are not those that started closest to it: the noise carries them there."
review: draft
---

## What it shows

One noisy tensor of order three with a planted direction is given. The algorithm runs a power iteration from many random starts, all on this tensor, and keeps the run whose end fits the tensor best.

- **Experiments** up to dimension 1000: it finds the direction at a weaker signal than the methods that it is compared with.
- **Section 4.3 and Figure 5**: the overlap at the start does not say which runs succeed. A successful run first wanders and then moves to the planted direction. The authors observe that the gradient of the noise starts this move and carries it.
- **Section 3.2** names what the method needs. Among other things these are a large step, and numbers of starts and of iterations that are at least polynomial in the dimension.

## Limits

- The findings are experiments and heuristics. There is no theorem on the number of starts, on the signal that is needed or on the size of the steps.
- The noise is one fixed tensor, not fresh examples at every step.
