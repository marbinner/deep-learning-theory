---
type: path
summary: "Modular arithmetic, grokking, sudden transitions in training, and what developmental interpretability measures of them."
prerequisites: []
review: draft
---

For a reader who trains networks and has seen a test curve stay flat and then rise, or a loss stay flat and then drop, and wants to know what the pages behind such a curve say. At the end they will know the task family the effect was first measured on, the accounts of grokking and of abrupt transitions that the wiki holds, the solvable models in which a transition of an idealised trained model is computed exactly, and what their limits leave out, what developmental interpretability reads off the checkpoints of a run, and the open problem that asks when and why a capability appears suddenly.

## Steps

1. [[Transformers]]: the architecture the effect was first measured on, and what trained transformers of one and two layers are reported to compute, including the delayed generalization on binary operation tables that the path begins from.
2. [[Modular arithmetic tasks]]: the exact testbed — a table of a binary operation on residues with a fraction of its pairs held out, small enough to enumerate, whose target is known, and for addition in a one-layer transformer the learned solution has been read as an algorithm.
3. [[Grokking]]: the phenomenon itself: training accuracy near one while validation stays at chance for a long stretch, then a late rise, at the data fractions where the effect is pronounced; the settings where it appears, the accounts the page groups — in the circuit, in weight decay, in a lazy start, in the optimizer and in a solvable phase transition — and what removes it.
4. [[Slingshot mechanism]]: the account that looks in the optimizer rather than the objective: late in training the last-layer norm cycles under an adaptive optimizer with no explicit regularization, and grokking is reported at the onset of those cycles, almost exclusively and absent when the cycles are suppressed.
5. [[Abrupt transitions in training]]: the sibling pattern in which the training loss itself is stuck on a long plateau and then drops sharply with accuracy rising. The solvable phase-transition models are of grokking, not of this drop; the page says so and names what is missing.
6. [[Phase transitions in learning]]: the wiki's physics vocabulary — control, order parameter, critical value, exponent — under which it reads the capacity, symmetry-breaking and grokking transitions together, and what each of them does not say.
7. [[Developmental interpretability]]: the measurements a few papers make of one run through its checkpoints, on different models and tasks: the generalizing circuit forming while the losses are flat, induction heads forming in the window where in-context learning jumps, and structures that a later checkpoint has and an earlier one lacks.
8. [[Induction heads]]: the sharpest developmental measurement the wiki holds: heads that complete a repeated pattern, forming in a narrow early window exactly where the in-context learning score jumps, with the one-layer model the exception: no induction heads form and its in-context learning score stays small, though the smeared-key variant gives it in-context learning.
9. [[Emergent capabilities]]: the same question on the scale axis instead of the training-time axis: abilities reported to appear abruptly with model size, and the argument — which the paper reporting the jumps does not accept for its generative tasks — that some of the sharpness is an artefact of the metric.
10. [[Origin of abrupt capability transitions]]: the open problem the path leads to, which the page states as two questions rather than one: whether a reported jump is in the model or in the measurement, and what sets the scale or the step at which it happens.
