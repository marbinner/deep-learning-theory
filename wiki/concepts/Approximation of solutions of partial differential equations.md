---
type: concept
summary: "When a network approximates the solution of a high-dimensional equation at a cost that does not grow exponentially with the dimension."
home: "[[Expressivity]]"
prerequisites: ["[[Universal approximation theorem]]", "[[Approximation rates]]"]
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> The solution of a high-dimensional partial differential equation can be rewritten as an expectation over the paths of a diffusion or as a backward stochastic differential equation; the Monte Carlo estimate of that expectation has a proved rate whose exponent does not carry the dimension, and a network trained on the rewriting reaches sub-percent relative errors on three equations in one hundred dimensions.

**Approximation of solutions of partial differential equations** is the place where the expressivity of a network meets a problem whose difficulty is measured by its dimension. The classical [[Approximation rates|approximation rate]] for a smooth target on a cube in $d$ dimensions is $\varepsilon^{-d/s}$ weights: the exponent carries the dimension, so a hundred-dimensional target with two bounded derivatives needs about $\varepsilon^{-50}$ weights, and doubling the accuracy costs a factor of $2^{50}$ ([[yarotsky2017error]], Theorem 1). That rate is a worst case over all smooth targets, and it is the [[Curse of dimensionality|curse of dimensionality]] made precise. The two sources behind this page take another route for partial differential equations: they write the solution at a point as an expectation over the paths of a diffusion, and they estimate that expectation by sampling. The rate of the estimate is proved ([[billaudfriess2019stochastic]], Section 2.1), and the source of the nonlinear representation reports that its network method reaches sub-percent relative errors on three equations in one hundred dimensions ([[han2018solving]]).

The mechanism is a probabilistic representation of the solution. The [[A Feynman-Kac representation writes the solution of an elliptic PDE as an expectation over the paths of a diffusion|Feynman–Kac formula]] writes the solution of a linear elliptic equation at a point as an expectation over the paths of a diffusion that starts at that point and is stopped when it leaves the domain ([[billaudfriess2019stochastic]], Theorem 2.1), and the nonlinear Feynman–Kac formula of [[han2018solving]] writes the solution of a semilinear parabolic equation along the paths of a diffusion as the solution of a [[Backward stochastic differential equation|backward stochastic differential equation]] ([[A semilinear parabolic PDE has a backward stochastic differential representation]]). An expectation is estimated by averaging over samples, and the error of that average falls as the square root of the number of samples whatever the dimension of the state ([[The Monte Carlo error of a Feynman-Kac expectation falls with the square root of the number of paths]]). The trained network does not estimate the expectation directly; it replaces the unknown functions of the representation by networks and is trained on the rewriting. What the source reports for the trained network is measured, not proved: the deep BSDE method reaches sub-percent relative errors on three equations in one hundred dimensions ([[The deep BSDE method reaches sub-percent relative errors on three partial differential equations in one hundred dimensions]]).

## Intuition

The curse of dimensionality is a statement about grids. A function on $[0,1]^d$ with $s$ bounded derivatives is approximated to error $\varepsilon$ by interpolating it on a grid of cells of side $\varepsilon^{1/s}$, and the cube holds about $\varepsilon^{-d/s}$ such cells; each cell costs a fixed number of parameters, so the network needs about $\varepsilon^{-d/s}$ of them ([[yarotsky2017error]], Section 3.2). The dimension enters as a multiplier in the exponent because the grid must cover every direction, and the number of cells is the product of the numbers along the axes.

A probabilistic representation removes the grid. The solution of the equation at a point is not a value to be tabulated over the state space; it is an average of a quantity computed along a single random path of a diffusion that starts at that point. Estimating that average is a Monte Carlo problem: the error of the mean of $M$ independent samples is of order $M^{-1/2}$, and this rate does not depend on how many coordinates the diffusion has, because each sample is one path in whatever dimension the equation has ([[billaudfriess2019stochastic]], Section 2.1). The source states the complexity of one pointwise evaluation as $O(\varepsilon^{-4})$ and says nothing about the cost of a single step of its scheme in the dimension.

The network enters at the point where the representation is not closed-form. For the linear elliptic equation the Feynman–Kac expectation is of a functional built from the given boundary data and source term, so it can be estimated by sampling without knowing the solution ([[billaudfriess2019stochastic]], Section 2.1); it is the semilinear parabolic representation that the network enters, because its driver carries the unknown gradient. The backward stochastic differential equation of [[han2018solving]] makes this concrete: its value process $Y_t$ and martingale process $\zeta_t$ are unknown functions of time and of the diffusion's state, and the equation determines them only together. The deep BSDE method replaces the gradient of the solution, which the equation propagates along the path, by neural networks, stacks the sub-networks by the Euler scheme of the diffusion, and trains the parameters on the loss (8), the expected squared difference between the terminal condition and the output of the stacked network, so that the network learns the solution at the points the paths visit rather than on a grid over the whole space.

