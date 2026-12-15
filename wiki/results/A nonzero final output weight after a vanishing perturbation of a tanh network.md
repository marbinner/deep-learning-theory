---
type: result
summary: "For specified groups near a stationary tanh network, perturbations aligned with the fastest growing direction lead to interpolation with an initially silent group's final output weight bounded away from zero."
kind: theorem
rigor: proved
assumes: ["[[A fully connected tanh network with zero output weights]]", "[[Two nonorthogonal examples with opposite labels and an orthogonal test input]]", "[[Groups of tanh units near a stationary start]]", "[[Squared loss]]", "[[Gradient flow (definition)]]", "[[Infinite training time]]"]
models: ["[[Two-layer network]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-15"
about: ["[[Predicting the learned function from early training]]", "[[Two-layer network]]"]
review: draft
---

Consider [[A fully connected tanh network with zero output weights]], [[Two nonorthogonal examples with opposite labels and an orthogonal test input]] and [[Groups of tanh units near a stationary start]]. Use [[Gradient flow (definition)|gradient flow]] on half the mean [[Squared loss|squared error]] and take the [[Infinite training time|infinite-time limit]]. The group dynamics below track common output weights and first two hidden coordinates. The third coordinates can vary inside a group.

Fix any $r\in(0,1)$. There are constants $\kappa>0$ and $0<\beta_0<\beta_{\rm s}<1$ with the following property. For **any finite number of groups** and positive fractions with $r_0$ sufficiently close to $r$, take all remaining means, including $\beta_\star$, distinct and sufficiently close to $\beta_{\rm s}$. Their required proximity may depend on the fractions and the number of groups.

At zero initial half-differences, the linearization of the **group dynamics** has a simple largest eigenvalue $\gamma$ satisfying

$$\max_{j\ne0}\mu_j<\gamma<\mu_0,\qquad \mu_j=1-\beta_j^2.$$

Orient its eigenvector to have positive group-zero output weight. Start along any differentiable curve of allowed initial conditions from this stationary point with strictly positive projection of its tangent onto that vector, in the inner product below. For every sufficiently small positive curve parameter the network converges and interpolates, with

$$a_\star(\infty)<-\kappa.$$

In particular $\kappa$ does not shrink with the number of groups. The permitted size of the perturbation can shrink.

> [!notation]
> - $r$, $\kappa$ — reference fraction of group zero and lower bound on the magnitude of the final starred output weight. The subscript s on $\beta$ marks the reference mean for the other groups.
> - $\gamma$, $\mu_j$ — leading eigenvalue in time $s=t/m$ and activation derivative at stationarity.

## Proof

**Group dynamics.** Use the equations in [[When a hidden weight first affects the output on two examples]]. Write $\xi=w^{(1)}/2$, $\nu=w^{(2)}$ and $\chi=\tanh\xi$. In place of $\xi$ use $\chi$ so that the boundary value $\chi=1$ is regular. Indeed

$$g\pm h=\frac{\chi\pm\tanh\nu}{1\pm\chi\tanh\nu},
\qquad Z=1-g^2-h^2,\quad C=-2gh.$$

Write $E=\sum_j r_j a_jg_j$, $P=\sum_j r_j a_jh_j$ and $\rho=1-P$. The equations in $s$ are

$$a'=-gE+h\rho,\quad
\nu'=a(-CE+Z\rho),\quad
\chi'=\tfrac14(1-\chi^2)a(-ZE+C\rho).$$

At the stationary point $a_j=\nu_j=0,\ \chi_j=\beta_j$. In the order $(a,\nu,\chi)$ the linearization on displacements $(A,V,Q)$ is

$$\mathcal J(A,V,Q)_j=\left(\mu_j V_j-\beta_j\sum_i r_i\beta_i A_i,\ \mu_j A_j,\ 0\right).$$

This operator is symmetric for the inner product that sums the ordinary group inner products with weights $r_j$.

> [!notation]
> - $s$, $\xi$, $\nu$, $\chi$ — rescaled time, half the first coordinate, second coordinate and hyperbolic tangent of the half-coordinate.
> - $g$, $h$, $Z$, $C$ — mean and half-difference of activations and of activation derivatives.
> - $E$, $P$, $\rho$ — mean prediction, half-difference of predictions and half-difference of residuals.
> - $\mathcal J$, $A$, $V$, $Q$ — linearized field and directions in output weights, second coordinates and transformed first coordinates.

**Departure from a stationary point.** We give the argument because we will also vary the stationary point and the fractions. For the time shift at fixed parameters see [[li2021towards]] (Theorem 5.3).

For a simple strictly positive largest eigenvalue $\gamma$, translate the stationary point to zero. Multiply the group coordinates by the square roots of their fractions to use an ordinary Euclidean norm. Change the time variable to $\tau=\gamma s$. Write the field as $Tz+N(z)$, where $T$ is symmetric with simple top eigenvalue one and oriented unit eigenvector $\upsilon$. Locally $N(z)=O(\lVert z\rVert ^2)$ and $\lVert N'(z)\rVert =O(\lVert z\rVert )$. There is a unique incoming solution with

$$z(\tau)=\mathrm{e}^\tau \upsilon+O(\mathrm{e}^{2\tau})\quad(\tau\to-\infty).$$

Indeed for sufficiently negative $\tau_0$ solve on $\tau\le\tau_0$ by

$$z(\tau)=\mathrm{e}^\tau \upsilon+
\int_{-\infty}^{\tau}\exp(T(\tau-v))N(z(v))\,\mathrm{d}v.$$

On the ball $\sup_{\tau\le\tau_0}\mathrm{e}^{-\tau}\lVert z(\tau)\rVert \le 2$ the integral is $O(\mathrm{e}^{2\tau})$ since $\lVert \exp(Tu)\rVert \le\mathrm{e}^u$ for $u\ge0$. Its Lipschitz constant in the weighted norm is $O(\mathrm{e}^{\tau_0})$. Contraction proves existence and uniqueness, since every solution with the stated asymptotic solves the integral equation by variation of constants. The constants can be taken locally uniform under small parameter changes in fixed dimension with positive fractions and a simple top eigenvalue. With continuous orientation of $\upsilon$, the solution is continuous in parameters at every fixed time for which it exists. This follows first by iteration and dominated convergence on the half-line, then by ordinary continuous dependence.

Let an initial displacement be $\delta z_1+o(\delta)$ with $\langle z_1,\upsilon\rangle=c>0$. Shift it to start at $\tau_\delta=\log(c\delta)$. Its solution tends at every fixed time on the incoming orbit to that orbit as $\delta\downarrow0$. To see this, the linear term
$\exp(T(\tau-\tau_\delta))(\delta z_1+o(\delta))$ tends to $\mathrm{e}^\tau \upsilon$ by the spectral gap and is bounded by a constant times $\mathrm{e}^\tau$. The integral now starts at $\tau_\delta$. On a ball of radius larger than twice that constant the same contraction works with $\tau_0$ sufficiently negative. Extend each iterate by zero before its starting time. Each fixed iterate converges pointwise by dominated convergence, and the geometric bound on the iteration error is uniform in small $\delta$. Continue from $\tau_0$ to any fixed later time by continuous dependence. The choice of shift leaves the terminal answer unchanged.

> [!notation]
> - $\tau$, $\tau_0$, $z$, $T$, $N$, $\upsilon$ — rescaled time, early cutoff, displacement in rescaled coordinates, linear part, nonlinear remainder and top unit vector.
> - $\delta$, $z_1$, $c$ — perturbation size, incoming direction and its projection.

**An interpolating reference orbit.** Temporarily use only two groups with fractions $r,1-r$. Set $\beta_0=0$ and the second mean to $1$, for this limiting calculation only. The top eigenvalue is one, simple, with positive equal components in $a_0,\nu_0$ and all others zero. The incoming solution stays at $\chi_0=0$, while the second group stays at $a=\nu=0$, $\chi=1$. In the first group, omitting the subscript,

$$a'=\tanh(\nu)\rho,\qquad \nu'=a(1-\tanh^2(\nu))\rho,\qquad
\rho=1-r a\tanh(\nu).$$

These equations follow on the invariant set just described, which contains the incoming solution by its integral equation. Along the positive branch $a=\sinh\nu$, since $a^2-\sinh^2\nu$ is constant and vanishes at the incoming end. Both increase to the unique positive solution of $r\sinh(\nu)\tanh(\nu)=1$. Indeed the scalar velocity is positive before the root, and uniqueness prevents crossing.

This endpoint is stable in the following sense. Put $\Delta=(-E,\rho)^\top$. Direct differentiation gives

$$\Delta'=-\mathcal M \Delta,\qquad
\mathcal M=\sum_j r_j\left[
\binom{g_j}{h_j}\binom{g_j}{h_j}^{\!\top}
+\tfrac14 a_j^2\binom{Z_j}{C_j}\binom{Z_j}{C_j}^{\!\top}
+a_j^2\binom{C_j}{Z_j}\binom{C_j}{Z_j}^{\!\top}\right].$$

This identity also holds at $\chi=1$ by continuity. At the limit the two readout columns alone span both directions, since they are $(0,\tanh\nu)$ and $(1,0)$. In a neighbourhood the matrix is bounded below by a positive multiple of the identity, and state speed is bounded by a constant times residual norm. Thus the residual norm decays exponentially while there. The remaining travel is at most a fixed constant times the norm at entry. Start sufficiently close to the endpoint, with this travel bound smaller than the distance to the boundary, to ensure the orbit remains there, converges and interpolates.

In particular, incoming solutions for sufficiently close parameters converge and their endpoints vary continuously. Choose a late finite time on the reference orbit, use finite-time dependence, then the uniform exponential tail bound. The same reasoning transfers any strict endpoint inequality to sufficiently small positively aligned starts. For means strictly below one, finite convergence in the original coordinates follows as well. The untransformed $\xi'$ is bounded by a constant times the integrable residual on the tail, and $|\chi|<1$ is preserved at finite times.

> [!notation]
> - $\Delta$, $\mathcal M$ — two residual coordinates and their matrix of decay rates.

**Obtaining a strict sign at the endpoint.** Keep the second mean at one, but choose a sufficiently small fixed $\beta_0>0$. In the first group $a$ is still positive along the incoming orbit. Near the incoming end this follows from the locally uniform leading term and orientation. On a compact middle interval it follows from strict positivity at the reference orbit. The tail stays close to the reference endpoint with positive $a$.

In the second group $\chi=1$ and $\nu=0$ remain fixed. Write its output weight as $-\psi$. Using first-group variables without subscripts,

$$\psi'=E=r a g-(1-r)\psi,\qquad
\xi'=-\tfrac14 aZ \psi'-\tfrac12 a g h\rho.$$

Near the incoming end $\xi>0$, giving $g>0$. There $\psi>0$ by integrating its linear equation from $-\infty$ with positive forcing. Neither variable can reach zero at a finite later time. At $\psi=0,\xi>0$ its derivative is positive. At $\xi=0,\psi>0$ the derivative of $\xi$ is positive since $g=0$ and $Z>0$. Their simultaneous zero set is invariant, so uniqueness excludes a simultaneous first zero.

To exclude vanishing in the limit set $J=aZ/4$ and $\Psi=\xi+J \psi$. On the tail $J$ is bounded below by a positive constant, since at the reference endpoint both factors are positive. Now

$$\Psi'=-a g h\rho/2+J' \psi.$$

Here $0<g\le\xi$ by the unit Lipschitz constant of the activation and $g(0,\nu)=0$. Also $|J'|$ is bounded by a constant times residual norm. Hence $|\Psi'|/\Psi$ is bounded by a constant times that integrable norm. The limit of $\Psi$ is positive. At interpolation $r a g=(1-r)\psi$, so $\psi(\infty)>0$.

**Returning to finite weights and splitting groups.** By continuity choose $\beta_{\rm s}<1$ sufficiently close to one and choose $\kappa>0$ such that the second group's trained weight is below $-3\kappa$, also for first fractions sufficiently close to $r$. Choose the means so that the top eigenvalue is above $1-\beta_{\rm s}^2$ by continuity from the reference pair.

Split the second group in any fixed positive proportions, provisionally all at the same mean. The subspace with identical states in these groups has exactly the two-group dynamics. On differences of weighted mean zero among them the linearization has eigenvalues $0,\pm(1-\beta_{\rm s}^2)$. Thus the top eigenvalue is still simple, the incoming solution stays in the identical subspace and the endpoint has the same strict sign and full residual rank. With the split fixed, perturb the means to distinct nearby values. Simplicity and the lower spectral inequality persist. The upper inequality follows from the quadratic form of $\mathcal J$. Its off-diagonal terms give at most $\mu_0$ times squared norm, with equality only for equal $A_0,V_0$ and all other components zero. The subtraction of $(\sum_j r_j\beta_j A_j)^2$ rules out equality for a nonzero vector.

The incoming endpoint now has $a_\star<-2\kappa$ by continuity. The time shift and tail bound give the asserted inequality for actual small perturbations. ∎

> [!notation]
> - $\psi$, $J$, $\Psi$ — negative second output weight in the limiting two-group system, coefficient in the first hidden equation and positive combination used on its tail.

## Remarks

The leading direction here is for units that agree on both training coordinates inside each group. Splitting the first group into units allowed to start differently in those coordinates would give additional directions. The positivity test for the perturbation cannot be dropped simply because an initial residual derivative is nonzero.
