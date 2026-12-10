---
type: framework
summary: "The geometry in which mean-field training is a gradient flow: distributions of parameters, the Wasserstein distance between them, and flows that descend a functional of a distribution."
home: "[[Frameworks]]"
prerequisites: []
review: draft
---

> [!claim]
> A training dynamics that tracks the distribution of a wide model's parameters is a gradient flow of a functional of that distribution in the geometry of the Wasserstein distance, so the tools of optimal transport — couplings, the continuity equation, steepest descent in $W_2$ — decide what the dynamics does.

**Optimal transport and Wasserstein gradient flows** is the geometry of probability distributions that a learning dynamics can be read in. Its statements are not bounds on a single run but descriptions of a limit: as the width of a model grows, the empirical distribution of its parameters follows a curve of distributions, and that curve is a Wasserstein gradient flow — a steepest descent of a functional of a distribution, where the distance a curve of distributions covers is measured by the Wasserstein distance. The framework turns a question about a non-convex function of many parameters into a question about a convex-or-not functional of one distribution, at the price of a limit that has to be taken and a geometry that has to be understood.

## The idea

A wide model with $m$ units depends on its parameters $\theta_1,\dots,\theta_m$ mostly through their empirical distribution

$$\hat\rho_m=\frac{1}{m}\sum_{j=1}^{m}\delta_{\theta_j} ,$$

the distribution that puts mass $1/m$ at each parameter ([[Mean-field limit (definition)]]). The mean-field limit replaces the $m$ parameters by one distribution $\rho$ and the objective $F_m$ of the parameters by a functional $F$ of the distribution. The dynamics of the parameters then has a limit that is a curve $(\rho_t)$ of distributions, and the question is what kind of curve.

The answer is a gradient flow, but not in the geometry of the parameters. The space of distributions is not a vector space, and its natural distance is the Wasserstein distance: the cheapest cost of moving the mass of one distribution onto another, where moving a unit of mass costs the distance it moves. This is the distance the geometry of the flows uses:

![[Wasserstein distance]]

In this geometry, a curve of distributions is a Wasserstein gradient flow when it moves by the continuity equation with a velocity that is a minimal-norm subgradient of the differential of $F$:

![[Wasserstein gradient flow]]

The continuity equation says that mass is conserved and moves with velocity $v_t$; the choice of $v_t$ as a subgradient of $F'$ makes the flow descend $F$ as fast as the geometry of $W_2$ allows. For the two-layer distributional dynamics of [[mei2018mean]], a small step of size $\xi(t)\tau$ approximately minimizes $R(\rho)+\frac{1}{2\xi(t)\tau}W_2(\rho,\rho_t)^2$ over distributions $\rho$ ([[mei2018mean]], Eq. (10)): the flow trades a decrease of the functional against a small move in the geometry of $W_2$.

The curve of distributions is not postulated. It is the limit of the empirical distributions of the parameters when they follow their own gradient flow: a particle gradient flow of $m$ interacting particles, whose empirical distribution is itself a Wasserstein gradient flow of the same functional ([[chizat2018global]], Proposition B.1), and which converges to the Wasserstein gradient flow of the limit as $m\to\infty$:

![[Particle gradient flow]]

The many-particle limit is the statement that the two flows converge to each other:

![[The many-particle limit is a Wasserstein gradient flow]]

The framework has three moves. First, replace the parameters by their distribution and the objective by a functional of it. Second, read the training dynamics as a curve of distributions and identify its geometry: the Wasserstein distance, in which the curve is a gradient flow. Third, use the geometry: a gradient flow descends its functional, its stationary points are characterized by the differential of the functional, and its long-time behaviour can be studied with the tools of optimal transport.

## A worked example

The source works a case in which the objective is a signal reconstruction problem: sparse deconvolution on the $d$-torus ([[chizat2018global]], Section 4.1). The signal to recover is $g$, observed through a known filter impulse response $\psi$; the loss is half the squared error between the signal and the reconstruction, divided by a parameter that grows with the noise level, and the regularizer is $V(w,\theta)=|w|$, which penalizes the total mass of the reconstruction. A particle is a pair $(w,\theta)$ of a weight and a position, and the feature map is $\Phi(w,\theta):x\mapsto w\,\psi(x-\theta)$: a weighted copy of the filter centred at $\theta$. The objective sought after is a signed measure on the torus, obtained from a probability measure on $\mathbb{R}\times\mathbb{T}^d$ that carries the weight and the position of every particle.

> [!notation]
> - $\psi$ — the impulse response of the filter through which the signal is observed.
> - $V$ — the regularizer of the lifted problem, evaluated at the parameter $\theta$; the lifting replaces the source's original regularizer by $V$.
> - $\mathbb{T}^d$ — the $d$-torus, the space on which the signal lives; the source writes it as `\Theta`.
> - $g$ — the signal to recover on the torus; a measure reconstructs it by its convolution with the filter.

The Wasserstein gradient flow of $F$ moves the particles — the weighted filter centres — toward a reconstruction of $g$. The source proves that if the projection of the flow converges weakly, the weak limit is a global minimizer of the deconvolution problem, when the filter is $\min\{2,d\}$ times continuously differentiable and the support of the initialization contains $\{0\}\times\Theta$ ([[chizat2018global]], Proposition 4.1).

