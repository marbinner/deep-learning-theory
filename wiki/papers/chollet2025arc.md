---
type: paper
title: "ARC-AGI-2: A New Challenge for Frontier AI Reasoning Systems"
authors: [François Chollet, Mike Knoop, Gregory Kamradt, Bryan Landers, Henry Pinkard]
year: 2025
venue: arXiv preprint
arxiv: "2505.11831"
summary: Introduces ARC-AGI-2, an upgraded version of the Abstraction and Reasoning Corpus, with tasks designed to test compositional generalization, and reports human calibration and model scores on it.
review: draft
---

## What it shows

- Describes the released ARC-AGI-1 dataset: 400 public training tasks and 400 public evaluation tasks, a private evaluation set of 100 tasks, and a 100-task semi-private evaluation set added in mid-2024 (Section 1.1).
- States the limitations of ARC-AGI-1 that motivate the new version: nearly half of the private evaluation tasks were solved by at least one competition team, with brute-force program search the dominant technique; many tasks could be solved almost instantaneously by humans; and the private set has been reused across competitions (Section 2 and Section 7.1).
- Introduces ARC-AGI-2 with the same input–output grid format, 1x1 to 30x30 grids and 10 colours, and tasks designed for multi-rule and multi-step compositional reasoning, contextual rule application and in-context symbol definition (Sections 3 and 7).
- Reports first-party human calibration: all ARC-AGI-2 tasks were solved by at least two independent non-expert testers, and 75% of human attempts by task were completed (Sections 4 and 5).

## Limits

The paper reports model scores on the semi-private evaluation set (Table 1). Its human study tested volunteers in a conference-room setting, with at most 34 participants at a time (Section 4.1).
