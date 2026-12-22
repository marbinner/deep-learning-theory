---
type: model
summary: A recurrent network whose state update is linear, so the whole sequence is one convolution with the powers of the recurrent matrix and the recurrence is solvable at initialization and parallel in time.
home: "[[Model systems]]"
prerequisites: ["[[Recurrent networks]]", "[[Recurrent network (definition)]]"]
frameworks: []
explains: []
review: draft
---

> [!claim]
> A linear recurrent network is a [[Recurrent network (definition)|recurrent network]] with the identity activation, so its state is a convolution of the input with the powers of the recurrent matrix: the map is linear, its behaviour at initialization is computable in closed form from the spectrum of that matrix, and its unrolling is a parallel scan — which is what makes it the simplest deep sequence model whose signal propagation and initialization can be computed exactly.

## Definition

![[Linear recurrent network (definition)]]

The source of this page, [[orvieto2023resurrecting]], builds its model from this recurrence in steps: a dense linear recurrence (Section 3.1), the rewrite of a dense linear recurrence as a complex diagonal one with the same spectrum at initialization (Section 3.2), an exponential parameterization of the diagonal entries that keeps every eigenvalue in the unit disk during training (Section 3.3), and the normalization and the initialization near the unit circle that the closed-form forward pass of Proposition 3 calls for (Section 3.4). The model that comes out is named the Linear Recurrent Unit (LRU), and its deep architecture — six layers of recurrent blocks interleaved with nonlinear position-wise blocks, residual connections and normalization — is the one the results on the [[Long Range Arena]] tasks below are measured on.

Two related model systems sit next to it. [[gupta2022diagonal]] replaces the state matrix of the structured state-space model S4 by a fully diagonal one and shows every well-behaved state-space kernel is the kernel of a diagonal state space; a DSS layer computes the same recurrence as the [[Linear recurrent network (definition)|definition above]], with its eigenvalues from the Skew-Hippo initialization of the normal part of the normal-plus-low-rank HiPPO matrix ([[gupta2022diagonal]], Sections 3.3 and 3.4). The gated recurrences — the [[Griffin recurrence]], [[Mamba]] — let the coefficients depend on the input, and are not linear recurrent networks under this definition; neither source names them, and the classification is this wiki's reading of the definition.

## Why theory uses it

- **The spectrum is computable.** At [[Glorot initialization]] the entries of the dense recurrent matrix are i.i.d. Gaussians, and the empirical spectral measure of the matrix converges to the uniform measure on the unit disk — the strong circular law, Theorem 1 of the source. The initialization of the recurrence is a distribution with a limit shape, and the diagonal form that matches it draws its entries uniformly on the disk ([[Uniform eigenvalues on a ring]]).
- **The forward pass has a closed form.** For the diagonal form with the eigenvalues on a ring and a constant or white-noise input, the source computes the expected squared norm of the state at initialization for an untrained network: it is an explicit factor times the squared norm of the input projection, and the factor blows up as the ring approaches the unit circle (Proposition 3 of the source).
- **The unrolling is parallel.** The state at every step is the input convolved with the powers of the recurrent matrix, so all steps are computed by an associative scan instead of one after another; the source measures training speeds matching the deep state-space models as a result (Section 3.2.2, Table 4; Appendix C.1).

## What it reproduces

The empirical case for the model is the match with the deep state-space models on the [[Long Range Arena]] benchmark, with the nonlinearity removed from the recurrence and kept in the position-wise blocks:

![[A deep linear recurrent unit matches the deep state-space models on the Long Range Arena]]

The exponential parameterization keeps every eigenvalue in the closed unit disk during training, which the ablation of the source ties to the tasks that need long-range interactions:

![[The state of a ring-initialized linear recurrent network converges to a closed-form norm that blows up near the unit circle]]

and the initialization of the eigenvalues on a ring near the unit circle, with the learned per-coordinate input scale that the source introduces after the closed-form blow-up (Section 3.4). For Path-X the source reports that the input normalization and the restriction of the eigenvalue phase were both crucial (Section 3.4). The spectrum that [[Glorot initialization]] of the dense form produces is, in the large-width limit, the spectrum of the ring with $r_{\min} = 0$, $r_{\max} = 1$ (the source's Theorem 1 is a statement about the limit of the empirical measure, not about each eigenvalue at finite width):

![[The eigenvalues of a Glorot-initialized recurrent matrix fill the unit disk]]

Training can be followed exactly in a small case: one input, one output, and a recurrent matrix of rank one that is trained through its two factors. The four weight vectors then have ten inner products, and gradient flow closes on them at every number of neurons.

![[Gradient flow on a rank-one linear recurrent network closes on ten overlaps]]

Two such networks can compute the same function and still learn differently, because six of the ten numbers do not enter the loss ([[ger2026learning]], Section 4.1).

## What it leaves out

- **The recurrence itself computes only linear maps.** A linear recurrent network is shift-invariant and linear in the input: it cannot create frequencies the input does not have — a linear RNN scales and shifts the frequencies present in the input and cannot create new ones (Section E.1.1 of the source). The expressivity argument for deep linear stacks — the spectral effect of the ReLU, the Koopman lift — is an argument that interleaving the linear recurrence with nonlinear position-wise blocks is sufficient to approximate nonlinear transition maps, not a theorem about trained networks.
- **The results are on six classification tasks.** The benchmark is the [[Long Range Arena]]; [[gupta2022diagonal]] reports no generation, language modelling or pretraining experiment and leaves those to future work (Section 5), and the experiments of [[orvieto2023resurrecting]] are the six tasks of the benchmark.
- **The closed-form forward pass is at initialization, for two input processes.** Proposition 3 is a statement about the expected squared norm of the state of the untrained network for a constant or white-noise input; what training does to the eigenvalues, and what the state does on a general input, are not covered by it. The ten overlaps above cover training for a recurrent matrix of rank one only; the number of overlaps grows with the square of the rank ([[ger2026learning]], Appendix D).
- **No figure on this page.** No figure of the wiki plots the spectrum of a linear recurrent matrix or the forward-pass factor of Proposition 3, so the page names none; the numbers above are read off the tables of the sources.

## See also

- [[Recurrent networks]] for the architecture with the nonlinearity kept in the recurrence, and [[Recurrent network (definition)]] for the general form.
- [[Diagonal state space model]] for the state-space view of the same convolution, with the structured initializations of S4.
- [[Vanishing and exploding gradients]] and [[Signal propagation at initialization]] for the propagation phenomena the spectrum of the recurrent matrix controls.