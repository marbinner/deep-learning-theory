---
type: paper
title: "Improving Zero-Shot Offline RL via Behavioral Task Sampling"
authors: [Nazim Bendib, Nicolas Perrin-Gilbert, Olivier Sigaud]
year: 2026
venue: "ICML 2026"
arxiv: "2604.25496"
summary: "Shows that uniform task-vector sampling dilutes return variance in high dimension and that sampling task vectors from offline trajectories improves zero-shot offline RL."
review: draft
---

## What it shows

- Casts offline zero-shot RL with successor features or forward-backward representations as training on linear rewards in a learned state embedding, with task vectors sampled from a distribution (Sections 3 and 4).
- Defines the feature occupancy of a policy and the behavioral space of feature occupancies achievable by policies, so that the expected return of a policy on a task vector is their inner product (Section 4, Equations (10) to (14)).
- Proves that for task vectors drawn uniformly from the unit sphere, the expected variance of returns across the policy population equals the trace of the behavioral covariance divided by the task dimension (Section 4.1, Proposition 4.1), and argues this vanishes as the dimension grows in a fixed environment.
- Proposes Behavioral Task Distribution sampling, which extracts task vectors from offline subtrajectories and fits a distribution to them, and reports an average improvement of 20 percent over uniform task sampling across its baselines and locomotion environments (Sections 4.2, 4.3 and 5).

## Limits

The source's experiments cover locomotion tasks from the ExoRL benchmark, and the proof of the high-dimensional limit assumes a fixed environment whose behavioral covariance eigenvalues vanish. The method is bounded by the behavioral support of the offline dataset, and it inherits the linear reward assumption: rewards outside the linear span of the learned features cannot be recovered regardless of task sampling.
