---
type: paper
title: "Overcoming catastrophic forgetting in neural networks"
authors: [James Kirkpatrick, Razvan Pascanu, Neil Rabinowitz, Joel Veness, Guillaume Desjardins, Andrei A. Rusu, Kieran Milan, John Quan, Tiago Ramalho, Agnieszka Grabska-Barwinska, Demis Hassabis, Claudia Clopath, Dharshan Kumaran, Raia Hadsell]
year: 2017
venue: "Proceedings of the National Academy of Sciences 114 (13), 3521-3526"
arxiv: "1612.00796"
doi: 10.1073/pnas.1611835114
summary: Reports that plain gradient descent on a sequence of tasks erases the earlier ones, and introduces elastic weight consolidation, a penalty weighted by the diagonal of the Fisher information, which learns many tasks in sequence.
review: draft
---

## What it shows

- A fully connected network trained by plain stochastic gradient descent on a sequence of permuted MNIST tasks shows catastrophic forgetting: training on the sequence erases the earlier tasks, which compounds with more training time and with more tasks (Section 2.1, Figure 2A). The source's rendering of Figure 2A inverts the two directions it describes — "the performance for task B falls rapidly, while for task A it climbs steeply" — against what its own account of the setting says (training on task A has stopped when training on task B begins); the note states the observation, not the rendering.
- A fixed quadratic ($\ell_2$) constraint on every weight protects task A from erasure but blocks learning of task B, because the constraint protects all weights equally; stochastic gradient descent with dropout regularization alone does not scale to many tasks (Section 2.1, Figure 2B).
- Elastic weight consolidation (EWC), which penalizes the change of each weight by an amount proportional to its Fisher information for the previous task times the distance from its previous value, learns task B well without forgetting task A, and learns many tasks in sequence with only modest growth in the error rates (Section 2, Equation 3; Section 2.1, Figure 2A).
- On Atari 2600 games played in sequence by a deep Q network with a learned task-recognition module, plain gradient descent leaves the agent able to play at most one game of the set of ten, while EWC lets it learn to play multiple games; the improvement from being given the true task labels instead of the learned ones is modest (Section 2.2, Figure 3).
- The diagonal of the Fisher is a good estimate of which parameters matter, since a single-game agent is more robust to perturbations shaped by its inverse than to uniform ones; but perturbing in the nullspace of the Fisher hurts as much as perturbing along the inverse Fisher, which the authors read as over-confidence that the nullspace parameters are unimportant, and as the likely chief limitation of the implementation (Section 2.2, Figure 3C).
- To assess whether each task depends on the same sets of weights, the source measures the overlap between pairs of tasks' Fisher information matrices: similar tasks (two versions of MNIST with a few pixels permuted) depend on similar sets of weights throughout, while dissimilar tasks (a large permutation) allocate separate capacity in the early layers, with the layers near the output still shared (Section 2.1, Figure 2C).

## Limits

The paper is empirical. On Atari the EWC penalty is activated only after a game has been played for 20 million frames, and the EWC agent does not reach the score of ten separately trained DQNs. The Fisher information enters only through its diagonal, and the authors' own perturbation experiment suggests this under-estimates parameter uncertainty. The MNIST experiments use fully connected networks with rectified linear units, and the tasks are permuted MNIST, one permutation per task; the paper does not report a theory of why the penalty works, beyond the analogy with synaptic consolidation and the Laplace approximation.
