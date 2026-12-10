---
type: paper
title: "Grokking modular arithmetic"
authors: [Andrey Gromov]
year: 2023
venue: arXiv preprint
arxiv: "2301.02679"
summary: "Gives analytic weights that solve modular addition and a class of modular tasks in a two-layer network, and reports grokking on those tasks under plain gradient descent without regularization."
review: draft
---

## What it shows

- Sets up a two-layer fully connected network without biases, in the mean-field parametrization, on modular arithmetic tasks: the inputs are one-hot vectors, the target is one-hot, the loss is the squared loss, and a fraction of all pairs is used for training (Section 2); the paper notes that how the training set is sampled affects the critical fraction (Section 4.2).
- Reports [[Grokking on modular arithmetic without explicit regularization]]: with a quadratic activation, full-batch gradient descent and no explicit regularization, the network groks many modular functions once enough epochs are run and the training fraction is large enough.
- Gives the analytic weights of [[Analytic weights solve modular addition in a two-layer quadratic network]] (Claim I): cosines at the frequencies of the cyclic group, with phases whose sum is fixed, which make the output approximate a delta function on the sum of the two residues.
- Generalizes the construction to every operation that is the sum of a function of each operand, and, when the outer function is invertible, to that function applied to the sum: [[Analytic weights solve modular tasks built from two single-variable functions]].
- Reports which modular functions the optimizer groks: operations that are the product of a function of each operand are learned without an analytic solution, sums of two such terms are harder, and one cubic operation does not generalize even for a training fraction above 0.9, and the appendix's learning curve at 0.9 never rises above one per cent (Section 3.2 and Appendix C): [[A cubic modular task is not grokked by a two-layer quadratic network]].
- Introduces the average inverse participation ratio of the Fourier-transformed first-layer weights as a measure of feature formation, and reports that its growth accelerates at the onset of grokking (Section 4.3).

## Limits

The analytic solution is approximate: it becomes exact only as the width grows, and the destructive interference of the other terms is argued through random phases rather than bounded. The paper calls its two results "Claims", and it says it has no analytic solution for modular multiplication, where it reports grokking without knowing the weights. The analytic solution is for a two-layer network with the quadratic activation, the squared loss and one-hot inputs; the paper shows in a figure that the same weights also solve the task with ReLU and GELU at a larger width, and says its empirical results are only mildly sensitive to the choice of activation.
