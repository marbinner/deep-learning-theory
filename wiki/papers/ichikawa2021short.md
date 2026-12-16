---
type: paper
title: "Short term memory by transient oscillatory dynamics in recurrent neural networks"
authors: [Kohei Ichikawa, Kunihiko Kaneko]
year: 2021
venue: "Physical Review Research 3, 033193"
arxiv: "2010.15308"
doi: 10.1103/PhysRevResearch.3.033193
summary: Trains recurrent networks on a delayed frequency-comparison task and finds memory encoded in the amplitude of a transient oscillation that slowly approaches a frequency-independent limit cycle.
review: draft
---

## What it shows

- Section II.1 and III.1: recurrent networks trained on a frequency-comparison task with a delay period keep the first signal's frequency in the amplitude of a transient oscillation during the delay; the state passes near a few slow points before approaching a limit cycle that is independent of the input frequency.
- Section III.1: memory is transient rather than an attractor: the trajectory is attracted to a low-dimensional manifold at which the limit cycle sits, and then oscillates with slowly increasing amplitude toward the limit cycle; the slow increase maintains the memory long enough for the task.
- Section III.2: convergence time to the limit cycle is a dozen times longer than the delay and grows with task accuracy during training, while convergence to the limit cycle erases the memory.
- Section III.3-IV: noise training contracts perturbed trajectories toward the low-dimensional manifold, and the transient oscillatory mechanism appears with longer delays, with other comparison tasks, and with excitatory-inhibitory and sparse networks.
- Section IV: the author contrasts this mechanism with encoding continuous memory in multiple fixed-point attractors or a line attractor, and reports that line attractors were not shaped by learning in their task.

## Limits

- The paper is a case study of a small family of comparison tasks with 256 units trained by backpropagation through time and Adam; it does not map out how the mechanism varies with training hyperparameters or task design.
- The analysis of the limit cycle and slow points is numerical in the trained network, while the explanation of robustness uses linearized perturbation analysis rather than a theorem about all trained networks.
- The picture is of one trained solution type (transient oscillation toward a shared limit cycle), not a general classification of all possible memory mechanisms.
