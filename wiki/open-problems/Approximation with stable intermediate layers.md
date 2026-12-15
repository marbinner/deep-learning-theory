---
type: open-problem
summary: "How much width does a deep ReLU network need to approximate a compositional function if perturbations must stay small at every layer?"
home: "[[Open problems]]"
prerequisites: ["[[Approximation rates]]", "[[Law of robustness]]"]
status: open
review: draft
---

> [!open]
> For a target that is a composition of lower-dimensional smooth maps on the unit cube, what is the smallest width of a [[Rectified linear activation|ReLU]] network that approximates it uniformly to error $\varepsilon$ while its split spectral norm product — and so its sensitivity to perturbations at every layer — stays bounded by a constant that does not grow as $\varepsilon$ shrinks?

## The question

A target that is a [[Compositional functions|composition]] of lower-dimensional smooth maps is the class in which deep networks are proved to beat shallow ones: an estimator over the sparse [[Multilayer perceptron|multilayer perceptron]] class attains the compositional rate of [[A near-empirical-risk-minimum deep ReLU estimator attains the compositional rate]], with a depth that grows only logarithmically in the sample size. But the networks of that result bound each weight by one and nothing else: no bound on the product of the layer norms, so nothing bounds how far a perturbation of the input moves the prediction at an intermediate layer.

The question adds a stability requirement of two kinds that the literature treats separately. The first is a bound on the sensitivity of the whole network: perturbations of the input must stay small at every layer, which for a feed-forward network means a bound on the product of the layer norms — the network's Lipschitz constant — that does not grow as the approximation gets finer. The second is a bound on the width: how many units per layer does the approximation need, at a given accuracy, under the first requirement? The two requirements pull against each other: the unconstrained constructions reach the best rate with a depth that grows, and the constrained constructions that hold the norm product fixed pay in the exponent of the rate or in the width.

No paper states this question as a conjecture, and the wiki holds no conjecture that states it. What is missing for a precise statement is a single setting that carries both halves of the question: the compositional target class of the rate results, and a norm product of the kind the stability results constrain. The published results below each hold under one half or the other, and the two halves have never been combined: no paper proves a width lower bound for a norm-constrained network approximating a composition class, and no paper gives an upper bound for a composition class under a fixed norm product.

## What is known

The wiki holds four kinds of partial answer: what approximation costs without any constraint, what it costs under a bound on a product of layer norms, what a bounded norm product buys in prediction stability, and which architectures can hold the Lipschitz constant at one at all.

Without a constraint on the weights, the best known bounds couple width and depth symmetrically. For a target with integer smoothness on the unit cube, a [[Rectified linear activation|ReLU]] network of width of order $N \log N$ and depth of order $L \log L$ reaches uniform error of order $N^{-2s/d} L^{-2s/d}$:

![[A deep ReLU network of width of order N log N and depth of order L log L approximates a smooth target at the product rate]]

The weights of these networks are unrestricted, so the bound says nothing about the sensitivity of the network to perturbations of the input; the source remarks that the improved error is at the price of a prefactor much larger than $d^{d}$ when $s \ge d$, and that the logarithmic factors can be reduced only by weakening the error.

Under a bound on a product of layer norms the two directions are both proved for the induced infinity-norm product: the upper bound of order the budget to the minus smoothness over dimension plus one, and the matching direction for dimension above twice the smoothness. The upper bound: if the width is large enough in the budget and the depth logarithmic, the worst-case error over a Hölder ball is of order the budget to the minus smoothness over dimension plus one:

![[A norm-constrained ReLU network approximates a Holder target with error of order K to the minus alpha over d plus one]]

The matching direction, for dimension above twice the smoothness: no width and depth beat the budget times the square root of the depth, to a negative power:

![[A norm-constrained ReLU network cannot approximate a Holder target faster than K root L to the minus two alpha over d minus two alpha]]

The two exponents do not match, and the source of both lists closing the gap as future work. A third constraint gives a better rate at a fixed budget: with the [[Split spectral norm product]] — the product over the layers of the largest spectral norm of the weights on the coordinates that can be active at once — held fixed, a [[Rectified linear activation|ReLU]] network of depth growing with the accuracy parameter approximates a Hölder target at the rate of depth to the minus smoothness over the dimension, with the width and the product bound fixed:

![[A ReLU network of fixed width and bounded split spectral norm product approximates a Holder target at the rate of depth to the minus smoothness over the dimension]]

This is the construction the question asks about, but for one Hölder ball, not for a composition class, and with no lower bound on the width or the product: it shows the rate is attainable under a fixed product, not that a smaller product forces a slower rate.

What a bounded norm product buys in prediction is proved in the statistical setting: the penalized least squares estimator over the class of ReLU networks, with the split spectral norm product as a penalty in the loss and no norm-product budget imposed on the fitting class, has expected worst-case squared prediction error under input perturbations of radius $\eta$ at most a constant times the prediction rate plus $\eta^2$, with the coefficient of $\eta^2$ not growing with the depth:

![[A penalized least squares ReLU estimator has worst-case perturbation error at most the prediction rate plus the squared radius]]

The guarantee holds for the estimator as fitted, with no adversarial training, and for every radius at once; it is the stability half of the question answered, for one Hölder ball and in expectation over the sample.

Which architectures can hold the Lipschitz constant at one is a separate question, answered qualitatively and quantitatively. A family of 1-Lipschitz maps that contains the affine nonexpansive maps, represents the scalar absolute value, is closed under composition and realises parallel compositions is dense in the vector-valued 1-Lipschitz class:

![[A family of nonexpansive maps with the four structural properties is a universal approximator of vector-valued Lipschitz functions]]

