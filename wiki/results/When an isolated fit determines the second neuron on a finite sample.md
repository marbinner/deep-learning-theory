---
type: result
summary: If every sufficiently good nearly stationary single neuron gives the same optimal residual, the surviving growth equations predict a separated second arrival.
rigor: proved
kind: theorem
assumes: ["[[A fixed finite sample of real vectors]]", "[[Real-valued labels]]", "[[Fixed finite width]]", "[[Initialization at a vanishing scale]]", "[[Two-layer network with an output scale]]", "[[Squared loss]]", "[[Gradient flow (definition)]]"]
quantity: ["[[Residual growth times on finite samples]]"]
uses: ["[[Residual growth times on finite samples]]", "[[The first neuron to grow on a finite sample is selected by a cubic equation]]"]
architectures: ["[[Multilayer perceptron]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-14"
about: ["[[Neuron alignment and condensation]]"]
review: draft
---

Use [[A fixed finite sample of real vectors|any fixed finite sample]] with [[Real-valued labels|scalar labels]], fixed width and no biases. Train both layers by [[Gradient flow (definition)|gradient flow]] from $\varepsilon\xi_j$ per neuron, with fixed $\xi_j$ and $\varepsilon\to0$. Take either $\varphi(z)=z^3$ or $\varphi(z)=z^2\tanh z$ and

$$f(x)=\sum_j a_j\varphi(w_j^\top x),\qquad
r_i=y_i-f(x_i),\qquad\mathcal L=\frac{1}{2n}\sum_i r_i^2.$$

Assume the [[The first neuron to grow on a finite sample is selected by a cubic equation|first growth theorem]] applies with a unique finite winner and $m\ge2$. For a **single** neuron with physical parameters $\zeta=(a,w)$ let $F(\zeta)$ be its vector of predictions, $\mathcal E(\zeta)=y-F(\zeta)$ and $D(\zeta)=\lVert \mathcal E(\zeta)\rVert^2/(2n)$. Write $D_\star=\inf D$. Suppose the following two properties of this single-neuron problem hold.

1. Every minimizing sequence has the same limiting residual $r^\star$.
2. For every sequence with $D$ bounded strictly below $D(0)$ and $(1+\lVert \zeta\rVert)\lVert\nabla D(\zeta)\rVert\to0$, the loss tends to $D_\star$.

Run the [[Residual growth times on finite samples|second growth calculation]] with this $r^\star$. On every compact scaled interval strictly between the two predicted arrivals, the full residual tends uniformly to $r^\star$ and the other neurons divided by $\varepsilon$ converge to the surviving trajectories. This covers every finite later endpoint if the second arrival is infinite.

For a finite $T_2(r^\star)$ suppose there is a unique second winner. Assume its leading unit direction converges to a critical point of $G_{r^\star}$ on the sphere with positive value and negative definite spherical Hessian. For every sufficiently small fixed prediction threshold $\delta>0$, the first two distinct neurons whose individual root mean square predictions reach $\delta$ are the predicted winners in order for sufficiently small $\varepsilon$. Their scaled crossing times tend to $T_1$ and $T_2(r^\star)$.

> [!notation]
> - $\varepsilon$, $\xi_j$ — initialization scale and fixed unscaled weights of neuron $j$.
> - $\tau$ — time scaled by $\varepsilon^2$.
> - $a_j$, $z$ — output weight and activation argument.
> - $r$ — vector of label residuals.
> - $q$, $G$ — rescaled neuron and its leading growth potential.
> - $\zeta$, $F$, $\mathcal E$ — physical parameters, prediction and residual of one neuron.
> - $D$ — loss of one neuron, with $D_\star$ its infimum.
> - $r^\star$ — limiting single-neuron residual.
> - $\delta$ — fixed individual prediction threshold.
> - $T$ — absolute growth time, indexed by arrival.

## Proof

**The one-neuron stage.** Begin at the first crossing. Its loss has a fixed margin below $D(0)$, its parameters are bounded and the surviving states have the limits in the first theorem. Fix any scaled endpoint strictly before the next divergence. Stop if a surviving rescaled norm reaches $Q$, chosen strictly larger than all the limiting survivor norms up to that endpoint. Until this stop the survivors contribute $O(\varepsilon^4)$ to each prediction. Thus the actual loss differs from $D(\zeta)$ by $O(\varepsilon^4)$ and stays above $D_\star-O(\varepsilon^4)$.

At some elapsed physical times $s\le1/\varepsilon$ we have

$$(1+\lVert\theta\rVert)\lVert\dot\theta\rVert=o(1).$$

Indeed the stopped interval contains that initial segment for small $\varepsilon$, by bounded survivor velocities in scaled time and initial slack. Dissipation gives $1+\lVert\theta\rVert\le C(1+\sqrt s)$. The integral of $(1+\sqrt s)^{-2}$ to $1/\varepsilon$ diverges, so a fixed positive lower bound on the product would violate bounded dissipation.

At the chosen times $\lVert \zeta\rVert=O(\varepsilon^{-1/2})$. The prediction Jacobian of one neuron has norm at most $C(1+\lVert \zeta\rVert)^3$ for either activation by the polynomial bounds on the activation and its derivative. The difference between its true velocity and $-\nabla D$ comes only from survivor predictions. Consequently

$$(1+\lVert \zeta\rVert)\lVert\dot \zeta+\nabla D(\zeta)\rVert
\le C\varepsilon^4(1+\lVert \zeta\rVert)^4=o(1).$$

Property 2 applies because of the first crossing margin. Hence loss tends to $D_\star$ at these times and, by monotonicity and the floor, uniformly thereafter up to the stop. Property 1 gives the residual limit there by the sequential criterion.

The initial segment has vanishing scaled length. Thus the integral in scaled time of the residual discrepancy tends to zero. On the stopped balls each surviving field differs from the prescribed field by at most a constant times this discrepancy plus $O(\varepsilon^2)$. Local Lipschitz continuity and Grönwall's inequality, starting with the converging states and vanishing time offset, exclude hitting $Q$ and give the claimed convergence.

**Second growth.** Write $G=G_{r^\star}$. Choose a small closed spherical ball about the limiting direction where $4G$ has a positive lower bound and the spherical gradient points strictly inward at the boundary. This follows by Taylor expansion and the negative definite Hessian. The margins persist under sufficiently small velocity errors.

Start just before $T_2$ at a fixed scaled comparison time when the second limiting trajectory has large norm $N$ and direction inside the ball. The remaining survivors stay bounded a little beyond $T_2$ in this field. Choose a larger upper bound for their rescaled norms. Write the second physical neuron as $uU$ with unit $U$. Stop if another survivor reaches its bound, $U$ leaves the ball or $u$ reaches a small fixed $\rho$.

Up to that stop deleting the second neuron and remaining survivors changes the prediction by $O(\rho^4+\varepsilon^4)$. Hence the first neuron's loss is at most $D_\star+O(\rho^4)+o(1)$ by monotonicity from the comparison time. Property 1 makes its residual uniformly as close to $r^\star$ as desired by choosing $\rho$ small, then $\varepsilon$ small. The same is true for the full residual. Thus the velocity of the second neuron divided by $u^3$ is uniformly close to $\nabla G(U)$ by Taylor expansion. It stays in the ball and $\dot u\ge\kappa u^3$ for some $\kappa>0$.

From $u\ge\varepsilon N/2$ this takes at most $2/(\kappa N^2)$ scaled time to exit at $\rho$. For large $N$ bounded survivor velocities exclude any other stop. Repeating the comparison arbitrarily close to $T_2$ gives the exit time limit as in the first theorem. The inner product of the second neuron's predictions with $r^\star$, divided by $n$, is $u^4(G(U)+O(u^2))$, so its root mean square prediction at exit is bounded below by a positive constant. This argument for the second exit uses only the limiting residual, data and second winning direction. Its exit size can be fixed independently of the first threshold. Choose the common threshold small enough for both exits. Compact convergence of surviving neurons up to each earlier comparison time and the upper exit bounds prove the crossing and identity conclusions. ∎

> [!notation]
> - $Q$ — stopped upper bound for surviving rescaled norms.
> - $s$, $C$ — elapsed physical time and a positive estimate constant.
> - $N$, $u$, $U$ — limiting comparison norm, actual physical norm and unit direction of the second neuron.
> - $\rho$, $\kappa$ — fixed exit norm and positive radial growth bound.

## Remarks

The two properties are sufficient and can be restrictive. A suboptimal stationary fit below $D(0)$ already violates property 2. The [[The first growth direction can lose the coordinate that decides whether a second neuron grows|orthogonal counterexample]] has just such a fit. The [[Forecasting the first two neurons on random clouds clusters and parity data|numerical test]] approximates a residual by finite training and does not verify these properties.
