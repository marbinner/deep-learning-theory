---
type: foundation
summary: "The covering number is the smallest number of balls of a given radius that cover a set, the metric entropy is its logarithm, and Dudley's inequality bounds a random process on the set by an entropy integral."
home: "[[Foundations]]"
prerequisites: ["[[Concentration inequalities]]"]
review: draft
---

> [!claim]
> The covering number of a set at radius $\varepsilon$ is the smallest number of balls of that radius, with centres in the space, whose union covers it, and the metric entropy is its logarithm. Dudley's inequality bounds the expected supremum of a normalized sub-Gaussian process on the set by an integral over scales of the square root of the metric entropy, so the covering numbers of a set at every scale control how large such a process can be. The covering number of the Euclidean ball of radius $r$ in $\mathbb{R}^d$ is at most $(1 + 2r/\varepsilon)^d$, an exponential bound in the dimension at a fixed radius.

The **covering number** of a set is a measure of its size at a scale: how many balls of radius $\varepsilon$ are needed to cover it. The **metric entropy** is the logarithm of that number, and it is the quantity that appears under the square root in Dudley's inequality. Both are properties of a pseudo-metric space and a subset of it alone, and neither depends on a distribution, a model or an algorithm ([[zhang2026empirical]], Section 3.2). In learning theory the set is a class of functions and the distance is a distance between functions on the sample, so a covering number counts how many functions are needed to approximate every function of the class to a given accuracy. Dudley's inequality turns that count at every scale into a bound on the expected supremum of a random process indexed by the class, which is the quantity at the centre of a uniform convergence bound. This page defines covering numbers and metric entropy, gives the covering number of the Euclidean ball, states Dudley's inequality, and says where the wiki uses them: the proof of the spectral-norm margin bound of [[bartlett2017spectrally]] bounds the covering numbers of a network class and applies a Dudley entropy integral to the Rademacher complexity of the margin-loss class ([[A spectral-norm bound controls the margin error of a network]]).

## Definition

The definition starts from a net. A finite set of points of the space is an $\varepsilon$-net of a set $\mathcal{K}$ when every point of $\mathcal{K}$ lies within distance $\varepsilon$ of one of them, and the covering number is the smallest cardinality of such a net. Equivalently, it is the smallest number of closed balls of radius $\varepsilon$, with centres in the space, whose union covers $\mathcal{K}$.

![[Covering number of a set]]

The centres are allowed to lie anywhere in the space and not only in the set itself. The number is therefore a property of the set, the distance and the scale, and not of a particular list of points of the set. The source calls the distance a pseudo-metric, because two distinct points may be at distance zero; the definition and the bound below need no more than that.

The logarithm of the covering number is the metric entropy. It is the form in which covering numbers enter the bounds of this wiki: a bound on it at every scale is a statement about the complexity of a class, and it is the input to the entropy integral of the next section.

![[Metric entropy of a set]]

The metric entropy is determined by the covering number, and it is a function of the set and the scale alone. It does not depend on a distribution over the set, so a bound on it is a statement about a class before any sample is drawn.

## A set whose covering number is known

The standard example is the Euclidean ball, and it shows how large a covering number can be. Its covering number is bounded above by a power of one plus twice the radius over the radius of the cover, and the exponent is the dimension.

![[The covering number of the Euclidean ball is at most exponential in the dimension]]

The numbers make the bound concrete. At radius one and cover radius one tenth, the bound is twenty-one to the dimension: about four hundred and forty-one in two dimensions, about $1.7 \times 10^{13}$ in ten, and about $1.7 \times 10^{132}$ in one hundred. The exponent is the dimension and not the number of points of a sample, so at a fixed scale the covering number of a high-dimensional ball can be enormous. The source states this bound in the least-squares application of its Section 4, and it is the example that shows why a bound on a covering number can be enormous in a high-dimensional space.

## Facts used in this wiki

The fact that connects covering numbers to learning theory is Dudley's inequality. It bounds the expected supremum of a normalized sub-Gaussian process by an integral over all scales of the square root of the logarithm of the covering number of its index set.

