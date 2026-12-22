---
type: paper
title: "Early learning in large residual networks"
authors: [Vladimir Narovlansky, Boris Hanin]
year: 2026
venue: arXiv preprint
arxiv: "2610.31783"
summary: Computes with diagrams the output of an infinitely deep and wide residual network after a few gradient steps, and argues that at large input dimension it first learns a linear function of the input.
review: draft
---

## What it shows

- Studies residual networks with one weight matrix in each block, the blocks divided by the depth and the output averaged over the width ([[Residual blocks of one weight matrix with the output averaged over the width]]), trained by full-batch gradient descent on the squared loss.
- Takes three limits in a fixed order: width and depth, then the number of examples, then the input dimension $d$ ([[Sample size and then input dimension to infinity after the width and the depth]]).
- Computes the output after one, two and three steps, up to the same order in the learning rates. After one and two steps it equals that of training with the kernel fixed at initialization, and at the third step a part appears that is not linear in the labels ([[After two gradient steps a wide and deep residual network has the output of training with its initial neural tangent kernel]]).
- Organizes the output in powers of $1/d$ with diagrams, and finds that higher powers of the input are suppressed by more and more powers of $1/d$ ([[At large input dimension a wide and deep residual network learns only a linear function early in training]]).
- Derives how the output scale should depend on $d$: $\sqrt d$ for an activation with mean zero under the standard normal distribution, and a constant otherwise. In its simulations with activations of mean zero, training with the larger scale $d$ diverges at large $d$, and with a nonzero mean training with the scale $\sqrt d$ diverges for a shifted $\tanh$ (Section 6, Figures 3 and 4).
- Reports nearly the same behaviour in simulations of blocks with one hidden layer. With a frozen output layer the output is not linear in the labels at first, but still less nonlinear in the input at larger $d$ (Section 7).

## Limits

- The calculation is not rigorous: it has no error bounds, and it is truncated in the learning rate at the order of the number of steps.
- It covers up to three steps. That the structure holds at every later step is a conjecture, for which the paper gives an argument.
- The limits are taken one after the other. Nothing is said about a width, a sample size and an input dimension that grow together, or about a training time that grows with $d$.
- The inputs are standard Gaussian. Data with a few strong directions are not treated.
- The measured power of the nonlinearity in $d$ is close to $-1$, and the paper calls it only suggestive (Section 6).
