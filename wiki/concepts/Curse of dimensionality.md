---
type: concept
summary: The exponential growth with the input dimension of the number of parameters and the training time needed for a given accuracy, and the structure in a target that keeps the exponent free of the dimension.
home: "[[Expressivity]]"
prerequisites: ["[[Universal approximation theorem]]", "[[Approximation rates]]"]
frameworks: ["[[Approximation theory]]"]
models: ["[[Two-layer network]]"]
explains: []
status: established
review: draft
---

> [!claim]
> For a worst-case target with $s$ bounded derivatives in $d$ dimensions, the number of parameters and the training time needed to reach a given accuracy grow as a power of the inverse accuracy whose exponent grows with $d$; for a target with a finite Barron norm the exponent of the number of units does not carry $d$.

The **curse of dimensionality** is the growth of the cost of a method with the dimension of its input; [[poggio2017why]] calls the exponential dependence on the dimension of the number of parameters needed for a smooth target the curse (Section 3.3). It is not a statement about one algorithm: the estimate of [[poggio2017why]] is the best possible among methods that know only that the target lies in the class (Theorem 1). This page states the cost in the units or the parameters of a network and in the training time, and it states the class of targets for which the exponent stops carrying the dimension ([[na2025curse]], Theorem 4.3; [[e2021barron]], Theorem 4).

The precise form is an exponent. If the target has $s$ bounded derivatives in $d$ variables, the cost grows as the inverse accuracy to the power $d/s$ ([[poggio2017why]], Theorem 1), so each extra dimension adds $1/s$ to the exponent, and an extra digit of accuracy costs a factor $10^{d/s}$ that is itself exponential in $d$. The same exponent appears in the number of weights of a ReLU construction, with the depth growing only logarithmically in the accuracy ([[yarotsky2017error]], Theorem 1). For the training time of a shallow network under gradient flow the exponent is $(d-2s)/(4s)$ for some target with $s$ bounded derivatives and $s < d/2$ ([[na2025curse]], Theorem 4.3). What changes the exponent is structure in the target: a target with a finite Barron norm is approximated at a rate whose exponent does not contain the dimension ([[e2021barron]], Theorem 4), while smoothness below half the dimension does not by itself put a target in that class ([[na2025curse]], Corollary 4.2).

## Intuition

The curse comes from counting cells. A function with $s$ bounded derivatives is close to its Taylor polynomial of degree $s-1$ on a cell of side $h$, with an error of order $h^s$, so to reach an error $\varepsilon$ the cells must have side about $\varepsilon^{1/s}$. The cube in $d$ dimensions holds about $\varepsilon^{-d/s}$ cells of that side, and each cell costs a fixed number of parameters to describe, so the number of parameters is about $\varepsilon^{-d/s}$ ([[yarotsky2017error]], Section 3.2). The dimension is in the exponent because the number of cells is a product of one factor per coordinate: the same construction that is cheap in one dimension is hopeless in a hundred.

Two things follow from the counting, and both matter for reading the rest of the page. The first is that the cost is a property of the class and not of a cleverer method: the estimate of [[poggio2017why]] is the best possible among methods that know only that the target lies in the class (Theorem 1 and the note after it). The second is that smoothness helps, but only through its order: a larger $s$ lowers the exponent $d/s$, and it does not remove the dimension from it. The exponent can stop carrying the dimension if one assumes something about the target other than the size of its derivatives, and that is what the Barron space and the compositional targets of [[Compositional functions]] do.

The same counting says when the exponent is small enough to look harmless. At $d = 2$ and $s = 2$ the exponent is one, so a hundredfold accuracy costs a hundredfold size; at $d = 100$ and $s = 2$ the exponent is fifty, so halving the error costs a factor $2^{50}$ ([[yarotsky2017error]], Theorem 1).

## The smallest model that shows it

The smallest case is a Lipschitz target on the cube, $s = 1$. Divide each coordinate into $N$ intervals, so that the cube is divided into $N^d$ cells of side $1/N$. The source approximates the target by local Taylor polynomials on that grid and writes them as a network with a number of parameters of order $N^d$ times a logarithm of $N$ ([[yarotsky2017error]], Section 3.2), and in one dimension the same count is reached by linear interpolation, whose error is at most a constant over $N$ (Section 3.3). Setting $N$ to the inverse accuracy gives uniform error $\varepsilon$ with $O(\varepsilon^{-d}\log(1/\varepsilon))$ parameters: the rate $\varepsilon^{-d/s}$ at $s = 1$, up to the logarithm.

The numbers are the content of the example. In one dimension a grid of a thousand points reaches an error of about $10^{-3}$ with a thousand parameters ([[yarotsky2017error]], Section 3.3). In ten dimensions the same error needs $1000^{10} = 10^{30}$ cells, and in a hundred dimensions it needs $10^{300}$. For a worst-case target of the class, no change in the architecture removes the count: the count is what the class requires, not what one construction happens to use, and the estimate is the best possible among methods that know only the class ([[poggio2017why]], Theorem 1).

