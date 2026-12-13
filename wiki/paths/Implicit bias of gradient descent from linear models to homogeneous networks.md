---
type: path
summary: "Which of the many solutions that fit the data gradient descent picks, from least squares through matrix factorization to homogeneous networks."
prerequisites: []
review: draft
---

For a reader who trains networks and has seen that an overparameterized model can fit its data exactly in many different ways, and wants to know which of them gradient descent picks. At the end they will know the least-squares case, where the selected interpolant has the smallest norm; the classification case, where the norm diverges and the direction converges to the maximum-margin classifier; matrix factorization, where gradient flow from an initialization scaled to zero was conjectured to select the solution of smallest nuclear norm, and where later work shows the selected solution is governed by rank rather than by any norm; the diagonal linear network, where the scale of the initialization moves the implicit bias of gradient flow between the minimum $\ell_2$-norm and the minimum $\ell_1$-norm interpolant; the homogeneous networks, where the parameters go to infinite norm and the normalized direction approaches a stationary point of a margin-maximization problem; and the architectures where the question is still open.

## Steps

1. [[Implicit bias]]: the definition — an algorithm selects among the parameter values that minimize its objective because of the path it takes, and not because the objective prefers that subset.
2. [[Implicit bias of gradient descent]]: the overview of the question for gradient descent, covering least squares, separable classification, homogeneous networks and matrix factorization, and connecting the four settings treated in the pages that follow.
3. [[Minimum-norm interpolation]]: the smallest setting, linear least squares with more parameters than samples, where gradient descent from zero initialization ends at the interpolant of smallest norm and the risk of that interpolant has a closed form.
4. [[Max-margin bias on separable data]]: the classification case, where the loss has no finite minimizer, the norm diverges and the direction converges to the maximum-margin classifier, slowly; where stochastic gradients keep the same maximum-margin direction under the conditions the page states, and mirror geometry selects the maximum-margin direction of the mirror norm.
5. [[Matrix factorization]]: the model in which the fitted object is a product of factors — non-convex in the parameters although linear in the matrix — introduced as the first step toward understanding implicit regularization in complex models.
6. [[Implicit bias in matrix factorization]]: the story of the answer there — a conjecture that the selected matrix has minimum nuclear norm, its proof for commuting measurements, and the counterexamples and greedy mechanism that replaced the norm picture with a rank picture.
7. [[Low-rank bias]]: the phenomenon of trained weight matrices and representations of low effective rank, measured on deep networks beyond matrix factorization — the measurements of [[huh2023low]] — together with the parameter-volume explanation, which remains a conjecture.
8. [[Implicit bias in diagonal linear networks]]: the model in which the selection is a theorem at every initialization scale, given that training reaches an interpolating solution — the scale of the initialization moves the implicit bias of gradient flow between the minimum $\ell_2$-norm and the minimum $\ell_1$-norm interpolant.
9. [[Homogeneous networks]]: the architectures the path ends at — networks whose output scales as a power of the parameters, as with ReLU units and no biases — the property that makes the parameter norm a free direction and leaves the direction of the parameters to be selected by the KKT conditions of a margin-maximization problem.
10. [[Implicit bias of homogeneous networks]]: the network-level result — training drives the parameters to infinite norm, every limit point of the normalized parameters is along a stationary point of the maximum-margin problem, and the loss and the norm follow rates set by the order of homogeneity.
11. [[Implicit bias beyond homogeneous models]]: the open problem the path leads to — what gradient descent selects in networks with normalization layers, residual connections or attention, where the homogeneous story breaks.
