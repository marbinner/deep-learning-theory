---
type: model
summary: "Hierarchical Boolean targets whose non-zero Fourier monomials form a staircase, the class for which two-layer networks provably learn one monomial at a time."
home: "[[Model systems]]"
prerequisites: ["[[Fourier analysis of Boolean functions]]", "[[Two-layer network]]"]
explains: []
review: draft
---

> [!claim]
> A staircase function is a sparse Boolean target whose non-zero Fourier monomials are built up one coordinate at a time, each resting on a monomial one coordinate below it, and in the settings where this is proved the order is what sets the cost of learning: from $O(d)$ samples for a merged staircase by batch SGD in the mean-field regime, to a number of layerwise online-SGD steps of order $d^{k-1}$ for a leap-$k$ nested target with $k \ge 2$.

**Staircase functions** are a class of synthetic targets on the Boolean hypercube, singled out because their Fourier--Walsh expansion is sparse and hierarchical: every non-zero monomial of degree at least two rests on a non-zero monomial of one fewer coordinate, as in the vanilla staircase $z_1 + z_1 z_2 + \cdots + z_1 \cdots z_P$. The class is one of the settings in which feature learning has been characterized rather than bounded. Abbe, Boix-Adserà, Brennan, Bresler and Nagaraj introduced it and proved that a regular sparse network trained layerwise learns a staircase function with a bounded number of non-zero coefficients in polynomial time ([[abbe2021staircase]]). Abbe, Boix-Adserà and Misiakiewicz then proved that in the mean-field regime of two-layer networks the merged-staircase property is necessary and nearly sufficient for learning from $O(d)$ samples ([[abbe2022merged]]), and generalized the order of the monomials to the leap complexity, which in the regimes below sets the number of online-SGD steps ([[abbe2023leap]]). The interest of the model is a gap between targets of the same statistical complexity: a vanilla staircase of degree $P$ and a single monomial of degree $P$ depend on the same $P$ coordinates, and for the two degree-four targets the paper writes that the two function classes have similar approximation and statistical complexity but different computational complexity ([[abbe2023leap]], Section 1).

## Definition

![[Staircase function (definition)]]

The targets in this model depend on $P$ of the $d$ coordinates and not on the other $d-P$; the papers state their guarantees uniformly over every placement of the $P$ coordinates among the $d$ ([[abbe2022merged]], Definition 4). A class of targets rather than one target is meant: any permutation of the $P$ relevant coordinates and any choice of which coordinates they are gives another member. The mean-field theorems hold uniformly over every such placement; the Gaussian results assume that the relevant coordinates are the first $P$ ([[abbe2023leap]], Section 3).

The canonical member is the vanilla staircase $z \mapsto z_1 + z_1 z_2 + \cdots + z_1 \cdots z_P$, whose non-zero monomials are the nested products of the first $k$ coordinates. It satisfies the definition with $M$ at least the largest ratio between two of its coefficients. A single monomial $z_1 z_2 \cdots z_P$ is not a staircase function for $P \ge 2$: it has no coefficient of degree one, so the second clause of the definition fails.

Two generalizations of the class are used below. The **merged-staircase property** drops the requirement that each monomial sit directly above a subset of itself and asks only that the monomials can be ordered so that each adds at most one new coordinate to the union of the earlier ones. It is the target class of the mean-field theorem, and it also drops the bounds on the coefficients and on the number of non-zero coefficients. The **leap complexity** replaces "one new coordinate" by "at most $k$" and takes the smallest such $k$ over the orderings; it is the quantity that the online-SGD results are stated in.

![[Leap complexity]]

A vanilla staircase is leap $1$, while a single monomial of degree $P$ is leap $P$ ([[abbe2023leap]], Definition 1). The leap is therefore the quantitative sense in which a staircase is hierarchical: it adds one coordinate at a time, and a monomial of the same degree adds all of them at once.

## Why theory uses it

**It is a target class where the hierarchy makes a provable difference.** The motivating pair of [[abbe2022merged]] is $h_1(z) = z_1 z_2 z_3$ and $h_2(z) = z_1 + z_1 z_2 + z_1 z_2 z_3$. Both depend on three coordinates, and the paper states that both need $\Omega(d^3)$ samples to be learned by a linear method ([[abbe2022merged]], Section 1). The two are nevertheless separated by a network trained in the mean-field regime: $h_2$ satisfies the merged-staircase property and is learnable from $O(d)$ samples, while $h_1$ is not ([[abbe2022merged]], Theorems 7 and 10). The model is used for exactly this comparison, where the two targets have similar statistical complexity and different computational complexity.

**The gradient has a ladder to climb.** At initialization the gradient of a two-layer network has correlation of order $d^{-(k-1)/2}$ with a degree-$k$ monomial inside its support and of order $d^{-(k+1)/2}$ outside it, so a monomial of degree $k$ has to be picked up with all $k$ coordinates at once ([[abbe2023leap]], Section 1). A staircase gives the gradient a sequence of easier problems: the first coordinate is found from the degree-one monomial, and once it is found the next coordinate is reachable through the next monomial, and so on. The paper calls the resulting behaviour an adaptive curriculum, and the sequence of plateaus in the test error is its [[Saddle-to-saddle dynamics|saddle-to-saddle]] picture, with one plateau per leap ([[abbe2023leap]], Section 1.2).

**It is characterized in both directions.** For leap $1$ the mean-field result is not only a sufficient condition for learning from $O(d)$ samples but a necessary one: a target that is not a merged staircase keeps the limit dynamics bounded away from zero risk ([[abbe2022merged]], Theorem 7). That is stronger than the usual statement that a target class is learnable, and it is why the model is a reference point for what the mean-field regime can and cannot do.

## What it reproduces

