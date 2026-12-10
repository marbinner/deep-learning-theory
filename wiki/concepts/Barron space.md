---
type: concept
summary: The class of continuous functions that an infinite-width two-layer ReLU network represents with a finite Barron norm, for which two-layer networks achieve dimension-free approximation.
home: "[[Expressivity]]"
prerequisites: ["[[Approximation rates]]", "[[Universal approximation theorem]]"]
frameworks: []
models: []
explains: []
status: established
review: draft
---

> [!claim]
> A target lies in the Barron space if a continuum of single ReLU units, weighted by a probability distribution with a finite expected cost, represents it; two-layer ReLU networks of $m$ units then approximate it with squared $L_2$ error at most three times its squared Barron norm over $m$, with a constant and an exponent that do not depend on the input dimension.

**The Barron space** is the class of functions on the cube that an infinitely wide two-layer ReLU network represents, with a finite norm that measures the cost of the representation. It is the answer to the question that [[Universal approximation theorem|universal approximation]] leaves open — not whether a two-layer network can represent a function, but which functions a *finite* two-layer network represents cheaply, and how cheaply. The name honours the analysis of two-layer networks by Barron; the space is defined by the representation, not by the smoothness of the function, and this is what separates it from the Sobolev spaces of classical approximation theory. The definition, the norm and the two theorems below are assembled by E, Ma and Wu, who named the space and showed that it is the right space for two-layer networks in the sense that optimal direct and inverse approximation theorems hold for it ([[e2021barron]], Section 1); the paper notes that not all of the results of this section are new, and credits its Proposition 2 to a result proved by Klusowski and Barron and its Rademacher-complexity estimate to similar results found earlier ([[e2021barron]], Section 1 and Section 2.3). Every theorem number in this page is the one the arXiv text of the paper gives; the published version numbers its theorems differently ([[e2021barron]]).

## Intuition

A two-layer ReLU network of the kind the source studies computes $x \mapsto \frac{1}{m}\sum_{j=1}^m a_j \varphi(w_j^\top x + c_j)$: an average of $m$ ridge functions, each a ReLU of one direction in the input. The Barron space asks that the target be an average of the same kind, but over a continuum: a probability distribution $\rho$ over the triples $(a, w, c)$ of one unit's output weight, direction and bias, such that the target is the expectation

$$f^\star(x) = \mathbb{E}_{(a,w,c) \sim \rho}\bigl[ a\, \varphi(w^\top x + c) \bigr],$$

and that the average cost $\mathbb{E}_\rho[\lvert a \rvert (\lVert w \rVert_1 + \lvert c \rvert)]$ be finite. The smallest such cost, over all distributions that represent the target, is the [[Barron norm (definition)|Barron norm]] (the source writes the representation with its own letter for the direction; this wiki writes $w$, because $b$ is the bias of a layer). Two consequences follow at once. The class contains every single ReLU unit, which has a corner and no smoothness beyond Lipschitz continuity: the norm measures how economically a two-layer network represents a function, not how differentiable it is. And approximating a target in the space by a finite network is a Monte Carlo problem: draw $m$ units from the distribution that represents the target and average them, and the error falls as $1/m$ in squared error — the Monte Carlo rate — whatever the input dimension ([[e2021barron]], Section 2.2).

The class reaches beyond the smooth functions. A Fourier computation shows that a continuous function whose Fourier transform decays fast enough — in the sense that the integral over frequencies of the squared $\ell_1$ norm of the frequency times the absolute value of the Fourier coefficient is finite, the quantity the source gives a name to in its Proposition 2 — lies in the space, which covers Gaussians and positive definite functions ([[e2021barron]], Proposition 2 and Remark 2). The class is also the union of the reproducing kernel Hilbert spaces of all kernels of the form $k_\pi(x, x') = \mathbb{E}_{\pi}[\varphi(w^\top \tilde x) \varphi(w^\top \tilde x')]$, where $\tilde x$ is the input with a constant coordinate appended, over distributions $\pi$ on the directions ([[e2021barron]], Proposition 3): every Barron function is a kernel function for some suitable kernel, and the Barron norm is the smallest RKHS norm over such kernels.

What carries the dimension is the norm. The rate's exponent and the constant in front of it do not depend on the dimension ([[e2021barron]], Section 1), but the paper claims nothing about how large a target's Barron norm is, and the bound is only as good as that norm.

## The smallest model that shows it

The definition is written for a general activation function; for ReLU the Barron norm of a single unit $a \varphi(w^\top x + c)$ is at most $\lvert a \rvert (\lVert w \rVert_1 + \lvert c \rvert)$ — put all the mass of $\rho$ on its own parameters, and one unit represents it exactly, with error zero at every $m \ge 1$. The interesting case is a target that admits the representation of the source (its equation (1)): an integral of units against a probability distribution with finite expected cost. Sampling $m$ units from the distribution that represents the target, the theorem below bounds the squared error by three times the squared norm over $m$ — the more units one draws, the smaller the error. The source motivates the representation with its Fourier analog: writing a function as an integral of cosines against a measure is the same computation for the cosine activation, though there the measure is not normalizable, which is what makes the ReLU case different ([[e2021barron]], Eq. (2)).

