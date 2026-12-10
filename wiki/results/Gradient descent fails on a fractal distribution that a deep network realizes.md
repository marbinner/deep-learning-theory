---
type: result
summary: There is a fine Cantor distribution that a deep ReLU network realizes and a shallow one needs exponentially many units for, and on which the paper argues that gradient-based training of the deep network returns chance-level error.
rigor: heuristic
provenance: published
source: "[[malach2019deeper]]"
locator: "Corollary 4"
assumes: ["[[Cantor distribution]]", "[[ReLU network of depth t and width k]]", "[[Uniform initialization with bias one half]]", "[[Linear hinge loss]]", "[[Gradient-based training]]", "[[Depth logarithmic in the width]]"]
quantity: ["[[Classification error]]"]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Hardness of learning neural networks]]"]
review: draft
---

Let the data and target be a [[Cantor distribution|fine Cantor distribution]] on $\mathbb{R}\times\{\pm 1\}$, let the network be a [[ReLU network of depth t and width k|ReLU network of depth $t$ and width $k$]] with $k\ge 10$, and let the depth satisfy $t>c_1\log(k/\delta)+c_2$ for constants $c_1,c_2$ ([[Depth logarithmic in the width]]). Start from the [[Uniform initialization with bias one half|uniform initialization with bias one half]] and train with the [[Linear hinge loss|linear hinge loss]] by a [[Gradient-based training|gradient-based algorithm]]. Then there is a fine Cantor distribution that a depth-$t$ width-$10$ network realizes with zero error, that no one-hidden-layer network with fewer than $2^{t-1}$ units realizes, and on which the algorithm returns a network whose classification error is $1/2$ with probability at least $1-\delta$.

```quote
There exist two constants $c_{1},c_{2}$, such that
for every width $k\geq 10$ and $\delta\in(0,1)$, for
every depth $t>c_{1}\log(\frac{k}{\delta})+c_{2}$ there exists
a distribution $\mathcal{D}$ on $\mathbb{R}\times\{\pm 1\}$ for which:

- 1.

$\mathcal{D}$ can be realized by a neural network of depth
$t$ and width $10$.

- 2.

$\mathcal{D}$ cannot be realized by a one-hidden layer network
with less than $2^{t-1}$ units.

- 3.

Any gradient-based algorithm trying to learn a neural-network
of depth $t$ and width $k$,
with initialization and loss described in Theorem 5,
returns a network with error $\frac{1}{2}$
w.p $\geq 1-\delta$.
```

> [!notation]
> - $\delta$ — the failure probability: the statement holds with probability at least $1-\delta$.
> - $c_1$, $c_2$ — the constants in the depth threshold.
> - $P$ — the approximation curve of the Cantor distribution: $P(j)=1/2+1/2\sum_{i=1}^{j}q_i$, the probability that an example is positive or lies in one of the first $j$ negative levels of the set.
> - $\rho$ — the rate of the strong depth separation: the error of a shallow network is at least $1/2-\rho^{n-t'}$ for a network of depth $t'<n$.

## Proof

The proof combines the depth separation of Section 4 with the gradient bound of Theorem 5. A Cantor distribution is realized with zero error by a network of depth $t$ and width $10$ that reverses the iterated function system (Theorem 1), while a one-hidden-layer network needs at least $2^{t-1}$ units: Appendix E counts at least $2^{n-1}+1$ linear regions for the distribution, with $n=t/2$ the depth of the fractal, and at most $k+1$ for a shallow network on the line of width $k$ (Section 4.1 and Appendix E). For the fine distribution, the approximation curve is $P(0)=\dots=P(n-1)=1/2$ and $P(n)=1$, so Theorem 5 gives a population gradient of norm at most $5(P(n')-1/2)$ and an error of at least $(3/2-P(n'))(1-P(n'))$ with probability at least $1-\delta$, for $n'$ logarithmic in the number of neurons. Choosing the fractal depth large enough makes the gradient exponentially small and the error $1/2$; Corollary 5 gives the analogous population-gradient bound, at most $5\rho^{n/2}$ and $3\rho^{n/2}$, and an error of at least $1/2-(3/2)\rho^{n/2}$, for every Cantor distribution with a strong depth separation. The step from the population gradient to a gradient-based algorithm is argued rather than proved: the paper says that the population gradient is exponentially close to zero with high probability, so that even a small amount of stochastic noise in the gradient estimation makes the algorithm fail, and that stochastic gradient steps are "highly unlikely" to converge to a solution with error better than $1/2$ (Section 5.1).

## Remarks

- Part 3 is the paper's argument from Theorem 5, which bounds the population gradient at the initialization; the paper's prose says that stochastic steps may move from the initialization and are "highly unlikely" to converge to a solution with error better than $1/2$ (Section 5.1). Parts 1 and 2 are proved (Theorem 1 and the linear-region count of Appendix E).
- The source's distribution is on $\mathbb{R}\times\{\pm 1\}$, so the input dimension is one; the depth separation is in the depth of the fractal, not in the input dimension.
- The theorem fixes the initialization and the hinge loss; it is not a statement about every training procedure. A procedure that does not follow the gradient, such as Gaussian elimination on a parity, is outside its scope.
- The paper also states the result for every Cantor distribution with a strong depth separation (Corollary 5), and conjectures the general principle that a distribution no shallow network approximates is not learnable by gradient descent even with a deep architecture (Conjecture 1).
- The source's experiments are on the same synthetic fractal distributions (Section 6), so they illustrate the theorem rather than test it on natural data.
