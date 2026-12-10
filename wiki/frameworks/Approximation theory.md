---
type: framework
summary: "Classical tools for how well a class of functions approximates a target."
home: "[[Frameworks]]"
prerequisites: []
models: ["[[Two-layer network]]"]
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

> [!claim]
> Approximation theory bounds the distance between a target function and the closest function in a class of networks — the approximation error — as a function of the size of the network and of the smoothness or structure of the target, worst-case over the targets of the class, with the weights chosen after the target rather than found by training.

**Approximation theory** asks, of a target function and a family of functions, how close the family can get: what the smallest achievable [[Approximation error (definition)|approximation error]] is, and how it falls as the family is allowed to grow. Its statements are worst-case bounds over a class of targets, of one kind: for every target in the class and every accuracy, a network in the family exists that is within that accuracy, and often with the size of the network made explicit as a function of the accuracy and of the target's smoothness. The family is chosen after the target — the weights are free, and nothing says that training finds them — so an approximation bound is a statement about what a network can represent, not about what it learns. The framework has two classical layers and one modern one. The first layer is density: a family is dense in a function space when it approximates every target of that space to any accuracy, the [[Universal approximation property|universal approximation property]]. The second is rates: for a restricted class of targets — smooth targets, or targets with a finite [[Barron norm]] — how the error falls with the width, the depth and the number of parameters, the subject of [[Approximation rates]]. The third is the modern quantitative theory for deep networks, which asks what depth buys: the survey of [[mukerjee2026approximation]] reviews all three, from the density theorems of Cybenko and Leshno, Lin, Pinkus and Schocken, through Barron's rate, to depth separations and Kolmogorov–Arnold networks.

## The idea

The three questions of the framework nest inside one another, and each answers the one before it less completely.

**Density** asks whether a family is dense in a space of targets: for every target and every accuracy, is there a member of the family within that accuracy? The first general answers are for one hidden layer. Cybenko proved that a network with one hidden layer and a continuous sigmoidal activation is uniformly dense in the continuous functions on the unit cube, by a Hahn–Banach and Riesz argument: if the family were not dense, a nonzero signed measure would annihilate every unit, and no nonzero measure does that for a sigmoid. Leshno, Lin, Pinkus and Schocken then characterized the continuous activations that work: exactly the non-polynomials, because a polynomial activation confines every network to the polynomials of one bounded degree. [[Universal approximation theorem]] is the page that states these results.

**Rates** ask how big the family must be for a given accuracy. Density says the error can be made arbitrarily small; it says nothing about how fast. The first rate is Barron's: for targets whose Fourier transform has a finite first moment — the [[Finite Barron norm|finite Barron norm]] — a one-layer sigmoidal network of $m$ units reaches an integrated squared error over a ball of radius $r$ at most $4 r^2 \lVert f^\star \rVert_{\mathrm{B}}^2 / m$, a constant over $m$ with no factor of the input dimension; Makovoz later sharpened the rate to $O(m^{-(d+1)/d})$, which the survey calls essentially optimal. For smooth targets — a target in the unit ball of a Sobolev space of order $s$ on the cube — [[yarotsky2017error]] proves that a ReLU network reaches uniform error $\varepsilon$ with about $\varepsilon^{-d/s}$ weights, a rate whose exponent carries the dimension. [[Approximation rates]] is the page that states both rates and their lower bounds.

**Depth** asks what the architecture buys. A single hidden layer is universal but may need many units, and the quantitative theory says when depth changes the answer: functions that a deep network computes with few parameters that every shallow network of bounded size stays far from, minimum widths at which density survives, and rates that improve with depth. The third layer is the one the survey of [[mukerjee2026approximation]] pushes furthest, to Kolmogorov–Arnold networks, which replace the fixed activation of a network by learnable univariate functions on its edges.

Two conventions run through the framework. The error is measured either uniformly over the domain or against a probability measure on it, and a bound in one is not a bound in the other. And the network that reaches the bound is chosen after the target: every statement of the framework is about the closure of the set of functions a family computes.

## A worked example

The smallest example is the staircase. Let the target be a Lipschitz function on $[0,1]$ with Lipschitz constant $\Lambda$, and let the activation be the Heaviside function. The proof of the next result is the whole method of approximation theory in miniature: partition the interval into $m$ cells of width $1/m$, put a unit at each partition point with the height equal to the increment of the target over the cell that ends there, and bound the error on a cell by the Lipschitz constant times the width of the cell. The result is a network that is a staircase following the target, with uniform error at most $\Lambda/m$, so an accuracy $\varepsilon$ is reached with a width of order $\Lambda/\varepsilon$ — a rate $1/m$ in the width, proved here by an explicit construction. Barron's bound below gives the rate $1/\sqrt{m}$ for the larger Barron class, in integrated squared error against a probability measure on a ball.

![[A one-layer Heaviside network approximates a Lipschitz target on the interval at rate one over the width]]

