---
type: paper
title: "The GNAT method for nonlinear model reduction: effective implementation and application to computational fluid dynamics and turbulent flows"
authors: [Kevin Carlberg, Charbel Farhat, Julien Cortial, David Amsallem]
year: 2013
venue: "Journal of Computational Physics 242, 623–647"
arxiv: "1207.1349"
doi: "10.1016/j.jcp.2013.02.028"
summary: "Builds small models of large nonlinear simulations from recorded runs, and gives conditions under which the small model, without compression of the records, repeats the run it was built from."
review: draft
---

## What it shows

- **Consistency** (Section 3.1). An approximation is called consistent if, "when implemented without snapshot compression, it introduces no additional error in the solution at the training inputs". Snapshots are states or other vectors recorded in the training simulations, and the compression is the truncation of their singular value decomposition.
- **Proposition Appendix A.1.** The large model is a nonlinear system of equations in each implicit time step. The reduced model looks for its state in the initial state plus a subspace, and minimizes the norm of the residual with the Gauss–Newton method. Assume that the subspace is spanned by all differences of the states from the initial state, or by all increments from one step to the next, in the run at one training input. Assume also that the initial states agree, that the Gauss–Newton iterations converge, and that the level set they stay in has only one stationary point. Then the reduced model computes the same states as the large model at this training input, in every time step.
- The proof is an induction over the time steps. If the earlier states agree, then the next state of the large model lies in the subspace and makes the residual zero.
- The usual choice, a subspace from the states themselves instead of their differences, does not lead to consistency (Section 3.3.2).
- **Evaluating only a few entries of the residual** (Section 3.4.2, Table 1). Three conditions on the recorded residuals and Jacobians are sufficient for consistency of this further step; the paper takes them from earlier work. Only one of its four procedures satisfies all three, and the authors call it infeasible for most problems. The experiments of Section 6 compare the procedures that satisfy none and one of the conditions.

## Limits

- The equality is for the run from which the subspace was built, and without truncation. For other inputs the reduced model is an approximation.
- Proposition Appendix A.1 covers the reduced model that still evaluates the full residual. It does not cover the complete GNAT method.
- The paper is about simulations of fluids, not about the training of networks.
- What is said here was read in the version on arXiv, of July 2012: Sections 2 and 3.1 to 3.4, the beginning of Section 6.2.5, and Appendices A and B. The journal published a corrigendum in volume 250 (2013), which was not read.