> [!notation]
> - $\varepsilon$ — the accuracy asked of the approximation: the target error of the network or of the Monte Carlo estimate.
> - $M$ — the number of independent samples of the diffusion whose functional is averaged.
> - $s$ — the order of smoothness of a target in the Sobolev rate $\varepsilon^{-d/s}$, not a time variable.
> - $u$ — the solution of the partial differential equation, the function being approximated; the same meaning as in the statements below, not the state process of [[Ito diffusion]].
> - $Y_t$ — the value process of the backward stochastic differential equation; the same meaning as in [[Backward stochastic differential equation]].
> - $\zeta_t$ — the martingale process of the backward stochastic differential equation; the same meaning as in [[Backward stochastic differential equation]].
> - $\beta$ — the Dirichlet boundary data of the elliptic equation; the same meaning as in [[A Feynman-Kac representation writes the solution of an elliptic PDE as an expectation over the paths of a diffusion]], not the diffusion coefficient of [[Ito's formula]].
> - $\mathcal{A}$ — the elliptic operator of the equation, $\mathcal{A}(u) = -\mathcal{L}(u) + \kappa u$, where $\mathcal{L}$ is the infinitesimal generator of the diffusion.
> - $\nu$ — the source term of the elliptic equation inside the domain.
> - $\kappa$ — the potential of the elliptic operator.
> - $D$ — the domain of the elliptic equation; $\partial D$ its boundary and $\overline{D}$ its closure.

## The smallest model that shows it

The smallest case is the linear elliptic equation of [[billaudfriess2019stochastic]] in one dimension, where the representation is exact and the dimension-free rate is visible. Let $D = (0,1)$ and let the equation be $\mathcal{A}(u) = \nu$ with Dirichlet data $\beta$ on $\partial D$, where $\mathcal{A}(u) = -\mathcal{L}(u) + \kappa u$ and $\mathcal{L}$ is the generator of a one-dimensional diffusion. The [[A Feynman-Kac representation writes the solution of an elliptic PDE as an expectation over the paths of a diffusion|Feynman–Kac formula]] (Theorem 2.1 of the source) gives

$$u(x) = \mathbb{E}\big[F(u, u^{x})\big], \qquad x \in \overline{D},$$

with $F$ the boundary value at the exit time discounted by the potential, plus the integral of the source along the path, likewise discounted. In one dimension the diffusion is a standard Brownian motion with drift, the exit time from $(0,1)$ has finite mean, and the expectation can be computed by averaging $M$ simulated paths: the error of the mean is $O(M^{-1/2})$, and the cost is $O(M\, \Delta t^{-1})$ steps of the scheme, the expected number of steps per path being bounded under $(H1)$–$(H5)$. The exponents $-1/2$ and $-4$ are the ones the source proves for every dimension; its own test cases start at $d=5$.

The same computation in $d$ dimensions is what [[The Monte Carlo error of a Feynman-Kac expectation falls with the square root of the number of paths]] states: the error splits into a time-integration error of the Euler–Maruyama scheme and a Monte Carlo error of order $M^{-1/2}$, and the cost of one pointwise evaluation at root-mean-square precision $\varepsilon$ is $O(\varepsilon^{-4})$, or $O(\varepsilon^{-3})$ with boundary corrections. The exponent $-4$ does not carry the dimension.

## Formal statement

The setting is a partial differential equation whose solution admits a probabilistic representation, and a network or a Monte Carlo method that approximates the solution through that representation. The first result is the nonlinear Feynman–Kac representation of [[han2018solving]], which relates the solution of a semilinear parabolic equation to a backward stochastic differential equation along the paths of an associated diffusion:

![[A semilinear parabolic PDE has a backward stochastic differential representation]]

The regularity under which the representation holds is the source's "suitable regularity assumptions", which it does not spell out:

![[Suitable regularity assumptions on the coefficients of a semilinear parabolic PDE and its backward stochastic differential representation]]

The second result is the linear Feynman–Kac representation of [[billaudfriess2019stochastic]], which writes the solution of a linear elliptic equation with Dirichlet data as an expectation over the paths of a diffusion at its exit time:

![[A Feynman-Kac representation writes the solution of an elliptic PDE as an expectation over the paths of a diffusion]]

The third result is the error of the Monte Carlo estimate of that expectation, and the cost of one pointwise evaluation:

![[The Monte Carlo error of a Feynman-Kac expectation falls with the square root of the number of paths]]

The fourth result is the empirical evidence that the deep BSDE method of [[han2018solving]], which trains networks on the backward stochastic differential equation of the first result, reaches sub-percent relative errors on three equations in one hundred dimensions:

![[The deep BSDE method reaches sub-percent relative errors on three partial differential equations in one hundred dimensions]]

## Evidence and limits

The evidence for the dimension-free behaviour is the empirical result of [[han2018solving]] and the proved rate of [[billaudfriess2019stochastic]], and they rest on different ground. The Monte Carlo rate is proved: the error of the mean of $M$ samples is $O(M^{-1/2})$ whatever the dimension, and the complexity of one pointwise evaluation is $O(\varepsilon^{-4})$ with an exponent that does not carry the dimension ([[The Monte Carlo error of a Feynman-Kac expectation falls with the square root of the number of paths]]). The deep BSDE errors are measured, not proved: the source reports relative errors of $0.46\%$, $0.17\%$ and $0.30\%$ on three equations in one hundred dimensions, each at one point of the solution, in runtimes of minutes to half an hour on a laptop ([[The deep BSDE method reaches sub-percent relative errors on three partial differential equations in one hundred dimensions]]). No theorem says that the network's error falls at the Monte Carlo rate; the source states no rate for the trained network, and its own introduction says that a theoretical framework for the effectiveness of multilayer networks is lacking ([[han2018solving]], Introduction).

The limits are the ones the sources state. The nonlinear representation covers the semilinear parabolic equations of Eq. (1) of [[han2018solving]], and the paper reports that it cannot deal with the quantum many-body problem; the linear representation covers linear elliptic equations with Lipschitz drift and diffusion and Hölder source and potential ([[A Feynman-Kac representation writes the solution of an elliptic PDE as an expectation over the paths of a diffusion]]). That degenerate diffusions and non-smooth terminal conditions fall outside the two classes is read from the hypotheses, not stated by either paper. The regularity assumptions of the nonlinear representation are not spelled out by the source, so the exact class of equations for which it holds is not pinned down ([[Suitable regularity assumptions on the coefficients of a semilinear parabolic PDE and its backward stochastic differential representation]]). The Monte Carlo complexity bound is for one pointwise evaluation; the source's own contribution, a sequential control variates algorithm that improves the estimation error, is not stated on this page ([[billaudfriess2019stochastic]], Section 2.2). The deep BSDE errors are against reference values that are themselves computed by other stochastic methods in two of the three examples, so they are errors against approximations, and the source reports means and standard deviations over five independent runs ([[The deep BSDE method reaches sub-percent relative errors on three partial differential equations in one hundred dimensions]]).

What the dimension-free rate does not say is also worth stating. The source states the complexity of one pointwise evaluation of the Monte Carlo estimate as $O(\varepsilon^{-4})$ and does not state the cost of a single step of its scheme in the dimension. And the network method replaces a grid by training, which is its own optimization problem: the source reports that the relative error falls as the number of hidden layers per sub-network grows (Table 1 of [[han2018solving]]), and the paper states no rate in the dimension or the depth for the trained network.

## Relation to other ideas

- [[Approximation rates]] is the general question this page specializes: how many parameters a network needs for a given accuracy. [[yarotsky2017error]] proves the Sobolev rate $\varepsilon^{-d/s}$ as a worst case over the unit ball of a Sobolev space on the cube (Theorem 1, with a matching lower bound, Theorem 3). [[e2021barron]] proves a rate for two-layer networks whose right-hand side carries no dimension, $\lVert f - f_m\rVert^2 \leq 3\lVert f\rVert^2_{\mathcal{B}}/m$ for $f$ in the Barron space (Theorem 4); the same paper notes that in high dimensions the best error rate one can hope for is the Monte Carlo rate, so the rate alone does not distinguish approximation schemes.
- [[Curse of dimensionality]] is the phenomenon the sources attack. [[han2018solving]] attributes the difficulty of high-dimensional partial differential equations to the curse, reports that practical high-dimensional algorithms are few, and names the Feynman–Kac formula with Monte Carlo methods among the methods that work for linear parabolic equations and the branching diffusion method, which "does not suffer from the curse of dimensionality", among those that work for semilinear equations with polynomial nonlinearity.
- [[Universal approximation theorem]] says that a network can represent the solution at all; this page is about the cost of representing it to a given accuracy in high dimension.
- [[Ito diffusion]] and [[Standard Brownian motion]] are the processes the representation runs on, and [[Ito's formula]] is the tool that proves the representation: applying it to the solution along the paths of the diffusion is the standard route to both the linear and the nonlinear Feynman–Kac formulas.
- [[Backward stochastic differential equation]] is the object the deep BSDE method trains networks on, and the bridge between the parabolic equation and the diffusion of the first formal statement.
- [[Stochastic gradient descent]] is the family of optimizers the deep BSDE method draws on: the source optimizes the parameters with a "stochastic gradient descent-type (SGD) algorithm" and uses the Adam optimizer in its examples, minimizing the expected loss (8), the squared difference between the terminal condition and the output of the stacked network.