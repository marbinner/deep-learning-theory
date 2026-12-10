---
type: concept
summary: The smallest parameter norm needed to represent a function, which turns weight decay into a penalty in function space.
home: "[[Expressivity]]"
prerequisites: ["[[Two-layer network (definition)]]", "[[Barron space]]"]
frameworks: []
models: ["[[Two-layer network]]"]
explains: []
status: partial
review: draft
---

> [!claim]
> The representation cost of a function is the smallest norm of the parameters of a network that computes it, and for an unbounded-width two-layer ReLU network on one real input it is the larger of the total variation of the derivative and the absolute sum of the derivative's two end limits — so a penalty on the weights is a penalty on a seminorm of the function.

**Representation cost** asks not which functions a network can compute but at what price in parameters. Fix an architecture and a cost on its parameters; the representation cost of a function is the smallest cost of a parameter vector whose network computes it, extended to functions that the model only approaches ([[savarese2019infinite]], Section 1; [[ongie2026representation]], Section 3). In an unbounded-width network virtually any function can be approximated, so the width itself no longer distinguishes functions; what remains is the cost, and the source calls it the actual inductive bias of learning ([[savarese2019infinite]], Section 1). The construction is general, but the exact expression in terms of derivatives is known for the one-dimensional two-layer ReLU case ([[savarese2019infinite]], Theorem 3.1); a candidate formula for several inputs is a conjecture there, which the source refutes (Claim 5.2), and it leaves the multivariate cost open (Section 5).

## Intuition

A network with more parameters than it needs computes the same function in many ways: units can be split, rescaled or shifted, and the parameter vector of a network that computes a given function is never unique. The representation cost quotients out that freedom: it keeps, of all the parameter vectors that compute a function, only the smallest norm. Two architectures that represent the same functions can therefore induce different costs on them, and the cost is a property of the architecture and of the parameter norm together, not of the function alone ([[savarese2019infinite]], Section 1; [[ongie2026representation]], Section 3).

The definition has three parts, and each does work. The parameter cost fixes what "small" means: a squared Euclidean norm on all weights, a norm that leaves the biases free, or a path norm give different answers. The unbounded width removes the last constraint of the architecture: a function that no finite network represents exactly can still have a finite cost, because wider and wider networks approach it ([[savarese2019infinite]], Section 2). And the extension to the limit is a closure operation on the cost, so the resulting object is a lower semicontinuous function on the space of functions ([[ongie2026representation]], Section 3.3).

What the cost sees is not smoothness. A ReLU network builds functions from hinges, and in one dimension the second derivative of the function is carried by the network's units: the derivative of a ReLU is a step, and the second derivative is a point mass at the unit's threshold. The mass at each threshold is what the second derivative says, and the cheapest representation splits it between the two slopes so that the linear part comes out with the smallest total mass. That total is at least the total variation of the derivative, and it equals it when the end-slope term does not bind — a measure of how much the slope changes, not of how large the values or the derivatives are ([[savarese2019infinite]], Section 3).

## The smallest model that shows it

The smallest case is a network with one hidden layer and one real input. Write the output as an integral of ReLU units against a signed measure over their thresholds: every unit is a hinge of the input at a threshold, sloping up on one side or down on the other, with a weight, and the network's output is the integral of those hinges plus a constant. Differentiating twice, the measure's density is exactly the second derivative of the function, so the function determines the mass at every threshold. The only freedom left is how much of the mass at a threshold goes to the forward-sloping unit and how much to the backward-sloping one, and that choice changes only the linear part of the function. The cost is the total mass of the measure, so the cheapest representation is the one that splits the mass so as to produce the required linear part with the smallest total, which is a one-dimensional convex program ([[savarese2019infinite]], Section 3).

Two examples show what the cost does and does not count. A straight line has zero second derivative, so the first term of the cost vanishes; but its two end slopes are both equal to its slope, so the second term is twice the absolute value of the slope, and the cheapest network that computes a line of a given slope pays for the two units whose difference is the line. The two end slopes of the absolute value cancel, but its derivative jumps by two at zero, and it costs the same as a line of slope one. A function with a large value and a small slope is cheap; a function with a small value and a rapidly changing slope is expensive ([[savarese2019infinite]], Section 3).

The cost also chooses among the functions that fit data. Given finitely many points in one dimension, the interpolant of least cost is the piecewise-linear function through them, with the two outer slopes chosen to keep the end-slope term small; among all interpolants, no smooth curve through the same points has a smaller total variation than the sum of the changes of slope of the spline ([[savarese2019infinite]], Section 3). This is the function-space counterpart of fitting with weight decay: the penalty prefers the interpolant whose derivative changes as little as possible.

## Formal statement

The definition is the general one: a parameter cost, the infimum over the parameters that realize a function, the extension to the limit, and the native space of functions of finite cost ([[ongie2026representation]], Section 3).

![[Representation cost (definition)]]

