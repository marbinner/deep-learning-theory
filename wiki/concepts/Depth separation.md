---
type: concept
summary: For every depth there are functions that a network of that depth represents with a constant number of units per layer and that a network with fewer layers needs exponentially many units to approximate.
home: "[[Expressivity]]"
prerequisites: ["[[Universal approximation theorem]]", "[[Approximation rates]]"]
frameworks: ["[[Approximation theory]]"]
models: []
explains: []
status: established
review: draft
---

> [!claim]
> Depth is not only a way to pack more parameters into a network: for every depth $k$ there is a function that a network of depth of order $k^3$ and constant width represents exactly, and that no network of depth $k$ approximates to a constant accuracy unless its width is exponential in $k$.

**Depth separation** is the family of theorems that compare what networks of different depths can represent at the same cost. [[Universal approximation theorem|Universal approximation]] says that one hidden layer suffices for every continuous target if the width may grow without bound, so the interesting question is what the width must be. A depth separation answers it for one target at a time: it exhibits a function that a deep network computes with a number of units that is polynomial in the relevant size, and that every shallower network misses by a constant unless it has exponentially many units. Three papers carry the idea, and they differ in what is held fixed. [[telgarsky2016benefits]] separates depth $k$ from a depth of order $k^3$ in any dimension, including one, for a constructed oscillating target. [[eldan2016power]] separates three layers from two in a large dimension, for a target that is approximately radial, and needs almost nothing of the activation. [[safran2017depth]] turns that target into the indicator of a ball or an ellipsoid, a function of the kind a network is asked to learn, and adds an experiment on it. A later one, [[bruna2026multiscale]], bounds two-layer networks on a target that a deep convolutional network learns by SGD, under conditions on the target that it assumes. [[nichani2023provable]] prove both sides for three layers against two: training finds the deeper network.

## Intuition

A network adds the outputs of its units and composes its layers, and the two operations are not equally powerful. Adding units adds ridge functions: each unit is constant along the hyperplanes perpendicular to its weight vector, so a sum of $m$ units is a function of $m$ linear forms, and along any line it has a number of sign changes that grows at most polynomially in $m$ once the depth is fixed ([[telgarsky2016benefits]], Lemma 8). Composing layers multiplies the complexity: if a function rises and falls once, composing it with itself gives two rises and falls, and composing $k$ times gives $2^{k-1}$ ([[telgarsky2016benefits]], Lemma 17). The first construction is polynomial in the width, with the depth as its degree, and the second is exponential in the depth, and that gap is the separation.

The second family of arguments is geometric, and it is where the dimension enters. A two-layer network is a sum of functions of one linear form each, so the Fourier transform of the network multiplied by a smooth density is supported on a union of tubes through the origin, one tube per unit. In dimension $d$ a union of $m$ tubes meets a large sphere in a fraction of its area of order $m\mathrm{e}^{-d}$, so unless $m$ is exponential in $d$ the tubes miss almost all of a sphere of large radius ([[eldan2016power]], Section 2). A target whose Fourier transform has a constant part of its mass far from the origin therefore cannot be close to any such sum. A three-layer network escapes the argument because it can compute the norm of the input first and then a function of the norm, and a function of the norm has a radial Fourier transform, spread over every direction.

## The smallest model that shows it

The one-dimensional case is the smallest, and it is the whole of the argument of [[telgarsky2016benefits]] once the dimension is projected away. Let $\varphi$ be the ReLU and let $h$ be the [[Sawtooth function|triangle wave]],

$$h(z) = \min\{\varphi(2z),\; \varphi(2 - 2z)\},$$

which rises from $0$ to $1$ and falls back to $0$ on $[0,1]$. It is computed by a network with two units in its hidden layer and one in its output layer, so $h^{\circ j}$ is computed by a network of $2j$ layers and $3j$ nodes (two units in each of the $j$ hidden layers and one unit in each of the $j$ output layers of the copies). Composing once doubles the number of teeth, so $h^{\circ j}$ has $2^{j-1}$ teeth and its Lipschitz constant is $2^j$ ([[telgarsky2016benefits]], Lemma 17).

