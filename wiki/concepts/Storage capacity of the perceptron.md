---
type: concept
summary: "The number of random patterns a single unit can store, from Cover's result at zero margin to Gardner's calculation."
home: "[[Expressivity]]"
prerequisites: ["[[Perceptron]]"]
frameworks: ["[[Replica method]]", "[[Statistical mechanics of learning]]"]
models: ["[[Perceptron]]"]
explains: []
status: partial
review: draft
---

> [!claim]
> A single threshold unit can store at most a constant multiple of its input dimension many random patterns, and the constant depends on the margin: twice the input dimension at zero margin, and less as the margin grows.

The **storage capacity of the perceptron** is how many random input–label pairs a single [[Perceptron (definition)|perceptron]] can fit exactly, as the input dimension grows. It is among the earliest solved answers to the question this hub asks about every network: how much can one unit represent, and how much of it can be stored. The answer is a phase transition. Below a critical load — the number of patterns per input dimension — weight vectors that fit every pattern exist; above it, none does. The zero-margin value was derived rigorously by Cover in 1965 and is reproduced by Gardner's replica calculation: at zero margin the critical load is twice the input dimension. The question is about representation, not training: it says that a fitting weight vector exists, not that any rule finds one.

No interactive figure of this wiki plots the storage capacity of the perceptron, so the page shows none.

## Intuition

Take $n$ random patterns in $\mathbb{R}^{d}$ with labels chosen independently of the inputs, and ask for a weight vector $w$ that classifies every pattern correctly with a margin $\kappa$. Each pattern cuts the weight space in two, and the margin requirement keeps only the part of the sphere on one side of the cut. With one pattern, half of the sphere of directions is consistent; with two, the intersection of two half-spheres; and so on. The number of consistent directions falls exponentially in $n$, and the question is whether it reaches zero before $n$ reaches a constant multiple of $d$.

The weight vectors that fit $n$ random patterns with no margin are the directions that lie on the correct side of $n$ random hyperplanes through the origin, and a random direction lies on the correct side of one hyperplane with probability $\frac{1}{2}$, independently of the others. The fraction of consistent directions is therefore about $2^{-n}$, and it is positive while $n$ is a small multiple of $d$ and empty once $n$ passes about $2d$; this wiki reads the count as Cover's argument, and the sources state its conclusion: Cover showed that separability remains likely as long as $n$ is below twice the input dimension, so the critical load is $\omega_{\mathrm{c}} = 2$ at zero margin ([[xu2025storage]], Section 1; [[malatesta2023high]], Section 2.6). The margin $\kappa$ shrinks the cap each pattern keeps, so the critical load falls as $\kappa$ grows; the exact curve is Gardner's calculation below.

## The smallest model that shows it

The smallest model that shows the transition is the spherical perceptron: a [[Perceptron (definition)|perceptron]] whose weight vector is constrained to the sphere of radius $\sqrt{d}$ ([[Spherical perceptron]]), trained on the storage problem with Gaussian patterns and random labels ([[Storage problem on Gaussian patterns]]) as the sample and the dimension grow together ([[Proportional growth of the sample and the input dimension]]). The constraint fixes the scale of the weight vector and leaves only its direction free, so the question is how many random half-spaces a direction on the sphere can satisfy at once.

The set of weight vectors that fit every pattern with margin at least $\kappa$ is the intersection of $n$ spherical caps, one per pattern, and it is convex when $\kappa \ge 0$ ([[Replica-symmetric critical capacity of the spherical perceptron]]). Gardner's calculation counts its volume, the Gardner volume, by the [[Replica method|replica method]]: the logarithm of the volume is averaged over the random patterns by continuing an integer number of copies to zero, and the saddle point is evaluated under the [[Replica-symmetric ansatz|replica-symmetric ansatz]]. The critical load it gives, as a function of the margin, is

$$\omega_{\mathrm{c}}(\kappa) = \frac{1}{\kappa G(\kappa) + (\kappa^{2}+1) \Phi(-\kappa)} ,$$

with $G$ the standard normal density and $\Phi$ its upper tail, and $\omega_{\mathrm{c}}(0) = 2$. The same calculation fails for the binary perceptron, whose weight vector has coordinates $\pm 1$: its entropy cannot be negative, and a one-step replica-symmetry-breaking ansatz is needed for the transition (source, Section 2.6). The convexity of the spherical solution space for $\kappa \ge 0$ is what makes the replica-symmetric answer correct there; for $\kappa < 0$ the space becomes non-convex and the replica-symmetric value is only an upper bound.

