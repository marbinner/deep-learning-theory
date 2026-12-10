---
type: paper
title: "Message-passing algorithms for compressed sensing"
aliases: [Message Passing Algorithms for Compressed Sensing]
authors: [David L. Donoho, Arian Maleki, Andrea Montanari]
year: 2009
venue: "Proceedings of the National Academy of Sciences 106 (45), 18914-18919 (2009); arXiv preprint 0907.3574"
arxiv: "0907.3574"
doi: 10.1073/pnas.0909892106
summary: Introduces the AMP algorithm for sparse recovery from underdetermined linear measurements, and a state evolution whose phase boundary matches the one proved for linear programming in simulations and, as a theorem, as undersampling vanishes.
review: draft
---

> [!notation]
> - $A$ — the measurement matrix: an $n \times N$ matrix with i.i.d. $\mathcal{N}(0, 1/n)$ entries, as in [[Approximate message passing (algorithm)]].
> - $N$ — the number of unknowns of the measurement model: the length of the signal.
> - $\delta$ — the undersampling fraction $n/N$, held fixed as $n, N \to \infty$.
> - $z^t$ — the residual of the $t$-th step of AMP.
> - $\Psi$ — the MSE map of state evolution, the scalar function that sends the formal mean squared error at one step to the next.
> - $g_t$ — the scalar nonlinearity of AMP applied at step $t$; the source writes it $\eta_t$.
> - $\rho$ — the sparsity in the large-system limit: the number of nonzero coefficients of the signal per measurement.
> - $\chi$ — the signal model of the three canonical problems: $+$ for nonnegative, $\pm$ for signed, $\Box$ for entries in $[-1, 1]$.

## What it shows

- Introduces the AMP algorithm (equations (1) and (2)): an iterative thresholding scheme for $y = A x^\star$ with $A$ an $n \times N$ matrix with i.i.d. $\mathcal{N}(0, 1/n)$ entries and $n < N$, which adds to the residual the Onsager reaction term $\frac{1}{\delta} z^{t-1} \langle g'_t(A^\top z^{t-1} + x^{t-1}) \rangle$, derived from belief propagation on the complete bipartite graphical model of the measurements (Sections I-A, I-G).
- Derives state evolution (Definition I.1): a scalar recursion $\sigma_{t+1}^2 = \Psi(\sigma_t^2)$ on the mean squared error, with $\Psi$ the MSE map, a single scalar function of one variable that tracks the formal MSE of the algorithm (Section I-E).
- Proves (Proposition I.2) that for the three canonical signal models — sparse nonnegative, sparse signed, and entries in $[-1, 1]$ — the sparsity threshold of state evolution is independent of the distribution of the nonzero coefficients.
- Finds numerically (Finding 1) that the state-evolution threshold equals the phase transition $\rho_{\mathrm{CG}}$ at which, in the large-system limit, linear-programming reconstruction typically fails, a curve earlier computed by combinatorial geometry, and proves the two agree asymptotically as the undersampling fraction goes to zero, for $\chi \in \{+, \pm\}$ (Theorem .4, supporting information).
- Finds numerically (Finding 2, Section I-H) that for AMP the formal MSE, the false alarm and missed detection rates and the success or failure of convergence all match the state evolution to within experimental accuracy; proves (Proposition I.2) that the threshold does not depend on the coefficient distribution and reports it numerically (-R); and reports the same insensitivity to the matrix ensemble, including partial Fourier measurements (Section III-C, -S).
- Characterizes optimally tuned AMP (Theorem I.3): for sparsity below the state-evolution threshold the formal MSE decays to zero at least exponentially fast, and above it it does not.

## Limits

- The agreement of state evolution with the actual behaviour of AMP is numerical (Monte Carlo at signal lengths of order $10^3$), not proved: the paper's own rigorous statement about the equivalence of the two phase boundaries is only the limit $\delta \to 0$ (Theorem .4), and it is a statement about the phase diagram, not about the error at a given finite size.
- The analysis is for linear measurements with i.i.d. Gaussian matrix (universality beyond it is numerical, Section III-C and supporting information), noiseless measurements $y = A x^\star$, and the three canonical sparsity models; the algorithm and its state evolution are stated for those settings.
- The claim that AMP performs as well as linear programming is asymptotic and numerical; the paper itself notes that an inappropriately tuned version does not (Section I-I).