The four structural properties hold for the nonexpansive residual, GroupSort, deep spline and absolute-value networks:

![[Nonexpansive residual, GroupSort, spline and absolute-value networks approximate every vector-valued Lipschitz function]]

and, in a weaker form in which the absolute value is approximated rather than represented, for spectrally constrained [[Rectified linear activation|ReLU]] networks:

![[Spectrally constrained ReLU networks approximate every vector-valued Lipschitz function]]

The quantitative version gives, for the four architectures with exact absolute-value representation, networks of width of order the depth times the dimension plus the covering number of the domain, with error at most twice the cover radius plus a term over the square root of the depth:

![[A nonexpansive network approximates a vector-valued Lipschitz target with error at most two radii plus a term over the square root of the depth]]

The width bound is exponential in the input dimension through the covering number, and the source says the construction does not aim at optimally-sized networks. These results are for the 1-Lipschitz class with no smoothness beyond it: they prove no rate that uses smoothness, and they say nothing about compositional targets.

## What a solution would have to show

A solution would have to answer the question in both directions, in one setting that carries the composition class and the norm product together.

An upper bound: for a target in the [[Target in a Holder ball of a composition class|composition class]] of depth $Q$, dimensions and smoothness indices as in [[A near-empirical-risk-minimum deep ReLU estimator attains the compositional rate]], and every accuracy $\varepsilon$, a [[Rectified linear activation|ReLU]] network of width $w(\varepsilon)$ and split spectral norm product at most a constant independent of $\varepsilon$ that approximates the target uniformly to error $\varepsilon$, with $w$ explicit. The construction of [[A ReLU network of fixed width and bounded split spectral norm product approximates a Holder target at the rate of depth to the minus smoothness over the dimension]] approximates a grid-based Taylor quasi-interpolant on a grid whose spacing is tied to $D$ by a ReLU network in the split-spectral-norm-constrained class, and it is a bound for a single Hölder ball, not for a composition class.

A lower bound: a family of targets in the composition class, or a single explicit target, on which every [[Rectified linear activation|ReLU]] network whose split spectral norm product is at most a constant has uniform error at least $\varepsilon_0$ unless its width is at least $w_0$, with $w_0$ growing as $\varepsilon_0$ shrinks. The lower bound of [[A norm-constrained ReLU network cannot approximate a Holder target faster than K root L to the minus two alpha over d minus two alpha]] is a complexity bound on the constrained class turned into an approximation bound, and it is derived from a Rademacher-complexity upper bound that is independent of the width; the paper says it is still unclear whether size-independent bounds can be obtained without further assumptions on the weights. A width lower bound for a composition class under a fixed split spectral norm product is not proved by any of these papers.

An experiment would measure, at several accuracies, the width at which the penalized estimator of [[A penalized least squares ReLU estimator has worst-case perturbation error at most the prediction rate plus the squared radius]] reaches a given prediction error on a compositional target, with and without the split spectral norm product penalty, and report the worst-case perturbation error at each: the penalty should cost width and buy a perturbation term that does not grow with the depth.

## Approaches tried

The unconstrained construction — Taylor polynomials on grid cells written as deep [[Rectified linear activation|ReLU]] networks — reaches the best rate with width and depth coupled symmetrically, and its weights are unrestricted ([[lu2021smooth]], Theorem 1.1). The paper proves a matching lower bound through the VC dimension of the network class, so the rate is nearly optimal for the unit ball of the smoothness class (Section 2.3); what the constraint costs is the question the next approaches take up.

The norm-constrained construction builds the same local approximations one layer at a time under a product bound on the layer norms, in the induced infinity norm, and proves an upper and a lower bound on the error of the class ([[jiao2023approximation]], Theorem 3.2). The paper notes that there is a gap between the two exponents and that it is worth exploring whether the bit-extraction technique gives norm-constrained networks better rates (Section 5). It also recalls that by Huster et al. [2019] some 1-Lipschitz functions such as $|x|$ are not representable in the class for any budget below two, so the constraint can rule out exact representation of simple targets.

The split spectral norm product gives a tighter bound on the Lipschitz constant: the per-layer norm is the spectral norm of the submatrix on the coordinates that can be active at once, and in the source's example the classical spectral norm product gives $2$ and the induced infinity-norm product of Jiao et al. $3$ against a Lipschitz constant of $1$, while $m$ copies of the example give $2^m$ for the classical product and $1$ for the split spectral norm product ([[shi2026optimal]], Section 2.2). With the product held fixed, the approximation rate of the unconstrained construction is recovered at a depth that grows, with the width fixed (Theorem 4.1), and the same penalty in the estimator gives a prediction bound whose perturbation term does not grow with the depth (Corollary 5.2). The theorem is for one Hölder ball on the unit cube; the paper compares its bound with the unconstrained results of Yarotsky, Lu et al., Jiao et al. and Gao et al. and proves no lower bound on the width or on the norm product.

The layerwise nonexpansive constraint — every affine layer of spectral norm at most one — was studied for which architectures can approximate every 1-Lipschitz target at all: four structural properties suffice ([[murari2026universal]], Theorem 3.1), they hold for four architectures and, weakly, for spectrally constrained [[Rectified linear activation|ReLU]] networks (Corollaries 4.1 and 4.2), and the quantitative construction gives width and depth bounds for the four ([[murari2026universal]], Theorem 5.1). It proves nothing beyond the 1-Lipschitz class: the quantitative theorem excludes the spectrally constrained [[Rectified linear activation|ReLU]] networks, because approximating the absolute value adds an error that the complexity bounds must account for (Section 4), and the construction does not aim at optimally-sized networks (Section 5).