The results on this page are for one architecture, the two-layer ReLU network of the source: one hidden layer, an unregularized bias in every unit, an unnormalized output sum, and any number of units ([[savarese2019infinite]], Section 2).

![[Two-layer ReLU network with a free hidden bias]]

The exact cost in one dimension is the total variation of the derivative, together with the end-slope term that the linear part of the function contributes ([[savarese2019infinite]], Theorem 3.1).

![[The representation cost of a univariate two-layer ReLU network is the maximum of the variation and the end-slope sum]]

Weight decay is the reason the cost matters for training. The parameter penalty and the function-space penalty are the same penalty, in the sense that the two minimization problems have the same minimizers ([[savarese2019infinite]], Corollary 3.2).

![[Weight decay on a two-layer ReLU network is a penalty on the representation cost]]

The general form of that equivalence does not need the two-layer architecture: for any parametric model, a continuous data-fidelity term makes the two problems share their infima, and minimizers transfer ([[ongie2026representation]], Theorem 3.19).

![[A continuous data-fidelity term makes the parameter and function problems share their infima]]

The function-space problem then has a concrete solution for interpolation: the minimizer is a linear spline whose outer slopes are chosen to keep the cost small ([[savarese2019infinite]], Theorem 3.3).

![[Linear spline interpolation minimizes the representation cost]]

## Evidence and limits

The three results of [[savarese2019infinite]] are proved, and their proofs are the ones that source gives in Section 3: the representation as an integral of hinges, the convex program for the split of the mass, and the comparison of every interpolant with the spline ([[savarese2019infinite]], Section 3). The general equivalence of [[ongie2026representation]] is proved in its Section 3.2. The theorems are exact, but they reach only part of the question.

- **One input only.** The closed form is for functions of one real variable. For inputs in several dimensions the source conjectures that the cost is the integral of the nuclear norm of the Hessian, up to a linear term, and then shows that this cannot be right: a normalized integral of any norm of the Hessian tends to zero for a function that the network represents with positive cost ([[savarese2019infinite]], Claim 5.2). The paper leaves the multivariate cost open (Section 5).
- **Depth is not settled.** The source proves a related result for an architecture of parallel deep ReLU subnetworks: there the squared-norm control becomes a bridge penalty whose exponent is two over the depth, so depth changes the induced cost ([[savarese2019infinite]], Appendix C, Theorem C.1). It says that whether depth changes the bias for a fully connected deep ReLU network is not known (Section 6).
- **The cost is not the Barron norm.** Barron's norm controls the output layer of a sigmoidal network and does not control the norm of its hidden weights; for ReLU units the scales of the two layers interact, and the source argues that controlling one layer without the other is not meaningful for this activation. It adds that Barron's norm is only an upper bound on the induced complexity and is not tight, so its form may be radically different from the induced cost ([[savarese2019infinite]], Appendix B).
- **Training is not covered.** The equivalence is between minimization problems, not between an optimizer and a minimizer. The source's Figure 1 shows two networks trained on the same points that reach different functions of the same optimal cost; which of the minimizers gradient descent reaches is not what the results state ([[savarese2019infinite]], Section 3).
- **Where it has been tested.** The program has been carried to linear convolutional networks, where the parameter penalty becomes a penalty on the blocks of the discrete Fourier transform ([[godfrey2022testing]], Section 4). In nonlinear CNNs trained on CIFAR-10 and ImageNette, Godfrey et al. report that the frequency sensitivity follows the frequency statistics of the training images and follows them more closely as the weight decay grows ([[godfrey2022testing]], Section 5.2).

## Relation to other ideas

- [[Barron space]] is the function space of two-layer networks with a different norm: the smallest expected cost of a distribution over units. [[savarese2019infinite]] compares the Barron norm with the norm that weight decay induces and argues that the Barron norm is only an upper bound on it and is not tight (Appendix B).
- [[Approximation rates]] asks how fast the error falls as the number of units grows. The representation cost leaves the number of units free and asks what the function costs in norm; a target that is cheap in the representation cost is one that networks of growing width represent with a bounded norm ([[savarese2019infinite]], Section 2).
- [[Minimum-norm least squares estimator]] is the linear-model case of the same idea: among the predictors that fit the sample, the one of least norm. In one dimension the representation cost replaces the parameter norm with a penalty on the variation of the derivative, and the minimizer is the linear spline ([[savarese2019infinite]], Section 3).
- [[Weight decay]] is the training procedure whose function-space effect this page describes: the parameter penalty is the cost, and the corollary above identifies the object it penalizes.
- [[Universal approximation theorem]] says that a wide enough two-layer network approximates any continuous function on a compact set. The representation cost asks the next question, what that representation costs, and the answer in one dimension is a total variation rather than a smoothness norm ([[savarese2019infinite]], Section 1).
- The source's own comparison puts the cost beside the classical approximation question: approximation theory counts the number of units needed for a given error, while the representation cost counts the norm needed for exact representation or approximation, and the paper argues that for ReLU networks the norm is the more informative quantity ([[savarese2019infinite]], Section 1 and Appendix B).