---
type: concept
summary: How fast a network's approximation error falls as its size grows, a rate governed by the dimension for Sobolev targets and dimension-free for targets in the Barron space.
home: "[[Expressivity]]"
prerequisites: ["[[Universal approximation theorem]]", "[[Multilayer perceptron]]"]
frameworks: ["[[Approximation theory]]"]
models: []
explains: []
status: established
review: draft
---

> [!claim]
> For a target with $s$ bounded derivatives on the cube in $d$ dimensions, a ReLU network reaches uniform error $\varepsilon$ with about $\varepsilon^{-d/s}$ weights, so the cost grows exponentially in the dimension; for a target in the Barron space, $m$ units reach a squared error of order the squared Barron norm over $m$ whatever the dimension, provided the target's norm does not itself grow with it.

**Approximation rates** are the answers to the question that [[Universal approximation theorem|universal approximation]] leaves open: not whether a network can represent a function, but how many parameters it takes to do so to a given accuracy. The answer depends on what is assumed of the target. For the classical assumption, that the target has $s$ bounded derivatives in $d$ variables, a ReLU architecture reaches uniform error $\varepsilon$ with about $\varepsilon^{-d/s}$ parameters, and under continuous weight selection no architecture does better ([[yarotsky2017error]], Theorem 3); without that hypothesis the paper proves only $\varepsilon^{-d/(2s)}$ (Theorem 4a). The exponent carries the dimension, and doubling the accuracy in a hundred dimensions costs a factor of $2^{50}$ at $s = 2$. For the assumption that the target lies in the [[Barron space]], a space defined by how economically a two-layer network represents the target rather than by its derivatives, $m$ units reach squared error proportional to $1/m$ with a constant that does not depend on the dimension. The two rates differ in the dimension: one carries it in its exponent ([[yarotsky2017error]], Theorem 1), the other does not ([[e2021barron]], Theorem 4).

## Intuition

There are two ways to describe a network's size: the number of parameters $p$, and the width $m$ and depth $L$ that make it up. An approximation rate relates one of these to the accuracy $\varepsilon$, usually in the form $p \asymp \varepsilon^{-\alpha}$ for some exponent $\alpha$, or $m^{-\beta}$ for a fixed architecture. In these two settings the exponent is what differs, because it decides how the cost of an extra digit of accuracy grows; [[e2021barron]] warns in its introduction that in high dimension the best rate one can hope for is the Monte Carlo rate, so the rate alone does not distinguish approximation schemes, and the norm is the better measure (Section 1).

For smooth functions the exponent comes from a grid. A function with $s$ bounded derivatives is well approximated on a cell of side $h$ by its Taylor polynomial of degree $s-1$, with error of order $h^s$; this is the first step of the proof of [[yarotsky2017error]] (Section 3.2). To reach error $\varepsilon$ the cells must have side $\varepsilon^{1/s}$, and the cube in $d$ dimensions holds about $\varepsilon^{-d/s}$ of them. Each cell contributes a fixed number of parameters, so the network needs about $\varepsilon^{-d/s}$ weights. The dimension enters as a multiplier in the exponent, which is why the same construction that is cheap in one dimension is hopeless in a hundred.

The way out is to assume more than smoothness. The Barron space asks that the target be an average of single ReLU units with a bounded average cost, which is what an infinitely wide two-layer network computes ([[e2021barron]], Section 2.1). Sampling $m$ units from the distribution that represents the target is then a Monte Carlo estimate of the target, and its squared error falls as $1/m$ — the Monte Carlo rate — with a constant that does not depend on the dimension (Section 2.2). What carries the dimension is the norm: a target whose Barron norm grows with $d$ pays for it in the constant, and the rate says nothing about how large that norm is.

> [!notation]
> - $\alpha$ — the exponent of the approximation rate in the number of parameters: $p \asymp \varepsilon^{-\alpha}$.
> - $\beta$ — the exponent of the approximation rate in the width, in $m^{-\beta}$.
> - $h$ — the side of a cell of the grid on which a smooth target is approximated by a Taylor polynomial.
> - $T$ — the number of intervals in the piecewise linear interpolation of a one-dimensional target.

## The smallest model that shows it

The one-dimensional case with one bounded derivative is the clearest. Let the target be a Lipschitz function on $[0,1]$ with Lipschitz constant one and values bounded by one. Interpolating it linearly at $T+1$ equally spaced points gives a piecewise linear function that differs from it by at most $1/T$ everywhere, and that function is a sum of $T$ ReLU units with a constant term, so it is a depth-3 network with $O(T)$ weights ([[yarotsky2017error]], Section 3.3). Setting $T$ to the inverse accuracy gives uniform error $\varepsilon$ with $O(1/\varepsilon)$ parameters: the rate is $\varepsilon^{-1}$ for $s = 1$ and $d = 1$, as the formula $\varepsilon^{-d/s}$ says.

The same construction in $d$ dimensions is the grid of the proof of [[yarotsky2017error]] (Section 3.2), and it shows where the curse comes from: the number of cells is the product of the numbers along the axes, so it is $\varepsilon^{-d}$ at $s = 1$. The lower bound below says that, under a continuity hypothesis on how the weights depend on the target, no construction with the same assumption does better. The interpolation argument also shows what the upper bound is not: it produces a piecewise linear function, so it uses the smoothness of the target only through the size of its derivative, and the error is at most the Lipschitz constant over $T$.