The same analysis covers a one-hidden-layer neural network ([[chizat2018global]], Section 4.2). With a sigmoid activation the feature map is positively 1-homogeneous in the weight; if the Wasserstein gradient flow converges, its limit is a global minimizer of the risk when the initialization is supported on $\{0\}\times\Theta$ and the boundary condition of Assumption 3.4-(iii)-(a) holds (Proposition 4.2), and Theorem 3.5 gives the same conclusion when the support of the initialization separates the two ends of an interval in the weight coordinate. With a ReLU activation the activation is positively 1-homogeneous, which makes the feature map 2-homogeneous, but the differential of the feature map has discontinuities; after a differentiable reparameterization of the same class of functions, if the flow converges its limit is a global minimizer when the support of the initialization is a sphere $r_{0}\mathbb{S}^{d-1}$ on both copies of $\mathbb{R}^d$ and the Sard-type regularity of Assumption 3.2-(4) holds (Proposition 4.3), and Theorem 3.3 gives the same conclusion when the support of the initialization separates two spheres:

![[A separating particle gradient flow converges to a global minimizer]]

The example shows the three moves: the parameters become a distribution of weighted filters, the training becomes a Wasserstein gradient flow of a functional of that distribution, and the geometry plus a separation condition on the initialization give global optimality of the limit. The source observes on several synthetic problems that the flow finds global minimizers with a slight over-parameterization $m>m_0$ within optimization error, where the convex approach on a fixed grid needs exponentially many particles (Section 4.3).

## What it has explained

- **Why the mean-field limit is a gradient flow.** The limit of the empirical distributions of a particle gradient flow is a Wasserstein gradient flow of the limit functional ([[chizat2018global]], Theorem 2.6), so the non-convex dynamics of the parameters inherits the structure of a descent in a fixed geometry. This is the statement the [[Mean-field limit]] page builds on.

- **What the flow can and cannot reach.** A Wasserstein gradient flow descends $F$, and its stationary points are those where $0$ belongs to the subdifferential of $F'$ almost everywhere on the support. Stationary points need not be global minimizers, even when $R$ is convex ([[chizat2018global]], Section 3.1); but a flow whose support separates two spheres and that converges does reach a global minimizer of a 2-homogeneous objective ([[chizat2018global]], Theorem 3.3). The source states why: the separation property of the support is preserved throughout the dynamic and, combined with homogeneity, allows the flow to escape from neighborhoods of non-optimal points ([[chizat2018global]], Section 3.1).

- **Why wide networks train to global optima in these settings.** The particle-complexity comparison of the source (Section 4.3) observes on several synthetic problems that the flow finds global minimizers with a slight over-parameterization $m > m_0$ within optimization error, where a convex approach on a fixed grid needs exponentially many. The flow is not a convex method; the source attributes its global convergence to the homogeneity of the objective and to the separation of the support of the initialization (Section 3.1).

- **The risk is convex in the distribution, in the two-layer case.** For a two-layer network the mean-field risk is convex in the distribution of neurons ([[The mean-field risk is convex in the distribution of neurons]]), so the flow of the [[Mean-field limit]] page descends a convex functional; the source views its distributional dynamics as a gradient flow of the risk $R(\rho)$ in the Wasserstein space ([[mei2018mean]], Section 1.1), and the Wasserstein geometry is what makes "gradient flow of a convex functional" a statement about a non-linear PDE in that view.

## Relation to other ideas

The framework is the geometry behind the [[Mean-field limit]]: that page is the two-layer network seen through it, and this page is the geometry itself. The two pages complement each other: the mean-field limit says what the limit of a two-layer network is, and optimal transport says what kind of curve that limit is.

The particle gradient flow is the bridge between the two worlds: gradient descent on the parameters of $m$ particles is a gradient flow in the ordinary sense ([[Gradient flow (definition)]]), and its empirical distribution is a Wasserstein gradient flow. The many-particle limit is the statement that the two flows converge to each other as $m\to\infty$.

The informal step of the two-layer dynamics, each step approximately minimizing $R(\rho)+\frac{1}{2\xi(t)\tau}W_2(\rho,\rho_t)^2$, is the JKO scheme of the gradient-flow literature, which the source uses to build its distributional dynamics ([[mei2018mean]], Section 10.2): a discrete descent that trades a decrease of the functional against a small move in the Wasserstein geometry.

## Where it stops working

- **The limit is a limit.** The statements are about $m\to\infty$ and about flows that converge. A finite network is not a Wasserstein gradient flow, and the theorems do not say how fast the finite dynamics approaches the limit; the source describes its convergence results as non-quantitative ([[chizat2018global]], Section 4.3).

- **Convergence of the flow is assumed, not proved.** The global-minimizer theorems assume that the flow converges ([[chizat2018global]], Theorems 3.3 and 3.5); they give no rate and no proof of convergence itself. Whether a given initialization converges is a separate question, and the source answers it only through separation conditions on the support.

- **The geometry is $W_2$, and the functional must fit it.** The flow is a gradient flow in the Wasserstein geometry; a dynamics that does not conserve mass, or that moves in a different geometry, is outside the framework. The source's functional is continuous for the Wasserstein metric under Assumptions 2.1 (Lemma A.1), which the source notes is "rather rare in the study of Wasserstein gradient flows" ([[chizat2018global]], Appendix A.1).

- **Two layers, or a different limit for depth.** The Wasserstein gradient flow is a description of a single hidden layer's distribution of neurons. For a multilayer network the mean-field limit is a system of ODEs, not a Wasserstein gradient flow ([[Mean-field limit]], "Where it stops working"); the optimal-transport geometry does not extend to it in the same form.

- **ReLU needs a reparameterization.** The differential of the ReLU feature map has discontinuities, which prevents the gradient flow from being defined even at finite width; the source works with a differentiable reparameterization of the same class of functions instead ([[chizat2018global]], Appendix D.4 and Proposition 4.3).

- **It is not a finite-time guarantee.** The framework describes the limit of the dynamics. It does not say that a finite network trained for a finite time reaches a global minimum; it says what the limit of that training is, and under conditions what that limit is.