The same model shows where the escape has to come from. A target that is a sum of a few ReLU units has a small [[Barron norm (definition)|Barron norm]], and $m$ units approximate it with squared error of order $1/m$ whatever the dimension ([[e2021barron]], Theorem 4). The difference between the two targets is not their smoothness, since both are Lipschitz; it is that one is an average of few units and the other is an arbitrary Lipschitz function, and an arbitrary Lipschitz function need not have a finite Barron norm when the dimension is above two ([[na2025curse]], Corollary 4.2). [[Barron space]] is the page on the class that the first one belongs to.

## Formal statement

The first statement is the classical one, for a shallow network with a smooth activation: the number of units needed for uniform error $\varepsilon$ on the Sobolev unit ball is of order $\varepsilon^{-d/s}$, and no reasonable method that knows only the class does better ([[poggio2017why]], Theorem 1).

![[A smooth target needs epsilon to the minus d over s units of a shallow network]]

The second statement is the corresponding construction for the ReLU, which states the depth as well as the number of weights: the depth grows logarithmically in the inverse accuracy and the number of weights as $\varepsilon^{-d/s}$ times a logarithm ([[yarotsky2017error]], Theorem 1).

![[Deep ReLU networks approximate a Sobolev target with weights of order epsilon to the minus d over s]]

The third statement says where the dimension-free class begins: for $s$ below half the dimension, there is a target with $s$ bounded derivatives that no Barron function of norm $\kappa$ approximates at a rate faster than $\kappa^{-2s/(d-2s)}$, so the smooth targets are not all in the Barron space ([[na2025curse]], Theorem 4.1 and Corollary 4.2).

![[Smoothness below half the dimension does not put a target in the Barron space]]

The fourth statement is the curse in training: for some target with $s$ bounded derivatives and $s < d/2$, the population risk of a shallow network under the Wasserstein gradient flow of the risk falls no faster than $t^{-4s/(d-2s)}$, so the time needed for a fixed accuracy is of order $\varepsilon^{-(d-2s)/(4s)}$ ([[na2025curse]], Theorem 4.3).

![[Training a shallow network on a smooth target takes time exponential in the dimension]]

## Evidence and limits

The statements are about existence, not about what training finds. The two approximation results construct weights for a target and say nothing about whether gradient descent reaches them ([[poggio2017why]], Theorem 1; [[yarotsky2017error]], Theorem 1), and the training result is about a flow in the mean-field description of a shallow network, which the source says captures gradient descent and stochastic gradient descent training with small step sizes; it is not about a deep network ([[na2025curse]], Theorem 4.3). The statements differ in what they count, so their exponents should not be read as one number: the approximation exponent is $d/s$, the training exponent is $(d-2s)/(4s)$, and neither statement is a bound on the number of samples.

The lower bounds are worst case over the target. The training result exhibits one hard target for each $s$ and $d$, and it does not say that every target with $s$ bounded derivatives is hard ([[na2025curse]], Theorem 4.3); the approximation lower bound says that no reasonable method that knows only the class does better on the whole ball ([[poggio2017why]], Theorem 1). A result about one easy target, or a method that uses more than the class, is outside both.

The escape is a condition on the target, and it is narrow. A target with a finite Barron norm is approximated at the Monte Carlo rate with a constant that does not depend on the dimension, but the norm itself may grow with the dimension, and the statement says nothing about how large it is; each unit still has one weight per input coordinate, so the number of parameters grows with the dimension through a factor ([[e2021barron]], Theorem 4).

![[Two-layer ReLU networks approximate a Barron target at rate m to the minus one half]]

Smoothness below half the dimension is not enough for the Barron space ([[na2025curse]], Corollary 4.2), and the source notes that regularity above $d/2 + 1$ is known to put a function in it, so the inclusion it rules out below half the dimension is known to hold above a higher threshold. [[Compositional functions]] are the other route that the hub plans a page on, and the review of [[poggio2017why]] is about the architectures that represent them; this page does not state a result for them.

The page states the curse for the number of parameters and for the training time, and it does not state a sample-complexity bound. The comparison of sample sizes in [[poggio2017why]], Section 8, is a calculation on top of a classical generalization bound and the source presents it as a comparison "derived" from a classical generalization bound, and says that its observations hold under the assumption that training finds the optimum parameters; it is not a theorem and this page does not state it as one.

## Relation to other ideas

- [[Approximation rates]] is the quantitative version of this page: it gives the rates for the Sobolev and the Barron classes, and the exponent $\varepsilon^{-d/s}$ is the precise form that the curse takes there.
- [[Barron space]] is the class for which the rate does not carry the dimension, and [[Barron norm (definition)]] is the quantity that decides the constant. The containment result above says that this class does not contain all the functions with $s$ continuous derivatives when $s$ is below half the dimension.
- [[Compositional functions]] are the targets built as hierarchies of low-dimensional functions. They are the class that the hub plans a page on, and the review of [[poggio2017why]] is about the architectures that represent them; this page does not state a result for them.
- [[Universal approximation theorem]] is the qualitative statement that a network can represent any continuous function. It gives no rate in the number of units, and the curse is exactly the cost that it leaves open.
- [[Depth separation]] is another way in which size is spent: a function that a deep network represents compactly may need exponentially many units in a shallower one. The curse is about the class of targets, and depth changes its exponent only when the architecture matches structure in the target ([[poggio2017why]], Theorem 2).
- [[Neural scaling laws]] are the empirical counterpart: their exponents are measured on trained networks, while the exponents of this page are derived from a class of targets, and the page does not claim that the two are the same.