Now take $j = k^3 + 4$ and let the target be $f^\star(x) = h^{\circ j}(x_1)$ on the cube $[0,1]^d$. It is computed by a ReLU network with $2k^3 + 8$ layers, $3k^3 + 12$ nodes and $4 + d$ distinct parameters. A network with at most $k$ layers and at most $2^k/(T\alpha\beta)$ nodes, on the other hand, has at most about $2^{k^3+2}$ sign changes along any line ([[telgarsky2016benefits]], Lemma 8 with the constants of its Section 3.4), against the $2^{k^3+4} + 1$ of the target. A counting lemma then says that two functions whose numbers of sign changes differ by a factor of four differ in $L^1$ by at least a constant on a set of intervals of fixed total length, and averaging over the lines parallel to the first axis gives the bound $1/64$ ([[telgarsky2016benefits]], Lemma 7 and the proof of Theorem 1).

Two features of this example are worth keeping. The gap is between depth $k$ and a depth of order $k^3$, not between $k$ and $k+1$: the proof pays a cubic in the depth for the exponential in the width ([[telgarsky2016benefits]], Theorem 1). And the target is rough: its Lipschitz constant is $2^{k^3+4}$, and [[safran2017depth]] describes it as a highly oscillatory function whose Lipschitz constant is exponential in the depth. The next two results replace the target with one whose Lipschitz constant is polynomial in the dimension, or with the indicator of a ball, at the cost of the dimension.

## Formal statement

The first statement is the depth hierarchy in any dimension. Its class of shallow networks is not only ReLU networks: it is every network whose gates are [[Semi-algebraic gate|semi-algebraic]], a class that contains the ReLU, the maximization gate, indicator gates and piecewise-polynomial gates, and it also contains linear combinations of decision trees. The separation is therefore against convolutional networks with ReLU and max gates, sum-product networks and boosted decision trees as well ([[telgarsky2016benefits]], Theorem 1 and Lemma 6).

![[A deep ReLU network can be exponentially narrower than any shallow network that approximates it]]

The second statement separates three layers from two, and it needs the dimension to be large. Its conditions on the activation are weak: a two-layer network of its units must approximate every Lipschitz function of one variable that is constant outside a bounded interval, with a number of units of order the interval length times the Lipschitz constant over the accuracy, and the activation must grow at most polynomially. ReLU, sigmoid and threshold activations meet both ([[eldan2016power]], Assumptions 1 and 2).

![[A three-layer network needs exponentially many more units at depth two in high dimension]]

The third and fourth statements concern a target that is not constructed for the proof: the indicator of a ball or an ellipsoid. The lower bound is a reduction from the second statement, and the upper bound is the construction that makes the comparison meaningful, a three-layer network that computes the squared norm and thresholds it ([[safran2017depth]], Section 3 and Theorem 2).

![[The indicator of an ellipsoid needs exponentially many units in a two-layer network]]

![[A three-layer network approximates the unit ball indicator with polynomially many units]]

The fifth statement is about a target that is built in levels, the [[Multiscale single-index model]]. It has $L$ levels, one filter in each, and is itself a convolutional network with $L$ layers. The bound is on two-layer networks that read the whole input, with any activation. It differs from the others in two ways. The required width is a power of the dimension, with an exponent that grows as the error allowed gets smaller, and not an exponential. And it rests on two conditions on the target's Hermite expansion, which the source assumes and does not check for a named activation.

![[Two-layer networks of polynomial width miss a multiscale single-index target]]

## Evidence and limits

All five statements are about approximation. The fourth is an upper bound: a three-layer network approximates the unit ball indicator to accuracy $\delta$. The others are lower bounds: each names a target and shows that no shallow network of the stated size approximates it. None says that gradient descent finds the weights of the deep network. ([[telgarsky2016benefits]], [[eldan2016power]] and [[safran2017depth]] state them in these terms.) The gap between what a network can represent and what training finds is the subject of [[Hardness of learning neural networks]]. For the fifth target there is a separate theorem on the deep side: [[Online SGD on the correlation loss learns every level of a multiscale single-index target|online SGD finds the filters]] of a deep network that has the target's form. In one case the two sides are proved together. [[A three-layer network learns the positive part of a quadratic form that no two-layer network of polynomial size approximates|A three-layer network learns the positive part of a quadratic form]] by a simple two-stage gradient descent, from polynomially many samples, and a two-layer network cannot represent this target unless its width or its weights are super-polynomial. Nothing on this page bounds what a shallow network needs to learn a target that it can represent.

