---
type: framework
summary: "The set of functions that a network computes as an algebraic variety: its dimension, its singularities and the critical points of the loss on it."
aliases: [Neuroalgebraic geometry]
home: "[[Frameworks]]"
prerequisites: ["[[Neuromanifold (definition)]]", "[[Polynomial MLP (definition)]]"]
review: draft
---

> [!claim]
> A network's set of functions is a variety whose dimension, singularities and fibers decide what an architecture can represent and which critical points of the loss belong to the function space rather than to its parametrization.

**Algebraic geometry of neural networks**, also called neuroalgebraic geometry, studies the function space of a parametric model as a semialgebraic set in a finite-dimensional linear space of functions ([[marchetti2025algebra]], Section 3). Its statements are structural statements about the neuromanifold and the parameterization map onto it: the dimension and degree of the function space, its singular points, the fibers of the parameterization and the critical points of a loss on it. It studies the function space algebraically, including exact invariants such as dimension and degree, and also discusses their links to sample complexity, optimization and training dynamics ([[marchetti2025algebra]], Section 1).

The framework matters for deep learning because many standard architectures with polynomial, monomial or piecewise-polynomial activations have such a variety, and the geometry separates two things that parameter-space reasoning confuses: a property of the function class and an artefact of how the parameters represent it ([[trager2020pure]], Section 1). It also has sharp limits, since the strongest theorems concern polynomial or linear models, special activation patterns, or generic conditions; the survey notes the characterization of spurious critical points for attention as open ([[marchetti2025algebra]], Section 4.4), and the full characterization of singularities of polynomial MLPs is left open by Shahverdi, Marchetti and Kohn ([[shahverdi2026learning]], Section 5).

> [!notation]
> - $\mathcal{M}$ — the neuromanifold, the image of the parametrization map in a space of functions.
> - $\mathcal{W}$ — the parameter space of the model.
> - $\mathcal{A}$ — the ambient function space containing the neuromanifold.

## The idea

### The function space is a variety

For a parametric model $f(x;\theta)$ with parameter space $\mathcal{W}$, the set of functions that the model computes is the [[Neuromanifold (definition)|neuromanifold]] of the survey ([[marchetti2025algebra]], Definition 3.1):

![[Neuromanifold (definition)]]

When the model is algebraic, meaning polynomial in both the parameters and the input, this image lies in a finite-dimensional linear space of polynomial maps and is semialgebraic ([[marchetti2025algebra]], Section 3.1). The polynomial networks studied below are examples of algebraic models, and their papers pass to the Zariski closure of the image, which is an algebraic variety ([[kileel2019expressive]], Section 2; [[shahverdi2026learning]], Section 3.2). The two standard polynomial architectures studied in this framework are the monomial network of Kileel, Trager and Bruna and the general polynomial MLP of Shahverdi, Marchetti and Kohn:

![[Deep polynomial network (definition)]]

![[Polynomial MLP (definition)]]

The first nontrivial invariant of the variety is its dimension, which counts the intrinsic degrees of freedom of the function class rather than the number of parameters ([[marchetti2025algebra]], Section 4.1):

![[Dimension of a neuromanifold]]

For deep polynomial networks the dimension is bounded in terms of the parameter count and the ambient space of homogeneous polynomial maps, and the bound is achieved for large activation degree under a stated condition on the architecture and the activation ([[kileel2019expressive]], Section 4):

