---
type: result
summary: Under a strict angular condition on the growth equations, small centered deformations and unequal labels preserve prediction of each neuron, vertex and scaled loss crossing.
rigor: proved
kind: theorem
assumes: ["[[Centered tetrahedral inputs with positive labels]]", "[[Fixed finite width]]", "[[Initialization at a vanishing scale]]", "[[Two-layer network with an output scale]]", "[[Squared loss]]", "[[Gradient flow (definition)]]"]
quantity: ["[[Residual growth on a deformed tetrahedron]]"]
uses: ["[[Residual growth on a deformed tetrahedron]]", "[[The first loss plateau on a centered tetrahedron depends on the labels and the winning vertex]]", "[[A weight balance bound survives centered deformations of the tetrahedron]]", "[[After two or more neurons grow on the tetrahedron the uncovered labels determine the loss]]", "[[Successive residuals predict all four loss drops on the tetrahedron]]"]
architectures: ["[[Multilayer perceptron]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-14"
about: ["[[Neuron alignment and condensation]]"]
review: draft
---

Use [[Centered tetrahedral inputs with positive labels|four centered inputs with positive labels]]. Train both layers at fixed finite width by [[Gradient flow (definition)|gradient flow]] from $\varepsilon\xi_j$ with fixed $\xi_j$ and $\varepsilon\to0$. There are no biases. Use

$$f(x)=\sum_j a_j\varphi(w_j^\top x),\qquad \varphi(z)=z^2\tanh z,\qquad
r_i=y_i-f(x_i),\qquad\mathcal L=\frac18\sum_i r_i^2.$$

Take width $m\ge4$. Fix a margin $\gamma>0$. For all sufficiently small centered perturbations of the [[Tetrahedral inputs with unit labels|regular inputs and unit labels]], run the [[Residual growth on a deformed tetrahedron|residual growth calculation]]. At every finite divergence assume a unique first diverging trajectory at that stage. Require its direction to converge, after orientation, to a critical point $U=(\alpha,v)$ of the current potential $G$ on the unit sphere with

- $\alpha>0$ and $G(U)\ge\gamma$,
- one projection $v^\top x_i\ge\gamma$ at an uncovered vertex and the other three at most $-\gamma$,
- all eigenvalues of the Hessian on the sphere at most $-\gamma$.

These hypotheses concern only the equations started from the unscaled weights. Then on the clock $\tau=\varepsilon^2t$, uniformly on compact intervals strictly between the predicted arrivals, $r\to r^{[h]}$ and $\mathcal L\to D_h$ after $h$ arrivals. Before the first use $h=0$. If there is no next finite arrival this holds on every remaining compact interval away from the last arrival.

For each finite arrival $T_h$ choose any fixed $D_h<\Delta_h<D_{h-1}$. For small enough $\varepsilon$ the first time $t_h$ with $\mathcal L(t_h)=\Delta_h$ exists and

$$\varepsilon^2t_h\to T_h.$$

At each crossing, exclude the neurons chosen at earlier crossings. Among the rest choose the largest Euclidean norm of the four individual predictions and the vertex of its largest signed prediction. For all sufficiently small $\varepsilon$ these choices give the predicted neuron and vertex at every finite arrival.

> [!notation]
> - $\varepsilon$ — the positive scale multiplying the starting parameters.
> - $\xi_j$ — fixed starting vector of neuron $j$ before scaling.
> - $a_j$ — output weight of neuron $j$, with $a$ for a single neuron.
> - $r$ — actual label residual vector along the full flow.
> - $z$ — activation argument or projection on the assigned vertex.
> - $\gamma$ — common lower margin for the growth directions.
> - $G$, $q$ — residual potential and rescaled neuron in the leading equation.
> - $\tau$, $T_h$ — scaled time and predicted time of arrival $h$.
> - $h$, $D_h$ — number of arrivals and corresponding limiting loss.
> - $\alpha$, $v$ — output and input coordinates of the limiting direction.
> - $U$ — unit direction, at the limit or during growth.
> - $\Delta_h$ — fixed crossing level for arrival $h$.

## Proof

**Uniform choices.** The [[The first loss plateau on a centered tetrahedron depends on the labels and the winning vertex|one-neuron floor]] is continuous in the labels near one for every possible first vertex. For at least two covered vertices use the floor $\sum_{i\in\mathcal U}y_i^2/8$, where $\mathcal U$ is the set of uncovered vertices. At unit labels the five levels are $1/2,49/122,1/4,1/8,0$. Thus all gaps between consecutive cardinalities stay uniformly positive near one, whichever vertices are used.

At a stipulated critical point $\alpha=1/2$ by homogeneity. Indeed the multiplier for the unit norm constraint is $4G$ and the output coordinate times its derivative gives $G$. Each such point has a small closed spherical ball where the signs persist, the output coordinate exceeds half the input norm and the radial coefficient $4G$ is bounded below. The spherical gradient points strictly inward on the boundary by the Hessian bound. The radii and positive margins can be taken uniform by compactness and bounded third derivatives near the regular data. The conclusions persist for small uniform errors in the field.

**Induction.** Follow the [[Successive residuals predict all four loss drops on the tetrahedron|regular tetrahedron induction]] with two modifications. Use the [[A weight balance bound survives centered deformations of the tetrahedron|corrected balance function]] and compare with every possible floor after deleting a neuron. Call previously selected neurons active and assign them their predicted vertices. Reversing both weights of a neuron commutes with the flow, so orient each active one to have $a>0$.

On compact intervals between arrivals we prove the residual limit and the following stronger assertions.

1. Inactive neurons divided by $\varepsilon$ converge to the surviving trajectories. Also $\varepsilon\lVert\theta\rVert=o(1)$ and the negative residual part has norm $O(\varepsilon^4)$.
2. Active neurons have assigned predictions bounded below by a positive constant, off-vertex projections at most $O(\varepsilon^3)$, $a>\lVert w\rVert/2$ and $J\ge-o(1)$ for their respective balance functions.

Dissipation bounds travel by the square root of the elapsed time times the square root of loss decrease. In particular the flow exists at all finite times. For a neuron $\varepsilon q$ on a bounded rescaled ball, Taylor expansion of $\varphi$ gives

$$\frac{\mathrm d q}{\mathrm d\tau}=\nabla G_r(q)+O(\varepsilon^2).$$

Before the first divergence, predictions on such balls are $O(\varepsilon^4)$ in total. Grönwall's inequality on a ball strictly containing the limiting trajectories gives both assertions there, including when no divergence occurs.

**A stopped interval.** Suppose $T_h$ is finite. Start just before it at a fixed scaled time $\tau_0$ when the next trajectory has large norm $N$ and direction inside the chosen ball. Count it as active from now on. Fix an endpoint after $T_h$ and strictly before the next arrival, or any finite later endpoint if there is no next arrival. All other survivors have bounded limiting trajectories through the switch by uniqueness. Take a common rescaled bound $Q$ strictly larger than their norms through the endpoint, with spare margin as $\tau_0$ approaches $T_h$.

Stop at a first failure of the following conditions.

- The remaining survivors have norm at most $Q\varepsilon$.
- All active neurons meet the projection, size and output ratio bounds of the balance lemma. Take its lower size constant small and its off-vertex constant larger than the initial bound in units of $\varepsilon^3$ plus $C_0+1$ from that lemma.
- Until the new neuron's physical norm reaches a small fixed $\rho$, its direction remains inside the spherical ball.

All conditions start strictly for small $\varepsilon$. On the stopped interval the balance lemma already gives negative residual part $O(\varepsilon^4)$. Travel gives $\lVert\theta\rVert=O(1/\varepsilon)$. Each positive off-vertex prediction therefore contributes at most $O(\varepsilon^8)$.

**Growth.** Write the new physical neuron as $uU$. While $u\le\rho$, deleting it and the survivors changes predictions by $O(u^4+\varepsilon^4)$. The remaining loss is at least $D_{h-1}-o(1)$. For zero old neurons this is immediate, for one use the one-neuron floor, and for more sum the squared errors on uncovered vertices, where predictions are at most $o(1)$. By monotonicity the same loss is at most $D_{h-1}+O(u^4)+o(1)$. Thus the actual residual is uniformly close to $r^{[h-1]}$ for small $\rho$ followed by small $\varepsilon$. For one neuron use the minimizing sequence assertion, and for more the uncovered errors already account for the floor. The bounds needed here are uniform in nearby data by the compactness in the one-neuron proof and the fixed number of active neurons.

The old assigned predictions stay bounded below. Otherwise one could delete an old neuron with vanishing contribution and violate the gap to the next higher floor for small $\rho$. Indeed if its assigned prediction tends to zero then all its predictions do, since the negative magnitudes are at most its assigned projection plus $O(\varepsilon^3)$ by centering. Apply $\varphi(2z)\le8\varphi(z)$ or the parameter norm bound as in the one-neuron proof.

For $G=G_{r^{[h-1]}}$ we have

$$\frac{\mathrm d}{\mathrm dt}(uU)=u^3(\nabla G(U)+E),$$

where $E$ is bounded by a constant times the residual discrepancy plus $O(u^2)$. Tangential and radial projection give strict inward flow on the boundary and $\dot u\ge\kappa u^3$ with uniform $\kappa>0$. Fix $\rho$ small enough for all these arguments. Now shrink the data neighborhood further so that **any two floors with equal cardinality differ by less than $\kappa\rho^4/16$**. This is possible by continuity. All smallness requirements on $\varepsilon$ may subsequently depend on the particular data and trajectories.

From initial size at least $\varepsilon N/2$ the scaled duration up to exit or stop is at most $2/(\kappa N^2)$. Choose $\tau_0$ late enough that this fits before the endpoint and no survivor can reach its bound during growth, since rescaled velocities on the stopped ball are bounded by bounded loss.

Even if stopped early, $\varepsilon\sup_t\lVert\theta\rVert=o(1)$ during growth. Until any smaller fixed size $\zeta<\rho$, the floor estimate bounds dissipated energy by $O(\zeta^4)+o(1)$, so scaled travel is $O(\zeta^2)+o(1)$. From size $\zeta$ to $\rho$ physical duration is bounded by $1/(2\kappa \zeta^2)$. Send $\varepsilon$ to zero and then $\zeta$ to zero.

The balance lemma now keeps the projection bound strict and $J\ge-o(1)$ since the new physical neuron starts at size $O(\varepsilon)$ for fixed $\tau_0$. For an old neuron equality $a=\lVert w\rVert/2$ would force both weights to vanish by $J\le a^2-\lVert w\rVert^2/3$, contradicting its assigned prediction bound. That prediction and $a=O(1/\varepsilon)$ imply $z\ge c\varepsilon^{1/3}$ with $c>0$, keeping the size and assigned sign bounds strict. The new neuron stays within its bounds by the ball and growth. Thus exit at $\rho$ occurs without a stop.

**Switch time and deletion margin.** The scaled exit time tends to $T_h$. An earlier limit contradicts convergence on compact intervals before $T_h$. For the upper bound, restart the radial estimate arbitrarily close to $T_h$ from arbitrarily large limiting rescaled norm. Survivors converge at exit to the retained states by their bounded rescaled velocities. The loss decrease since $\tau_0$ is at least

$$\int\dot u^2\,\mathrm dt\ge\frac{\kappa}{4}(\rho^4-u_{\mathrm{start}}^4).$$

Consequently the exit loss is below $D_{h-1}$ by at least $\kappa\rho^4/8$ for small $\varepsilon$. By the choice of neighborhood it lies strictly below every floor obtained by deleting any one of the $h$ neurons, with a fixed margin. Thus all assigned predictions stay bounded below after exit, by the deletion argument above.

**Relaxation after exit.** For $h=1$ apply the one-neuron lemma. For $h\ge2$ we detail the changes to the [[After two or more neurons grow on the tetrahedron the uncovered labels determine the loss|several-neuron proof]]. If the stopped scaled duration after exit is bounded below, take times at scaled distance $o(1)$ after exit with $(1+\lVert\theta\rVert)\lVert\dot\theta\rVert=o(1)$ by the integral argument in the one-neuron proof. Renumber the assigned neurons by their vertices. Centering and rank give, as in that proof,

$$r_j=r_i\frac{\varphi'(|w_j^\top x_i|)}{\varphi'(z_j)}+o(1)\qquad(i\ne j).$$

Indeed $a_j\varphi'(z_j)$ is bounded below by the assigned prediction for bounded $z_j$ up to a fixed positive factor, and by $a_j\ge\lVert w_j\rVert/2$ for large $z_j$.

Suppose the largest covered residual $r_j$ stays positive bounded away from zero along a subsequence. For another covered vertex the derivative ratio must be at least $1-o(1)$. This requires magnitude at least $(1-o(1))z_j$, since $\varphi'$ is strictly increasing on the positive axis and a fixed fractional reduction decreases it by a uniform factor. Indeed $\varphi''(z)=2\tanh z+2z(2-z\tanh z)/\cosh^2 z>0$ there by $\sinh z\cosh z>z^2$, and the derivative ratios at zero and infinity tend to the squared fraction and the fraction respectively. Every other magnitude must also be at least a fixed fraction of $z_j$ by bounded residuals. This contradicts centering, since their sum off the assigned vertex is at most $z_j+O(\varepsilon^3)$ and $z_j\ge c\varepsilon^{1/3}$.

Thus all covered errors vanish, using the negative-part bound. Also $\sum_i r_i f(x_i)=4\sum_j a_j\dot a_j=o(1)$. On uncovered vertices $f(x_i)\le o(1)$ and $r_i\ge y_i-o(1)$. Hence every uncovered prediction vanishes. This gives the prescribed floor, and monotonicity and the uncovered lower bounds give uniform residual convergence at positive scaled distance from exit. As in the one-neuron proof, dissipation gives $\varepsilon\sup_t\lVert\theta\rVert=o(1)$ including for intervals of vanishing scaled duration.

**Continuation and observation.** Up to any stop the balance lemma from $\tau_0$ therefore gives strict projection slack and $J\ge-o(1)$. The assigned prediction bounds exclude the other active boundaries as during growth. The residual discrepancy from $r^{[h]}$ after exit has vanishing integral in scaled time, by boundedness near exit and uniform convergence away from it. Grönwall's inequality on the stopped ball from the convergent exit states gives uniform convergence of survivors up to the stop, including the vanishing time shift. This excludes reaching $Q$ and proves the induction.

Loss monotonicity and the two neighboring limits squeeze the first crossing to the predicted time. During growth the new contribution cannot vanish at a crossing, since deleting it would give the preceding floor up to $o(1)$. Its peak is fixed by the spherical ball. After exit its assigned prediction is bounded below and positive off-vertex predictions vanish. All other unselected neurons contribute $O(\varepsilon^4)$. This proves the successive choices by induction. ∎

> [!notation]
> - $\mathcal U$ — indices of the uncovered vertices.
> - $J$ — balance function of an assigned neuron.
> - $\tau_0$, $N$ — comparison time before divergence and limiting rescaled norm there.
> - $Q$ — bound for rescaled surviving neurons.
> - $C_0$ — projection error constant of the balance lemma.
> - $\rho$, $\zeta$ — exit norm and smaller intermediate norm.
> - $u$, $E$ — physical neuron norm and normalized velocity error.
> - $\kappa$, $c$ — positive constants in the growth and projection bounds.

## Remarks

The [[Growth order near the regular tetrahedron is stable under perturbations of the inputs labels and starting weights|local stability argument]] verifies the direction conditions around regular starts with four separated arrivals. This proof gives no numerical radius and does not establish that generic starts meet the direction conditions. The [[Predicting neuron order after deforming the tetrahedron and changing its labels|finite-scale test]] includes a failure of the neuron readout despite close times. Translating the inputs can break centering and is outside this result.