## Formal statement

The definition of the quantity the statements below determine is the critical storage capacity.

![[Critical storage capacity]]

The zero-margin value, proved rigorously by Cover in 1965 and reproduced by the replica calculation, is the classical answer.

![[Replica-symmetric critical capacity of the spherical perceptron]]

The calculation above constrains the weight vector to the sphere. When the weights may instead be chosen sparse — exactly $\rho d$ of the $d$ coordinates nonzero — a capacity $2\rho$ appears as the load at which the feasible region of a typical selection cluster vanishes, and optimal selection raises the capacity above it.

![[Uniform random patterns with independent uniform labels]]

![[Sparse perceptron weights]]

![[Optimal variable selection raises the perceptron storage capacity above the Cover-Gardner capacity]]

## Evidence and limits

The zero-margin value $\omega_{\mathrm{c}}(0) = 2$ is proved rather than calculated: Cover derived it rigorously in 1965, and the replica calculation reproduces it ([[malatesta2023high]], Section 2.6). The rest of the curve $\omega_{\mathrm{c}}(\kappa)$ is a heuristic replica result: the continuation to zero replicas is assumed, and the saddle point is evaluated under the replica-symmetric ansatz rather than proved.

The limits of the calculation are as much a part of the answer as the formula. For the spherical perceptron with $\kappa \ge 0$ the solution space is convex and the replica-symmetric result is correct; for $\kappa < 0$ the space is non-convex and the replica-symmetric value is only an upper bound, and the correct value is expected to need a full replica-symmetry-breaking ansatz ([[malatesta2023high]], Section 2.6). For the binary perceptron the replica-symmetric entropy cannot be negative, so the transition must be computed with a one-step replica-symmetry-breaking ansatz, and the value $\omega_{\mathrm{c}} = 0.833\dots$ at zero margin is numerical and not rigorously proved ([[malatesta2023high]], Section 2.6). The variable-selection capacity of [[Optimal variable selection raises the perceptron storage capacity above the Cover-Gardner capacity]] is a replica-symmetric calculation whose stability condition is violated above the Cover–Gardner capacity, so its value is approximate; the source's own experiments, which did not reach loads beyond $\alpha \gtrsim 1.5$, show a discrepancy against the replica-symmetric prediction while confirming that selection beyond $2\rho$ is possible, where $\alpha$ is the source's load, the number of patterns per input dimension ([[xu2025storage]], Sections 5.2 and 6).

What the whole line of work does not show is anything about training. The statements say that a fitting weight vector exists below the critical load and does not exist above it; they do not say that any algorithm finds one.

## Relation to other ideas

- [[Memorization capacity]] and [[Memorization of random labels]] are the modern, finite-sample counterpart of the question: how many arbitrary labellings a model of a given size fits. The perceptron storage capacity is the classical answer for the smallest model, and it is what [[Memorization capacity]] contrasts with the capacity of deep networks.
- [[Critical storage capacity]] is the quantity the statements on this page determine, as a function of the margin.
- [[Replica method]] is the toolkit that turns the volume of consistent weight vectors into the curve $\omega_{\mathrm{c}}(\kappa)$; [[Statistical mechanics of learning]] is the framework that reads the transition as a phase transition of a disordered system.
- [[Teacher-student setup]] and [[Committee machine]] are the related solvable settings in which the labels come from a teacher rather than from a coin flip, and the generalisation error, not the storage capacity, is the object of the calculation.
- [[Hopfield network]] is the associative-memory reading of the same question: the patterns are memories, and the capacity is how many can be stored as stable states; the sparse-perceptron result is stated as the capacity of an associative memory with sparse, asymmetric couplings ([[xu2025storage]], Section 7). The Gardner problem itself — which interactions and fields stabilise given patterns — is studied from a dual, geometric side by [[demartino2015dual]], whose Gordan-theorem dual system certifies that no such interactions exist.
- [[Maximum-margin classifier]] is the weight vector the margin question is about: the critical load falls as the margin required of every pattern grows.
- [[Overparameterization]] and [[Interpolation]] are the regime in which the storage capacity is the binding constraint: below the critical load the model interpolates the sample exactly.