![[Dudley's integral inequality]]

The inequality is a statement about a process with sub-Gaussian increments, and its right-hand side is the area under the curve of the square root of the metric entropy as the scale changes. At each scale, the metric entropy is the logarithm of the number of balls needed to cover the set, the integrand is its square root, and the integral adds these contributions over all scales. The process need not be Gaussian; sub-Gaussian increments suffice, and the inequality is in expectation, with the constant $12\sqrt{2}$ of the source.

The survey of [[hellstrom2025generalization]] describes a chaining argument for partitions and mutual information in its Section 4.4: the hypothesis space is examined at a coarse level and then at progressively finer partitions, and the contributions of the scales are summed with exponentially decreasing weights (Theorem 4.10).

For the Euclidean ball the integral can be read off from the covering number. With a covering number bounded by $(1 + 2r/\varepsilon)^d$, the logarithm is at most of order $d \log(r/\varepsilon)$, and the integral over scales up to the radius is at most of order the radius times $\sqrt{d}$. A bound built on this entropy integral therefore pays at most the square root of the dimension for a ball, and it is not dimension-free.

The step from the expected supremum of a process to a bound on the generalization gap is the one the wiki takes in the proof of the spectral-norm margin bound. There the index set is a class of networks and the quantity is the empirical Rademacher complexity of the margin-loss class. The covering numbers of the network class are bounded layer by layer through the spectral norms of the weight matrices, and a Dudley entropy integral then bounds that complexity; the Rademacher bound gives the generalization bound ([[bartlett2017spectrally]], Section 3.2 and Appendix A.3; [[A spectral-norm bound controls the margin error of a network]]). In that application the distance between two functions is the Euclidean distance between their values on the sample, so the covering number is a property of the class on the data and not of the class alone ([[bartlett2017spectrally]], Section 3.2).

## Evidence and limits

The covering number is a measure at one scale, and a bound that uses it has to say at which scale. Dudley's inequality avoids the choice by integrating over all scales; its conclusion is a bound in expectation, not on a single deviation. The inequality itself gives no probability: a high-probability statement needs a concentration argument after it, such as the ones the wiki collects on [[Concentration inequalities]].

The statement of the inequality carries the hypotheses that the source makes explicit: the set is totally bounded and of finite diameter, the process is normalized and sub-Gaussian, each of its random variables is measurable, the exponential moments of its increments are integrable, its sample paths are continuous, and the entropy integral is finite. The page takes its statements from the formalization of [[zhang2026empirical]], which states them with the measurability, integrability and topological hypotheses that textbook treatments often leave implicit. The bound is a rate in the metric entropy and not a numerical guarantee, and its constant is the one the source proves; the source does not claim that it is optimal.

The covering number of a class of functions also depends on the metric chosen on the sample, and a different norm gives a different covering number; the spectral-norm bound of [[bartlett2017spectrally]] chooses the Euclidean distance on the values of the functions, and its covering-number analysis is what produces the dependence on the spectral norms.

The Euclidean ball shows the limit of the method in high dimension: its covering number at a fixed scale is bounded by an exponential in the dimension, so an entropy integral for a ball is bounded by a multiple of the square root of the dimension. A class whose covering numbers grow only polynomially in the reciprocal of the scale does not pay that price. The page states no such class: the ball is the example whose covering number the source bounds, and the network classes of the wiki are handled by the layer-wise bounds of [[bartlett2017spectrally]].

## Where it is used

- [[A spectral-norm bound controls the margin error of a network]] is the result whose proof uses the covering numbers of a network class and a Dudley entropy integral; [[Rademacher complexity]] is the capacity measure that the entropy integral bounds.
- [[Uniform convergence]] is the property that a bound on the supremum of the empirical process gives: a bound that holds for every function of the class at once.
- [[Concentration inequalities]] supply the step from an expected supremum to a statement that holds with probability at least $1-\delta$.
- [[VC dimension]] is the combinatorial capacity measure of a class of binary functions, and [[Rademacher complexity]] is the data-dependent measure that covering numbers bound; the three are different descriptions of the size of a class, and the wiki keeps them on pages of their own.

> [!notation]
> - $\delta$ — the failure probability of a high-probability bound: the bound holds with probability at least $1 - \delta$.
