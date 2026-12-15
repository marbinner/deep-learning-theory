---
type: result
summary: "A dense tanh network with bounded initial hidden vectors can match linearly many output derivatives on every input yet give a fixed prediction gap after fitting just two examples."
kind: theorem
rigor: proved
assumes: ["[[A fully connected tanh network with zero output weights]]", "[[Two nonorthogonal examples with opposite labels and an orthogonal test input]]", "[[Groups of tanh units near a stationary start]]", "[[Squared loss]]", "[[Gradient flow (definition)]]", "[[Infinite training time]]"]
models: ["[[Two-layer network]]"]
quantity: ["[[Derivative order for predicting an unseen output]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-15"
about: ["[[Predicting the learned function from early training]]", "[[Two-layer network]]"]
review: draft
---

Train [[A fully connected tanh network with zero output weights]] on [[Two nonorthogonal examples with opposite labels and an orthogonal test input]] by [[Gradient flow (definition)|gradient flow]] on half the mean [[Squared loss|squared error]]. The inputs are $(1/2,\pm1,0)$, the labels are $\pm1$ and the test input is $e_3$.

Fix $0<\alpha<1$. There are constants $M<\infty$ and $\varepsilon_0>0$ independent of width such that for every sufficiently large $m$, with $k=\lfloor\alpha m\rfloor$, there are two starts with all of the following properties.

- All initial hidden vectors have norm at most $M$ and can be taken pairwise distinct within each network. All parameters are trainable.
- The output functions and their initial time derivatives through order $2k+1$ agree exactly on **every** input.
- The training predictions are identical between runs for all time, and the direction of the training residual changes during training.
- Both parameter trajectories converge and interpolate. At [[Infinite training time|infinite time]] the predictions on the fixed test input differ by more than $\varepsilon_0$.

Consequently the [[Derivative order for predicting an unseen output]] among these bounded, convergent and interpolating starts is at least

$$\boxed{\quad 2\lfloor\alpha m\rfloor+2 \quad}$$

for every $0<\varepsilon\le\varepsilon_0$. For a specific subclass given by [[Groups of tanh units near a stationary start]] this order is **exact**. The subclass, including its radius, may depend on width. The constant $M$ and the tolerance bound may depend on $\alpha$.

> [!notation]
> - $\alpha$, $M$, $\varepsilon_0$, $\varepsilon$ — fraction specifying the number of adjustable groups, bound on initial norms, fixed separation and tolerance.

## Proof

**Choice of groups.** Use $k$ singleton groups indexed by $1,\ldots,k$. Split the remaining units as evenly as possible between group $0$ and group $\star$. Both fractions $r_0,r_\star$ tend to $r=(1-\alpha)/2>0$. Apply [[A nonzero final output weight after a vanishing perturbation of a tanh network]] with this $r$. Fix the means as there, in a common closed subinterval of $(0,1)$, with $\beta_0$ strictly below all the others. Choose the radius small enough for [[Cancelling successive changes of residual direction in a tanh network]]. It can also be taken small enough to keep all activations at the start in a common closed subinterval of $(0,1)$. The inverse formulas in the group assumption and the unit bound on third coordinates give one width-independent norm bound.

Use the cancelling curve $\omega_0=\delta$, $\omega_1(\delta),\ldots,\omega_k(\delta)$, $\omega_\star=0$. We must check that the very cancellations delaying the change of residual direction do not remove the fastest growing direction.

**Projection onto the growing direction.** Use $\mu_j=1-\beta_j^2$, $z_j=\mu_j^2$, and the top eigenvalue $\gamma$ in the result on a vanishing perturbation. In its coordinates the tangent of the start has only second-coordinate components

$$\left.\frac{\mathrm{d}\nu_j}{\mathrm{d}\delta}\right|_0
=\frac{\omega_j'(0)}{\mu_j}.$$

Indeed the first coordinate is even in the half-difference. For the oriented eigenvector write $A_j,V_j$ for the output and second-coordinate components and put $\Lambda=\sum_j r_j\beta_j A_j$. The linearized equations give

$$(z_j-\gamma^2)A_j=\gamma\beta_j \Lambda,\qquad
V_j=\frac{\mu_j\beta_j \Lambda}{z_j-\gamma^2}.$$

Since $A_0>0$ and $z_0>\gamma^2$, we have $\Lambda>0$. The weighted inner product of the tangent with the eigenvector is therefore

$$\Lambda\sum_{j=0}^k \frac{c_j}{z_j-\gamma^2},
\qquad c_j=r_j\beta_j\omega_j'(0).$$

The starred term is zero. By the cancellation equations $c_0=r_0\beta_0>0$ and the $c_j$ annihilate all polynomials of degree below $k$ evaluated at the $z_j$. For $v=\gamma^2$ one has

$$\sum_{j=0}^k \frac{c_j}{z_j-v}
=\frac{c_0}{z_0-v}\prod_{j=1}^k\frac{z_0-z_j}{v-z_j}>0.$$

Indeed subtract from $1/(z-v)$ the polynomial

$$\frac{1}{z-v}\left(1-\prod_{j=1}^k\frac{z-z_j}{v-z_j}\right)$$

of degree at most $k-1$. Only the term at $z_0$ remains. The sign follows from $z_j<v<z_0$ for $1\le j\le k$.

> [!notation]
> - $r$, $\delta$, $\mu_j$, $z_j$, $\gamma$, $v$ — limiting large-group fraction, perturbation, activation derivative at stationarity, its square, leading growth rate in rescaled time and its square.
> - $\nu_j$, $A_j$, $V_j$, $\Lambda$, $c_j$ — second coordinate, two eigenvector components, weighted activation sum and coefficients from the cancellation equations.

**Separating the test answers.** By the strict projection just proved, for sufficiently small $\delta>0$ the trajectories converge and interpolate, and $a_\star(\infty)<-\kappa$ for a constant $\kappa>0$ independent of $m$. The group equations ignore the third coordinates. Give each starred unit a distinct third coordinate in $[1/2,1]$ in one network and negate these coordinates in the other. Keep all other coordinates the same between networks, with distinct third coordinates in $(-1/2,1/2)$ for the other units.

The training paths on the two inputs coincide exactly. By the cancellation result their residual direction first changes at order $2k+1$. By [[When a hidden weight first affects the output on two examples]], the starred output weight has zero derivatives through that order, including its initial value. Thus on every input the predictors match through that order. Yet on $e_3$ their limiting gap is at least

$$2r_\star |a_\star(\infty)|\tanh(1/2)>r\kappa\tanh(1/2)$$

for all sufficiently large $m$. Take the right-hand side as $\varepsilon_0$. This proves the lower bound even if we require distinct vectors and restrict to interpolating starts. For the chosen grouped class the matching upper bound holds by the recovery part of [[Cancelling successive changes of residual direction in a tanh network]]. ∎

> [!notation]
> - $\kappa$ — uniform lower bound on the magnitude of the starred group's terminal output weight.

## Remarks

This is a worst-case result for exact measurements. The cancellations are tuned and the initial perturbation can be extremely small. Under a joint density for all initial hidden coordinates, the first derivative already identifies the multiset almost surely in this model. The upper bound for the grouped subclass places no upper bound on the order for unrestricted tanh starts.