The staircase shows what a rate is. It uses the smoothness of the target only through the size of its derivative: on a cell the network is constant while the target moves by at most $\Lambda/m$, and the proof bounds the error by $\Lambda/m$. The two results below bear on the question of size in higher dimensions: [[yarotsky2017error]] gives a rate for smooth targets whose exponent carries the dimension, and the survey's Theorem 2.7 separates deep from shallow networks by hierarchical composition, in one dimension.

## What it has explained

**The cost of dimension for smooth targets.** For a target in the unit ball of a Sobolev space of order $s$ on the cube, a ReLU network reaches uniform error $\varepsilon$ with about $\varepsilon^{-d/s}$ weights (Theorem 1 of [[yarotsky2017error]]), and under continuous weight selection it needs at least a constant times $\varepsilon^{-d/s}$ weights (its Theorem 3); the dimension enters as a multiplier in the exponent, which [[Approximation rates]] reads as the precise form of the [[Curse of dimensionality]]. [[Approximation rates]] states the bound and its matching lower bound.

![[Deep ReLU networks approximate a Sobolev target with weights of order epsilon to the minus d over s]]

**A dimension-free rate.** For a target with a finite [[Barron norm]], a one-layer network of $m$ units reaches an integrated squared error over a ball of radius $r$ at most $4 r^2 \lVert f^\star \rVert_{\mathrm{B}}^2 / m$, with no factor of the input dimension. The bound carries the squared Barron norm, and the norm of a target may grow with the dimension. [[Approximation rates]] states this rate beside the Sobolev one.

![[A finite Barron norm gives a squared approximation error of order one over the number of units]]

**What depth buys.** A deep ReLU network computes a function of the iterated tent map — the $M^3 + 4$-fold composition of one tent function, of a single coordinate of the input — that every shallow network of at most $M$ semi-algebraic layers and at most $2^M/(T A P)$ nodes stays at least $1/64$ away from in $L_1$ on the cube. The deep network has $O(M^3)$ nodes and $d + 4$ distinct parameters; a shallow competitor of that size needs exponentially many nodes in $M$. The separation is one-dimensional and comes from hierarchical composition, not from high-dimensional geometry, and it holds for every shallow architecture whose activation is a semi-algebraic gate.

![[A deep ReLU network computes a function that every shallow network of bounded layers stays far from]]

These three are the statements the framework's own pages rest on. The density theorems that open the framework are stated on [[Universal approximation theorem]], and the rates that close it on [[Approximation rates]]; both pages are listed by the [[Expressivity]] hub, and this page is the framework they belong to.

## Where it stops working

- **Existence, not learning.** Every statement of the framework chooses the weights after the target, with no constraint on their size. None of them says that gradient descent or any other algorithm finds such a setting, and none bounds the error of a trained network. The survey of [[mukerjee2026approximation]] keeps approximation theory apart from optimization and statistical generalization (Section 1); that its statements choose the weights after the target is what the statements themselves say.
- **Worst case over the class.** The bounds are uniform over the targets of the class and say nothing about which target a given problem is. [[yarotsky2017error]] notes that its Sobolev setting, which assumes no hierarchical structure, "may not quite reflect typical real world applications, which usually possess symmetries and hierarchical and other structural properties substantially narrowing the actually interesting classes of approximated functions" (Section 5, Conclusion).
- **The domain.** The density theorems are stated on the unit cube or on a compact set; the rates on the cube or on a ball. A target on an unbounded domain, or a bound in a norm other than the uniform or the $L_2$ against a stated measure, is a separate statement, and the framework's results do not transfer to it without proof.
- **The activation.** The density results are about one fixed activation shared by every unit; the characterization of Leshno et al. is for continuous activations and, as the survey states it, on the unit cube. Per-unit activations, convolutions and attention change the family, and the theorems do not cover them; the survey notes that the approximation theory of convolutional networks and transformers is far less understood (Section 4).
- **One architecture at a time.** The framework bounds the error of a given family. It does not say which family to train: that a deep network needs fewer parameters for a smooth target does not say that training a deep network on a sample finds them, and the separation results are about what exists, not about what an optimizer converges to.

> [!note] No figure of this page
> The figures the wiki holds — the double descent of least squares, the random features test error, the tangent kernel, the output distribution of a wide network — plot none of this page's subject: no figure shows an approximation error against network size for a target class. The page therefore shows no figure and names none.

## See also

- [[Approximation rates]] — the rates the framework's quantitative layer produces, with their lower bounds.
- [[Universal approximation theorem]] — the density theorems that open the framework.
- [[Barron space]] — the target class of the dimension-free rate, and the [[Barron norm (definition)|norm]] that controls it.
- [[Curse of dimensionality]] — the phenomenon the Sobolev exponent measures.
- [[Depth separation]] and [[Width-bounded universal approximation]] — the two questions depth raises, planned on [[Expressivity]].
