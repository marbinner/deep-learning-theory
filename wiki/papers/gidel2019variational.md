---
type: paper
title: "A Variational Inequality Perspective on Generative Adversarial Networks"
authors: [Gauthier Gidel, Hugo Berard, Gaëtan Vignoud, Pascal Vincent, Simon Lacoste-Julien]
year: 2019
venue: "International Conference on Learning Representations (ICLR 2019)"
arxiv: "1802.10551"
summary: Studies gradient methods for generative adversarial games as variational inequalities on a bilinear example, contrasting simultaneous and alternating updates and analyzing averaging and extrapolation.
review: draft
---

## What it shows

- Section 3.1, Eqs. (10) and (11): the unconstrained bilinear game and its simultaneous and alternating gradient update rules.
- Proposition 1 and Appendix B.1: simultaneous updates on this game diverge geometrically, while alternating updates from any nonzero start stay bounded without converging to zero; uniform averaging makes the alternating iterates converge at a sublinear rate and leaves the simultaneous iterates divergent.
- Proposition 2: on the same example, the extrapolated and implicit updates decrease the squared iterate norm geometrically for $\eta<1$, with closely matching rates.
- Section 3.1 and Figure 1 discuss averaging as a way to damp the oscillations of alternating updates.

## Limits

- The exact statements of Proposition 1 are proved on the unconstrained two-variable bilinear game and extended to the general unconstrained bilinear game in Appendix B.3, and Proposition 1 is deterministic; elsewhere the paper analyzes stochastic gradient estimates for simultaneous VIP updates in Section 4, including ReExtraSGD (Alg. 5), which reuses the mini-batch in the extrapolation step, but it does not compare same-minibatch and independent-minibatch alternating updates.
- The paper has no theorem comparing same-minibatch and independent-minibatch alternating updates.