![[Dimension of a deep polynomial network's functional variety]]

The linear case shows the mechanism in miniature: the neuromanifold of a depth-$L$ linear network is the determinantal variety of matrices of rank at most the smallest layer width, and its dimension is the smallest width times the sum of the outer widths minus the smallest width ([[kileel2019expressive]], Example 2). Parameter counts overestimate the function space because hidden scaling symmetries make the generic fiber positive-dimensional; the fiber-dimension theorem turns that observation into the exact relation between parameter count, fiber dimension and variety dimension ([[marchetti2025algebra]], Section 4.3).

### Singularities and the fibers of the parametrization

A point of the variety can be smooth or singular, and the singularities record where the parametrization fails to be a local identification or where several parameter values represent the same function ([[marchetti2025algebra]], Section 4.2). A basic distinction for optimization compares critical points created by the function space with those created only by the parameterization ([[trager2020pure]], Definition 1):

![[Pure and spurious critical points]]

For polynomial MLPs, a singular point of the neuromanifold often comes from a parameter that has effectively deleted hidden units, which Shahverdi, Marchetti and Kohn formalize as a subnetwork ([[shahverdi2026learning]], Definition 4):

![[A-subnetwork of a polynomial MLP]]

They prove that, for an activation polynomial with sufficiently many non-vanishing coefficients and subnetworks satisfying the width inequality of Theorem 4.2, such a subnetwork sits at a singular point of the neuromanifold ([[shahverdi2026learning]], Theorem 4.2):

![[Subnetworks of a polynomial MLP are singular points of its neuromanifold]]

Not every singularity is explained by deleted units, however. A singular point realized by a full parameter and not reachable as a limit of non-full parameters is a defect of the parametrization itself, which Graziani calls an exceptional singularity ([[graziani2026exceptional]], Definition 2.1):

![[Exceptional singularity]]

### The loss on a variety

A training objective composed with the parametrization is a function on parameter space, but its critical points can be read partly on the variety itself. For a deep linear network with a smooth convex loss on the composite matrix, Trager, Kohn and Bruna show that every non-global local minimum is a pure critical point of maximal possible rank ([[trager2020pure]], Section 3.2):

![[Smooth convex loss of a linear network]]

![[Non-global local minima of a linear network with a smooth convex loss are pure]]

The same geometry also produces constraints on what a network can output on fixed data, even for the piecewise-linear ReLU activation. On a dataset and an activation pattern the output map is polynomial in the parameters, so its image has a Zariski closure called a ReLU output variety ([[alexandr2025constraining]], Definition 8):

![[ReLU output variety]]

In the single-block case, where all data share one activation pattern and the network has no biases, this variety is a linear section of a determinantal variety, and its ideal is explicit when the data are in linear general position ([[alexandr2025constraining]], Section 4.1):

![[Data points in linear general position]]

![[Single activation pattern]]

![[ReLU output variety of a bias-free network in the single-block case]]

## A worked example

A small-dimensional explicit example in which a singularity cannot be blamed on deleted units or rank drop is the fully connected quadratic network of Graziani with widths $(2,2,2,2)$ and activation degrees $(2,2)$ ([[graziani2026exceptional]], Section 3). Its input and output dimensions are both two, its two hidden layers square their coordinates, and the ambient space is the space of pairs of binary quartic polynomials. The point $(u^2,v^2)$ with $u=a_1^2+a_2^2$ and $v=a_1^2-a_2^2$ has a fiber consisting of exactly three orbits of full parameters, and it lies outside the closure of functions realized by non-full parameters:

![[A three-layer quadratic network has an exceptional singularity]]

What makes the example computable is the tangent-space count in the source ([[graziani2026exceptional]], Section 3, Lemma 3.1 and the computation around (3.3)-(3.5)). The parameter count bounds the dimension of the neuromanifold by eight, the tangent space at a full parameter in the fiber has dimension eight, and a tangent direction from another point of the fiber lies outside it, so the tangent space at the point has dimension at least nine and the point is singular while the variety itself has dimension eight ([[graziani2026exceptional]], Section 3). Thus the singular point is not a limit of collapsed parameters, and the source shows that the singularity is a node and that the network is generically finitely identifiable and reduced.

The example is a self-intersection: three distinct orbits of full parameters realize the same function and their tangent images are distinct ([[graziani2026exceptional]], Remark 2.10). Graziani generalizes the construction to fully connected networks containing a quadratic block, conditional on a tangent-image dimension inequality that is checked in exact arithmetic on nineteen architectures ([[graziani2026exceptional]], Theorem 4.4 and Remark 4.5).

## What it has explained

**Why parameter-space minima can be misleading.** For linear networks the geometry turns the question of non-global local minima into a question about a smooth convex function restricted to a determinantal variety, and every such minimum of the network objective is a pure critical point of maximal rank ([[trager2020pure]], Section 3.2). The source notes that maximal rank of the differential of the parametrization is a sufficient condition for a critical point to be pure, so a spurious critical point can arise only where that differential is not locally surjective ([[trager2020pure]], Section 2.1). The same paper counts the critical points of the Euclidean distance to a generic matrix on the determinantal variety, with explicit Morse indices, showing how much of the loss landscape is fixed by the variety alone ([[trager2020pure]], Theorem 12).

**Where singular neurons come from.** For polynomial MLPs, the subnetwork theorem gives a large supply of singular points of the neuromanifold that are visible in parameter space as vanishing rows or columns of the weight matrices ([[shahverdi2026learning]], Theorem 4.2). When the activation vanishes at zero, strict subnetworks are moreover critically exposed: any open set of subnetworks contains critical points of the quadratic loss for a non-negligible set of datasets, so parameters in them are equilibria of the training objective for a non-negligible set of datasets ([[shahverdi2026learning]], Theorem 4.3). The paper contrasts this with polynomial convolutional networks, where the parametrization is regular away from the zero fiber and no algebraic set strictly contained in the parameter space and avoiding the zero fiber is critically exposed ([[shahverdi2026learning]], Theorem 4.4 and Proposition 4.5).

**Why a ReLU network cannot realize arbitrary outputs.** Even though a ReLU network is piecewise linear, on a fixed activation pattern its output map is polynomial in the parameters, and the closure of the outputs is an algebraic variety ([[alexandr2025constraining]], Definition 8). In the single-block, bias-free, generic-data case the ideal is generated by explicit linear forms and minors, so the outputs satisfy determinantal equations and have a dimension determined by the smallest number of active units in a hidden layer ([[alexandr2025constraining]], Proposition 12). Pattern varieties that do not depend on the dataset describe the same geometry before data are inserted, and for a bias-free ReLU network the paper uses them to recover invariants and equations for any dataset with sufficiently many linearly independent vectors ([[alexandr2025constraining]], Sections 3.3 and 5).

**How geometry controls capacity.** Dimension and degree of a neuromanifold bound its covering number in a metric on function space, and the covering number in turn controls approximation and sample-complexity statements ([[marchetti2025algebra]], Section 4.1). Zhang and Kileel make the covering step explicit for regular sets, which include bounded real algebraic varieties and images of polynomial maps ([[zhang2025covering]], Definition 2.1):

![[Regular set]]

![[Covering number of a regular set grows with its dimension and complexity]]

The exponent of the covering number is the dimension bound of the set, and the paper shows that this dependence on the cover radius is asymptotically tight for smooth varieties, while the dependence on the ambient dimension is left as an open question ([[zhang2025covering]], Section 2.1 and Conjecture 2.8). For networks, the dimension of the polynomial neuromanifold therefore becomes a quantitative measure of expressivity and of the size of the function class a finite sample can resolve ([[marchetti2025algebra]], Section 4.1).

## Relation to other ideas

The survey mentions information geometry and singular learning theory as related approaches, and presents neuroalgebraic geometry as extending this direction through the geometry of algebraic neuromanifolds ([[marchetti2025algebra]], Section 2.1). It also supplies the object underlying [[Information geometry]]: both frameworks study the geometry of neuromanifolds, but information geometry uses Riemannian geometry, while neuroalgebraic geometry uses algebraic geometry and its singularities ([[marchetti2025algebra]], Section 2.1).

For optimization, the pure and spurious distinction refines the usual vocabulary of [[Critical point|critical points]] and [[Loss landscape|loss landscapes]], and the determinantal examples explain why [[Overparameterization]] changes the landscape through the geometry of the function space ([[trager2020pure]], Section 3). The fibers and symmetries studied here are also the starting point for questions of [[Identifiability of learned representations|identifiability]], since the generic fiber of the parametrization is finite exactly when the parameters are identifiable up to the architecture's symmetries ([[shahverdi2026learning]], Section 2).

## Where it stops working

- **Most concrete theorems are for polynomial or linear models.** The exact dimension formulas and singular-locus classifications are proved for monomial or polynomial activations and for linear networks; ReLU networks are handled only through output varieties on a fixed pattern and through piecewise-polynomial or tropical extensions ([[marchetti2025algebra]], Section 5). The survey is explicit that the strongest tools require an algebraic model, so a general activation is reached only after taking a closure or an approximation ([[marchetti2025algebra]], Section 5).
- **Generic and conditional hypotheses are essential.** The dimension equality for deep polynomial networks is conditional on Conjecture 16 in its fixed-degree form, and the unconditional version varies the activation degree from layer to layer ([[kileel2019expressive]], Theorem 14). The subnetwork singularity theorem needs an activation polynomial with more than $\dim(\mathcal{M})$ non-vanishing coefficients and widths satisfying its inequality ([[shahverdi2026learning]], Theorem 4.2), and the general exceptional-singularity construction is conditional on a tangent-image inequality checked in arithmetic but not proved in general ([[graziani2026exceptional]], Theorem 4.4 and Problem 1).
- **The classification of singularities is incomplete.** Subnetworks give sufficient conditions for singular points of a polynomial MLP, but the paper leaves open whether every singularity arises that way and leaves the type (minimum, saddle or maximum) of the resulting critical points open ([[shahverdi2026learning]], Section 5). Exceptional singularities are classified only under the condition that the full locus be non-empty and contained in the smooth locus of the parameter space, and whether they are critically exposed for particular datasets is not addressed ([[graziani2026exceptional]], Theorem 2.7 and the Introduction).
- **The geometry gives invariants, not convergence rates.** The survey connects dimension and degree to sample complexity and expressivity ([[marchetti2025algebra]], Section 4.1), singularities to training dynamics (Section 4.2), and critical points, Euclidean distance degree and dynamical invariants to gradient flow (Section 4.4); it derives no convergence rate for a training algorithm. The covering-number bounds depend on regularity parameters and the diameter scale that must be computed or bounded separately, and whether the ambient-dimension dependence can be improved is left open ([[zhang2025covering]], Section 2.1 and Conjecture 2.8). The ReLU output description is also restricted to one activation pattern, no biases and generic data, with multiple patterns giving a union of pattern pieces ([[alexandr2025constraining]], Sections 4.1 and 4.2).
