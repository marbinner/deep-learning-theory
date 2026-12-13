---
type: paper
title: "Highway Networks"
authors: [Rupesh Kumar Srivastava, Klaus Greff, Jürgen Schmidhuber]
year: 2015
venue: "ICML 2015 Deep Learning workshop, extended abstract; the full version of this work is 'Training Very Deep Networks', Advances in Neural Information Processing Systems 28 (NIPS 2015), at arXiv:1507.06228"
arxiv: "1505.00387"
doi: 10.48550/arXiv.1505.00387
summary: Gives the layer output a learned gate that decides how much of the input passes straight through, and reports that highway networks of up to 100 layers train where plain networks of the same depth do not.
review: draft
---

## What it shows

- Replaces the fixed identity shortcut of a residual block by a gate: the output of the layer is a convex combination of its transformed input and of the input itself, the mixing weights learned (Equation 3, Section 2). Both branches are parametrized functions of the input, the gate branch a function whose components are sigmoids.
- Sets the bias of the gate to a negative value at initialization, so that the network is initially biased towards carry behavior; this scheme does not depend on the form of the transformation (Section 2.2).
- Reports on MNIST, with plain and highway networks of a matched parameter count (50 units per highway layer, 71 per plain), that at 10 layers the two are close, that the plain one degrades as the depth grows from ten to a hundred layers, and that the 100-layer highway network reaches a training error an order of magnitude below the 10-layer plain one and on a par with it (Figure 1, Section 3.1).
- Reports that the highway networks always converge significantly faster than the plain ones (Section 3.1).
- Reports that a similar 900-layer highway network on CIFAR-100, at 80 epochs and still training, "so far has shown no signs of optimization difficulties", without reporting its accuracy (Section 3.1); the MNIST comparison itself goes up to 100 layers.
- Says that the two limits of the gate, the plain layer and the pass-through, "can never be exactly true", since the gate is a sigmoid and takes values strictly between 0 and 1 (Section 2.2).
- Reports on CIFAR-10 that convolutional highway networks of 11 and 19 layers, trained directly by backpropagation, reach a test accuracy of 89.18% and 92.24%, against 89.01% and 91.61% for the FitNets of the same depths trained with a pre-trained teacher (Table 1, Section 3.2); the table marks two of the four highway networks with a star, trained on 40K of the 50K examples — a 19-layer and a 32-layer network, the latter of which this note does not quote — while the two it quotes are trained on the full set (Table 1 caption).

## Limits

- The paper states no theorem and gives no analysis of why the gate helps. Its account of the MNIST results is read off the learned gates in a figure: "highway networks actually utilize the gating mechanism to pass information almost unchanged through many layers" (Section 4, on the block outputs of Figure 2).
- The comparison of highway and plain networks is on one dataset, at four depths, with the width of each held fixed and the hyperparameters of each chosen by a random search of 40 runs; no confidence intervals are given.
- The comparison with FitNets is at two depths on CIFAR-10, and two of the four highway networks in the table are trained on 40,000 of the 50,000 training examples rather than all of them.
- Nothing here says what happens when the solution needs a layer to move its input far away rather than to add to it; the paper does not test that. The full paper of this work is at arXiv:1507.06228, which this note does not read, and the residual networks it compares against are those of [[he2016deep]], which this paper does not report.