The targets of the first four statements are of three kinds, and the price of each is visible in its statement. The sawtooth of [[telgarsky2016benefits]] is one-dimensional and explicit, but its Lipschitz constant is exponential in the depth, and [[safran2017depth]] contrasts it with the functions it studies, which it calls likely to be learnable from data. The target of [[eldan2016power]] is bounded and approximately radial, and the constants of the proof are chosen sufficiently large rather than given numerically; the width of the deep network is of order $d^{19/4}$, and the paper does not claim that the exponent is sharp. The ball indicator of [[safran2017depth]] is the most natural of the three, and the accuracy that its lower bound rules out at depth two shrinks with the dimension as $1/d^4$, so the separation is asymptotic.

The dimension plays different roles. The first separation holds in one dimension and separates depths that differ by a cubic factor ([[telgarsky2016benefits]], Theorem 1). The second and third need the dimension to be large, separate depths that differ by one layer, and pay for it with a width or an accuracy that depends on the dimension ([[eldan2016power]] and [[safran2017depth]], Theorem 1 of each). No statement here separates depth $k$ from depth $k+1$ in a fixed dimension.

The only experiment on this page is the one of [[safran2017depth]]. On data drawn in $\mathbb{R}^{100}$ with labels from the unit ball indicator, a three-layer network of about ten thousand parameters reached a lower validation error than two-layer networks of up to about eighty thousand, and doubling the width of the two-layer networks gave diminishing returns (Section 3.1). The source reads this as the approximation gap of its theorems showing up in training; the experiment varies the architecture and holds the data, the loss and the optimizer fixed, so it is evidence for that reading and not a proof of it.

## Relation to other ideas

- [[Universal approximation theorem]] is the statement that a single hidden layer suffices, with no bound on the width. A depth separation is what that theorem leaves open: the width may have to be exponential for some targets, and depth is what avoids the exponential.
- [[Approximation rates]] measures the cost of accuracy for a whole class of targets at a fixed depth. [[yarotsky2017error]] proves there that a network of fixed depth $L$ needs a number of weights that grows as the inverse accuracy to the power $1/(2(L-2))$ for a smooth nonlinear target (Theorem 6), which is a rate separation between depths. The results here are about one function each, and the gap that the first three prove is exponential in the depth or in the dimension; the fixed-depth bound is about every nonlinear smooth target, and its gap is a power of the inverse accuracy.
- [[Curse of dimensionality]] is the exponential cost in the dimension that smooth targets pay at any depth. Depth separation is a different exponential, in the width at a fixed depth. [[yarotsky2017error]] notes in its discussion that the Sobolev setting may not reflect real data, which possess symmetries and hierarchical structure (Section 5).
- [[Compositional functions]] are the targets that depth is meant to help with, built as hierarchies of low-dimensional functions. The sawtooth is a composition that a shallow network cannot follow: its teeth are copies of one wave, made by composing the wave with itself.
- [[Width-bounded universal approximation]] is the complementary statement that a deep network of small fixed width is universal, so universality does not need a growing width if the depth may grow.
- [[Linear regions of ReLU networks]] counts the pieces of a ReLU network as a function of its depth and width. The crossing number of [[telgarsky2016benefits]] is a one-dimensional count of the same kind, and its Lemma 8 bounds it by a quantity that grows exponentially in the depth.
- [[Multilayer perceptron]] is the architecture of the shallow networks in every statement on this page, and of the deep ones in the first four. The deep network of the fifth is convolutional. None of the lower bounds is for a recurrent or attention network or for a shallow network that shares its filters across patches, though the class of semi-algebraic gates of the first statement covers the convolutional networks with ReLU and max gates that [[telgarsky2016benefits]] names.