The one-dimensional case shows what the norm does not see. A Lipschitz function on $[0,1]$ is piecewise approximable by many ReLU units with a constant term, at cost proportional to their number and uniform error at most the inverse of it ([[yarotsky2017error]], Section 3.3). Such an interpolant lies in the Barron space by its definition: a finite sum of ReLU units with a constant term is a finite-cost combination of units, so its norm is finite. The source does not say whether a general Lipschitz function lies in the space: its Proposition 2 puts a Fourier condition on a continuous target and concludes that the target lies in the space, and the Barron bound says only that the error of the $m$-unit average is at most $3 \lVert f^\star \rVert_{\mathrm{B}}^2 / m$.

## Formal statement

The space itself is defined by the representation and the norm; both are notes of their own. The Barron norm is the smallest expected cost of a distribution that represents the function as an infinite-width two-layer network ([[e2021barron]], Eq. (3)).

![[Barron norm (definition)]]

The condition on a target is that it lie in the space: continuous, with finite Barron norm ([[e2021barron]], Section 2.1).

![[Target in the Barron space]]

The two theorems that make the space the right one for two-layer networks are a direct and an inverse approximation theorem, with matching dependence on the norm. The direct theorem is the Monte Carlo bound ([[e2021barron]], Section 2.2): $m$ units with squared error at most three times the squared norm over $m$, a path norm of that network at most twice the Barron norm, and no dimension in the constant or the exponent; in the proof the network is drawn at random from the representing distribution, and the two bounds hold together with positive probability ([[e2021barron]], Section 2.5.3).

![[Two-layer ReLU networks approximate a Barron target at rate m to the minus one half]]

The inverse theorem runs the argument backwards: a continuous target that is the pointwise limit of two-layer networks whose path norms are all bounded by a constant lies in the Barron space with norm at most that constant ([[e2021barron]], Theorem 5). Together the two theorems give the characterization the source states in its introduction: a function belongs to the Barron space if and only if it can be approximated by well-behaved two-layer networks, and the approximation error is controlled by the norm of the space — the property that makes it the right space for two-layer networks ([[e2021barron]], Section 1).

The space is also cheap to learn from. The [[Rademacher complexity]] of the ball of fixed radius in the Barron space is at most that radius times a constant times the square root of the dimension's logarithm divided by the sample size, so it grows only as the square root of the logarithm of the dimension, and the paper concludes from this that Barron functions can be learned efficiently ([[e2021barron]], Theorem 6).

## Evidence and limits

The theorems are proved, and the proof of the direct theorem is a law of large numbers: the target is an expectation over single units, $m$ units drawn from the representing distribution give a Monte Carlo estimate of it, and Markov's inequality turns the expected squared error into the bound for a drawn network whose path norm is also controlled ([[e2021barron]], Section 2.5.3). What the results do not say:

- **The error is an $L_2$ error under a distribution the paper does not specify** ([[e2021barron]], Section 1): the bound is not uniform over the cube, and the source fixes no distribution on the inputs. The Barron norm, by contrast, is an infimum over distributions of the network's parameters, and no distribution on the inputs enters it.
- **Nothing is trained.** The weights are drawn from the distribution that represents the target, which is not known in practice; the theorems are about the existence of weights.
- **The norm may grow with the dimension.** The exponent and the constant in front of it are dimension-free, but the paper claims nothing about the size of a target's Barron norm as $d$ grows.
- **The norm is not the spectral norm of Barron's original papers**, which differs from it (Remark 1 of the source); a result quoted with this norm is not a result about that one.
- **The paper itself uses "space" and "norm" loosely**: the quantities it defines are not checked to be norms, and it says so (Section 1).

The source's own comparison sets the scale of the result. In high dimension the best rate one can hope for is the Monte Carlo rate, so the rate does not distinguish approximation schemes; the function space and its norm do ([[e2021barron]], Section 1). The source goes further in its conclusion: the Rademacher complexity of the Barron ball scales as the radius over the square root of the sample size, as that of an RKHS does, whether by coincidence or for deeper reasons the paper does not settle; from this and the approximation bound together, the population risk of the two-layer model should scale as the approximation error plus the estimation error, $O(1/m) + O(1/\sqrt{n})$, like the kernel method and the residual model, with the difference in the coefficients, which are the norms of the target in the corresponding spaces ([[e2021barron]], Section 4). The two bounds of this page and the Sobolev bounds measure different quantities — uniform error against $L_2$ error under a distribution the paper does not specify. The source of the Sobolev bound never names the Barron space, and the source of this page never names the Yarotsky bound; the comparison of the two settings is this page's own. On the assumptions side, [[yarotsky2017error]] assumes smoothness of the target and [[e2021barron]] membership in the Barron space.

## Relation to other ideas

- [[Approximation rates]] is the page this one is a target class of: the Barron space is where the Monte Carlo rate is dimension-free, and [[yarotsky2017error]]'s Sobolev results are the contrast on the smoothness side.
- [[Universal approximation theorem]] says that a network can represent any continuous function; the Barron space says which targets a two-layer network represents *cheaply*, with a finite-network error that falls at the Monte Carlo rate.
- [[Sobolev space (definition)]] and its unit ball are the classical assumption this class is built against: smoothness measured by derivatives versus representation measured by units.
- [[Representation cost]] is the parameter side of the same question: the source calls the path norm of a finite network the analog of the Barron norm of the function it represents (Remark 3), and the hub describes [[Representation cost]] as the smallest parameter norm needed to represent a function.
- The source's second part builds the analogous space for residual networks, the flow-induced function space, for which the paper proves direct and inverse approximation theorems of the same program but with a rate in the depth $L$ and norms of its own (Theorems 11 and 12) ([[e2021barron]], Section 3); the wiki holds no note on it yet.
