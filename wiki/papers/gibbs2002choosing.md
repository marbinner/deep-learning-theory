---
type: paper
title: "On choosing and bounding probability metrics"
authors: [Alison L. Gibbs, Francis Edward Su]
year: 2002
venue: International Statistical Review
arxiv: "math/0209021"
summary: A survey of ten probability metrics and divergences, with their definitions, bounds between them, and examples where the metric changes the rate of convergence.
review: draft
---

## What it shows

- Reviews ten metrics and divergences on probability measures: discrepancy, Hellinger distance, relative entropy, Kolmogorov metric, Lévy metric, Prokhorov metric, separation distance, total variation distance, Wasserstein metric and the chi-squared distance, with their definitions and the spaces on which each is defined (Section 2).
- Notes that the square of the Hellinger distance, relative entropy, total variation distance and chi-squared distance are instances of f-divergences, and gives the choices of the convex function that yield each (Section 2, after Eq. (4)).
- Collects and proves bounds between the metrics in Section 3: Prokhorov against Wasserstein and discrepancy; total variation against discrepancy, Prokhorov, Hellinger and separation; relative entropy against total variation, Hellinger and chi-squared; and chi-squared against Hellinger and total variation. The authors summarize the relations in Figure 1.
- States when each metric metrizes weak convergence, and shows in examples that rates and qualitative behavior of convergence depend on the metric (Sections 4 and 5).

## Limits

- The bounds are one-way relations or comparisons on restricted spaces: for instance, the relation between Hellinger and total variation is two-sided, while the bound of total variation by relative entropy holds for countable state spaces, and there is no general upper bound of Wasserstein by total variation unless the space has bounded diameter.
- The paper is a review and collects bounds proved elsewhere, together with several new bounds; it does not develop the wider theory of f-divergences, for which it refers to Csiszár.
- Several examples in Section 5 compare convergence rates of Markov chains and random walks; they are illustrations of the metrics, not theorems about learning.