For the dimension-free side the smallest example is a target that is itself one ReLU unit: by the [[Barron norm (definition)]], its Barron norm is at most the $\ell_1$ norm of its weight vector plus the absolute value of its bias, and one unit represents it exactly. The interesting case is a target that is a sum of many units whose total cost stays bounded as the number of terms grows: then the norm is finite, and $m$ units approximate the target at the Monte Carlo rate of [[e2021barron]] (Theorem 4).

## Formal statement

The setting is a target $f^\star$ on the cube $[0,1]^d$, approximated by a ReLU network, with the error measured either uniformly over the cube or in $L_2$ under a probability distribution on it. The first result is the upper bound of [[yarotsky2017error]] for the Sobolev class: the exponent is the dimension over the order of smoothness, and the depth is only logarithmic in the accuracy (Theorem 1).

![[Deep ReLU networks approximate a Sobolev target with weights of order epsilon to the minus d over s]]

The second result is the dimension-free rate of [[e2021barron]] for the Barron space. Its statement is about two-layer networks, and its error is an $L_2$ error under a distribution that the source leaves unspecified (Theorem 4).

![[Two-layer ReLU networks approximate a Barron target at rate m to the minus one half]]

The third result is the matching lower bound, which [[yarotsky2017error]] states as the theorem of continuous nonlinear widths and applies to ReLU networks (Theorem 3). It holds under the hypothesis that the weights are chosen from the target by a continuous map, and it says that the exponent of the upper bound cannot be improved by any parameterized family under that hypothesis, so the logarithm in the depth and the size is the only gap.

![[A Sobolev unit ball needs epsilon to the minus d over s weights under continuous weight selection]]

## Evidence and limits

The two Sobolev bounds agree in their exponent, and the upper bound carries an extra factor logarithmic in the inverse accuracy in both its depth and its size. The continuity hypothesis of the lower bound is not a technicality: [[yarotsky2017error]] notes that the weights that minimize the error are known to depend discontinuously on the target, even for shallow networks (Section 4.1). Without the hypothesis the source proves a weaker bound, of order $\varepsilon^{-d/(2s)}$, for one fixed architecture whose weights may be selected arbitrarily (Section 4.2, Theorem 4a), and recovers the strong order, up to a power of the logarithm, when the depth grows as a power of the logarithm of the inverse accuracy (Theorem 4b). What separates the three bounds is what may depend on the target and how deep the architecture may be.

Depth changes the exponent for a fixed smoothness. [[yarotsky2017error]] proves that a nonlinear twice differentiable function approximated by a network of fixed depth $L$ needs a number of weights that grows as the inverse accuracy to the power $1/(2(L-2))$ (Section 4.4, Theorem 6), so a shallower network pays a worse exponent; and in terms of the number of computation units, unbounded depth is asymptotically strictly more efficient for the smooth targets of the upper bound when the dimension over the smoothness is below that power and the order of smoothness exceeds two (Section 5). This is a statement about the depth of the architecture, not about training a deep network.

The limits are the ones the sources state. The upper bounds are about the existence of weights for a target, and the lower bound is about any parameterization whose weights depend continuously on the target; none of them says that gradient descent finds the weights. The Sobolev bound is uniform over the cube, while the Barron bound is an $L_2$ bound under a distribution the paper does not specify, so the two are not directly comparable as bounds on the same quantity. The constants of the Sobolev bound depend on the dimension and the order of smoothness, and the rate's exponent is what carries the dimension. The Barron rate is dimension-free only in its exponent and its constant in front of the norm: the Barron norm of a target may grow with the dimension, and the paper does not claim that it does not. Finally, the Sobolev setting assumes nothing of the structure of the target beyond smoothness, and [[yarotsky2017error]] says in its discussion that this may not reflect real data, which possess symmetries and hierarchical structure (Section 5).

## Relation to other ideas

- [[Universal approximation theorem]] is the qualitative statement that this page makes quantitative: that page is about which functions a network represents at all, and a rate is a cost, proved for a subclass of targets, that says how the width must grow as the accuracy rises.
- [[Curse of dimensionality]] is the phenomenon that the Sobolev exponent measures. The rate $\varepsilon^{-d/s}$ is the precise form the curse takes for targets with $s$ bounded derivatives, and the Barron space is a class of targets for which the rate carries no dimension ([[e2021barron]], Theorem 4).
- [[Barron space]] is the target class of the dimension-free rate, and [[Barron norm (definition)]] the quantity that controls it. [[Approximation theory]] is the classical framework the Sobolev results belong to.
- [[Depth separation]] is the other way to spend size: the fixed-depth bound above is a rate separation between depths, proved for a whole class of targets rather than for one constructed function.
- [[Compositional functions]] are the target class that the hub plans a page on, built as hierarchies of low-dimensional functions. The Sobolev assumption of this page is deliberately blind to such structure, which [[yarotsky2017error]] says in its discussion that real data have (Section 5).