**A merged staircase is learnable from $O(d)$ samples in this regime, and nothing else is.** The central result for the class is a characterization, not a bound. The target condition is the merged staircase.

![[Sparse Boolean target with a merged staircase]]

A two-layer network trained by batch SGD in the mean-field regime then reaches any accuracy from a sample size linear in the ambient dimension, uniformly over the placement of the relevant coordinates and over the dimension, and a target outside the class does not.

![[Batch SGD in the mean-field regime learns exactly the merged-staircase targets]]

The "nearly" in the theorem is in the sufficiency half. It holds almost surely over a random choice of the target's non-zero Fourier coefficients, not for every merged staircase: the paper gives symmetric merged-staircase targets whose dynamics is degenerate and whose risk stays bounded away from zero, and says in Section 6 that this exclusion is unavoidable ([[abbe2022merged]], Section 4; Section 6).

**A vanilla staircase needs no genericity.** For the canonical member of the class the source does not need that exclusion, and it needs a much weaker condition on the activation: any activation that is $2^{P-1}+1$ times differentiable and whose derivatives at zero do not vanish up to the degree of the target works.

![[Batch SGD in the mean-field regime learns every vanilla staircase for any activation with nonzero derivatives at zero]]

This is the cleanest form of the claim that the hierarchy is enough: the guarantee holds for every vanilla staircase with non-zero coefficients, uniformly over the placement of its coordinates, and the activation is not special.

**On Gaussian inputs the order becomes a number of steps.** The same hierarchy, lifted to Gaussian inputs and trained by projected online SGD, is where the leap is converted from a description of the target into a time complexity. The first layer aligns with the support of a nested sum of monomials in a number of steps set by the largest leap.

![[Layerwise online SGD aligns the first layer of a two-layer network with a leap-staircase target's support]]

A second phase then fits the output weights, and the population risk reaches any accuracy in the same number of first-layer steps.

![[Layerwise online SGD learns a multilinear leap-staircase target in the time set by its largest leap]]

The two statements are for a modified algorithm, layerwise training with a projection of the first-layer weights, not for end-to-end SGD. The paper reports that its experiments with both layers trained together and no projection show the same sequential pickup of the monomials, and that the loss falls in plateaus whose lengths follow the leaps ([[abbe2023leap]], Figure 1 and Appendix A). That is an observation from the experiments, not the theorem.

**The cost is set by the largest leap.** A single monomial of degree $k$ is leap $k$, and the paper's estimate for it is about $d^{k-1}$ steps, while a vanilla staircase is leap $1$ and is learned in about $d$ steps ([[abbe2023leap]], Section 1). Adding an intermediate monomial between the low-degree and high-degree terms of a target reduces the cost: the paper's table reports the sample sizes $\tilde\Theta(d^{2k-1})$, $\tilde\Theta(d^{k-1})$ and $\Theta(d)$ for the monomial $z_1 \cdots z_{2k}$, the two-term sum $z_1 \cdots z_k + z_1 \cdots z_{2k}$, and the full staircase ([[abbe2023leap]], Table 1).

## What it leaves out

**The inputs are synthetic and the latent structure is given.** The definitions and theorems are for the uniform Boolean cube or for isotropic Gaussian inputs, and the target is constructed to depend on a chosen low-dimensional subspace or set of coordinates ([[abbe2021staircase]], Definition 1.1; [[abbe2023leap]], Section 1). A later section of [[abbe2021staircase]] proposes a more general definition of hierarchical functions, beyond the Boolean cube and beyond increasing chains, but that is a proposal and not a theorem (Section 3). Nothing in the model says that natural data have a staircase structure.

**The mean-field theorem is one architecture and one training rule.** It is for two-layer networks trained by batch SGD in the mean-field regime, with a width between a constant and $\mathrm{e}^d$, fresh minibatches, and a number of relevant coordinates that is fixed or grows slowly with the dimension ([[abbe2022merged]], Definition 4 and Section 6). It is not a statement about deep networks, and not about online SGD on one example at a time. The paper says the condition hinges on that setting ([[abbe2022merged]], Section 6).

**Some merged staircases are not learnable.** Sufficiency holds almost surely over the coefficients, and the paper exhibits symmetric merged-staircase targets whose dynamics is degenerate and whose risk stays bounded away from zero; it says in Section 6 that the measure-zero exclusion cannot be removed ([[abbe2022merged]], Section 4; Section 6). A symmetric target can therefore satisfy the target condition and still fail, which is a limit of the property itself and not of the proof.

**Leap above one is only partly proved.** The mean-field theorem covers leap $1$. For larger leaps the paper conjectures a sample complexity of order $d\log d$ for leap $2$ and $\tilde O(d^{k/2})$ for leap $k > 2$, and does not prove those rates ([[abbe2022merged]], Section 6). The online-SGD theorems cover leaps of at least two only for nested sums of monomials and a modified algorithm, and the paper says the saddle-to-saddle behaviour is proved when the leaps increase, leaving the case of decreasing leaps open; it also says its technique does not cover two monomials that push the weights in opposite directions ([[abbe2023leap]], Section 1.2 and Section 3.3).

**The theorem is not the paper's conjecture.** The general claim that a fully connected network with polynomially many edges, trained by vanilla online SGD, learns a leap-$k$ target in $\tilde\Theta(d^{\max(k-1,1)})$ steps, up to a factor polynomial in the inverse accuracy and for all but a measure-zero set of targets, is Conjecture 1 of [[abbe2023leap]], not a theorem. What is proved is a version for two-layer networks, Gaussian inputs, a projection of the first-layer weights, and a representative class of nested targets ([[abbe2023leap]], Section 1.2). The general question of which features gradient descent learns beyond two layers and beyond synthetic targets is the open problem [[Feature learning in deep non-linear networks]].