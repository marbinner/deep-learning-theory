---
type: result
summary: At fixed width and vanishing initialization, an update after each arrival predicts the neuron, vertex and scaled crossing time at every fixed level between consecutive loss plateaus.
rigor: proved
kind: theorem
assumes: ["[[Tetrahedral inputs with unit labels]]", "[[Fixed finite width]]", "[[Initialization at a vanishing scale]]", "[[Two-layer network with an output scale]]", "[[Squared loss]]", "[[Gradient flow (definition)]]"]
quantity: ["[[Successive growth times on tetrahedral inputs]]"]
uses: ["[[The last two growth equations on the tetrahedron select uncovered vertices]]", "[[Small remaining neurons preserve the signs of the large neurons on the tetrahedron]]", "[[After two or more neurons grow on the tetrahedron the uncovered labels determine the loss]]", "[[The first neuron on the tetrahedron leaves a nonzero residual]]", "[[The residual on the tetrahedron selects one of three new directions]]", "[[The first residual predicts the second loss drop on the tetrahedron]]"]
architectures: ["[[Multilayer perceptron]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-14"
about: ["[[Neuron alignment and condensation]]"]
review: draft
---

The first feature leaves a small error even on its preferred input. After the second feature, a simpler rule takes over. Set the errors on the covered inputs to zero and those on the others to one.

Use the [[Tetrahedral inputs with unit labels|tetrahedron]] and a fixed finite width. Train both layers of the bias-free network by [[Gradient flow (definition)|gradient flow]] from $\varepsilon\xi_j$ per neuron, with $\xi_j$ fixed and $\varepsilon\to0$. Use

$$f(x)=\sum_j a_j\varphi(w_j^\top x),\qquad \varphi(z)=z^2\tanh z,\qquad
r_i=1-f(x_i),\qquad \mathcal L=\frac18\sum_i r_i^2.$$

Take width $m\ge4$. Assume all entries of each $\xi_j$ are nonzero with one strictly smallest magnitude. Run the [[Successive growth times on tetrahedral inputs|successive growth calculation]]. Require a unique winner at each finite arrival. For the second and third winners, when present, require pairwise distinct projections of their rescaled input weights on the still uncovered vertices at the start of their respective intervals.

On the clock $\tau=\varepsilon^2t$, uniformly on compact intervals strictly between arrivals, the residual tends to $r^{[h]}$ after $h$ arrivals. The successive limiting losses are

$$D_0=\frac12,\quad D_1=\frac{49}{122},\quad D_2=\frac14,\quad D_3=\frac18,\quad D_4=0.$$

If the next time is infinite, the current limit holds on every remaining compact interval away from the last arrival. After the fourth it is zero.

For each finite $T_h$ choose **any fixed** $D_h<\Delta_h<D_{h-1}$. For small enough $\varepsilon$ the first training time $t_h$ with $\mathcal L(t_h)=\Delta_h$ exists and

$$\varepsilon^2t_h\to T_h.$$

At that crossing, exclude the neurons selected at earlier crossings. Among the rest choose the largest Euclidean norm of the four individual predictions and take the vertex of its largest signed prediction. For all sufficiently small $\varepsilon$ these choices give the predicted neuron and vertex at every finite arrival.

> [!notation]
> - $\varepsilon$ — the positive scale multiplying the starting parameters.
> - $\xi_j$ — fixed starting vector of neuron $j$ before scaling.
> - $a_j$ — output weight of neuron $j$, with $a$ for a single neuron.
> - $r$ — actual label residual vector, with $r^{[h]}$ the constant vector in the recursion after $h$ arrivals.
> - $z$ — activation argument or projection on the assigned vertex.
> - $\tau$ — training time multiplied by the squared initialization scale.
> - $h$ — number of arrivals, or index of the next arrival in a proof step.
> - $T_h$ — predicted absolute time of arrival $h$, with $T_0=0$.
> - $D_h$ — limiting loss after $h$ arrivals.
> - $\Delta_h$ — chosen fixed loss level for the crossing at arrival $h$.

## Proof

**Induction statement.** Call the neurons already chosen active and assign each its predicted vertex. A simultaneous reversal of both weights of one neuron preserves its predictions and commutes with the flow. Orient active neurons so their output weights are positive. In addition to the residual limit we prove on compact intervals between arrivals that

1. the other neurons divided by $\varepsilon$ converge to the surviving trajectories in the recursion,
2. $\varepsilon\lVert\theta\rVert=o(1)$ and the negative part of $r$ has norm $O(\varepsilon^4)$,
3. active neurons have assigned predictions bounded below by a positive constant, off-vertex projections at most $O(\varepsilon^3)$, $a_j>\lVert w_j\rVert/2$ and $J(a_j,w_j)\ge-o(1)$ for the [[Small remaining neurons preserve the signs of the large neurons on the tetrahedron|balance integral]].

Bounds here and below can depend on the chosen compact interval. The full flow exists at every finite time by energy dissipation.

**First arrival.** Before $T_1$ use the bounded-trajectory approximation in the [[The first residual predicts the second loss drop on the tetrahedron|second-drop proof]]. For the first transition use the [[The first neuron on the tetrahedron leaves a nonzero residual|one-neuron plateau proof]]. That proof takes the neuron first to a small fixed projection on a compact segment approaching the symmetric ray, then follows the isolated flow for increasing physical times chosen to have vanishing scaled duration. At the resulting entry time $\varepsilon\lVert\theta\rVert=o(1)$ by Cauchy–Schwarz from the bounded exit segment. For any fixed loss strictly between $D_1$ and $D_0$ choose the exit projection so small that the exit loss is above this level. The symmetric flows on the segment pass below the level in a common finite time. Throughout this comparison the first neuron has exactly one positive projection and the other neurons are $O(\varepsilon)$. At the crossing its contribution is bounded away from zero since the loss is bounded away from $D_0$.

The same plateau proof and bounded comparison of the surviving trajectories give the first residual limit and assertion 1 up to any compact endpoint before $T_2$, also if $T_2$ is infinite. The residual is strictly positive there, the assigned projection tends to zero, the output weight tends to infinity and all other projections of that neuron are negative. These facts imply assertion 3. The dissipated energy from entry to the endpoint is $o(1)$ because both losses tend to $D_1$. This proves assertion 2 by Cauchy–Schwarz.

**Induction step.** Let $2\le h\le4$ and suppose $T_h$ is finite. The [[The residual on the tetrahedron selects one of three new directions|second direction lemma]] and the [[The last two growth equations on the tetrahedron select uncovered vertices|last two direction calculations]] give an isolated positive maximum of $G=G_{r^{[h-1]}}$ on the sphere approached by the next diverging trajectory. It has one strictly positive projection on a new vertex, three strictly negative projections and output coordinate $1/2$ after orientation. Choose a small closed component of a superlevel set about this maximum on which these signs hold, $G>0$ and the output coordinate exceeds half the input norm. The boundary can be taken regular since the direction proofs give finitely many positive critical points. The spherical gradient points strictly inwards there.

Fix a compact endpoint after $T_h$ and before the next arrival, or any finite later endpoint if this is the last arrival. Begin at a fixed scaled time $\tau_0<T_h$ sufficiently close to $T_h$ that the new trajectory is inside this component with large norm $N$. Count this neuron as active from $\tau_0$. The other survivors have a bounded rescaled limit through $T_h$ by uniqueness. Choose a fixed bound $Q$ strictly larger than the maximum of their limiting norms from $\tau_0$ through the endpoint, allowing a spare margin. When choosing $\tau_0$ near $T_h$ one common $Q$ suffices.

Work until the endpoint or a first failure of the following bounds.

- The other survivors have norms at most $Q\varepsilon$.
- The $h$ active neurons obey the bounds of the [[Small remaining neurons preserve the signs of the large neurons on the tetrahedron|sign and balance estimate]], with $c_0$ sufficiently small. Take $M$ larger than the initial off-vertex bound in units of $\varepsilon^3$ plus the error constant $C_0$ there plus one. That constant is independent of $M$.
- Until the new neuron's physical norm reaches a fixed small $\rho$, its direction stays inside the component.

All start strictly by the induction hypotheses and convergence at $\tau_0$. We show none can fail. The sign estimate already gives an $O(\varepsilon^4)$ negative part of the residual on this stopped interval. Bounded energy and duration give $\lVert\theta\rVert=O(1/\varepsilon)$ throughout.

**Growth to size $\rho$.** Write the new neuron as $uU$ with $u$ its physical norm. While $u\le\rho$, its predictions are $O(u^4)$. Deleting it and all remaining small neurons changes the loss by $O(u^4+\varepsilon^4)$. The old active neurons have loss at least $D_{h-1}-o(1)$ by the floor argument of the [[After two or more neurons grow on the tetrahedron the uncovered labels determine the loss|several-neuron plateau lemma]]. Their loss is also at most $D_{h-1}+o(1)+O(u^4)$ by monotonicity from $\tau_0$. Thus the actual residual is uniformly as close to $r^{[h-1]}$ as desired for small $\rho$ followed by small $\varepsilon$. For at least two old neurons this follows by summing the uncovered squared errors. For one, use the minimizing-sequence argument in the one-neuron proof. Apply Jensen to the negative magnitudes whose sum is at least the assigned projection. Near equality forces the assigned prediction to $54/61$, its projection to zero and each negative magnitude divided by it to $1/3$, just as there.

The old assigned predictions stay bounded away from zero. Otherwise deleting another neuron would give the strictly higher preceding floor, as in the several-neuron lemma, taking $\rho$ small enough. For deletion of the sole old neuron the floor is $D_0$.

Taylor expansion gives

$$\frac{\mathrm d}{\mathrm dt}(uU)=u^3\big(\nabla G(U)+E\big),$$

where the error can be made uniformly small by the preceding residual bound and the $O(u^2)$ relative scale of the Taylor remainder. Project tangentially and radially as in the [[The first residual predicts the second loss drop on the tetrahedron|second-drop proof]]. The direction cannot leave the component and $\dot u\ge\kappa u^3$ for some $\kappa>0$. Fix $\rho$ sufficiently small for these estimates. Since the initial norm is at least $\varepsilon N/2$, this phase lasts at most $2/(\kappa N^2)$ in scaled time. By choosing $\tau_0$ close enough to $T_h$, this is shorter than the available interval and too short for any other survivor to reach $Q\varepsilon$. Indeed their rescaled norm derivatives are bounded in magnitude by a constant times the cubed rescaled norm by Taylor expansion and bounded loss.

Even up to a possible earlier stop, $\varepsilon\sup_t\lVert\theta\rVert=o(1)$ in this phase. Until any smaller fixed size $\gamma<\rho$ the floor just proved bounds dissipated energy by $O(\gamma^4)+o(1)$. The scaled travel is therefore $O(\gamma^2)+o(1)$ by Cauchy–Schwarz. From size $\gamma$ to $\rho$ the physical time is bounded by $1/(2\kappa\gamma^2)$. Take $\varepsilon\to0$ and then $\gamma\to0$.

The sign and balance estimate now gives strict slack in the off-vertex bound and $J\ge-o(1)$, since the new initial neuron has size $O(\varepsilon)$ at fixed $\tau_0$. For each old neuron, $J\le a_j^2-\lVert w_j\rVert^2/3$ makes $a_j=\lVert w_j\rVert/2$ impossible. It would force both weights to vanish, contradicting its assigned prediction bound. The latter bound and $a_j=O(1/\varepsilon)$ also give $z_j$ at least a constant times $\varepsilon^{1/3}$, ruling out the lower size and sign boundaries. The new neuron satisfies the size and ratio bounds by its component and increasing norm. This proves exit at $\rho$ without a stop.

**Identifying the switch.** The scaled exit time tends to $T_h$. It cannot be earlier by a fixed amount, by the preceding compact interval convergence. For the upper bound restart the radial comparison at any later fixed time below $T_h$ where the limiting rescaled norm is arbitrarily large. The same inverse square duration bound gives the limit. Energy dissipated during growth is at least

$$\int \dot u^2\,\mathrm dt\ge\frac{\kappa}{4}(\rho^4-u_{\mathrm{start}}^4).$$

Thus at exit the loss is below $D_{h-1}$ by a fixed positive margin. Each surviving rescaled state converges there to its value in the recursion at $T_h$, by convergence at fixed earlier times and the uniform rescaled velocity bound.

**Following the next plateau.** From exit to any possible stop use the several-neuron plateau lemma with this margin. It gives the prescribed loss and residual at positive scaled distance from exit and $\varepsilon\sup_t\lVert\theta\rVert=o(1)$ even for earlier stops. The sign and balance estimate applied from $\tau_0$ therefore again gives strict slack off the assigned vertices and $J\ge-o(1)$. The assigned prediction lower bound now applies to all $h$ neurons, excluding the other active boundaries as before.

Finally the residual error from the new constant vector has vanishing integral in scaled time. It is bounded in a shrinking initial interval and uniformly small away from entry, by the plateau lemma. On the stopped rescaled ball of radius $Q$ each survivor's field differs from the prescribed cubic field by at most a constant times this error plus $O(\varepsilon^2)$. Grönwall's inequality, starting at exit with the vanishing time shift, proves uniform convergence up to the stop. This excludes hitting $Q$ by its spare margin. All three induction assertions follow.

The loss limits and monotonicity sandwich each first crossing between times arbitrarily close to the predicted arrival. If the crossing occurs during growth, deleting the new neuron would recover the preceding floor up to $o(1)$, so its contribution cannot tend to zero. Its peak is fixed by the component. If the crossing is after exit, the assigned prediction bound and negligible positive off-vertex contributions give the same conclusion. All other unselected predictions are $O(\varepsilon^4)$ in either case. Inducting over the observed choices completes the proof. ∎

> [!notation]
> - $J$ — weight balance integral from the sign estimate, including the squared output weight.
> - $G$ — current residual potential.
> - $\tau_0$ — fixed comparison time before the next arrival.
> - $N$ — rescaled norm of the arriving trajectory at the comparison time.
> - $Q$ — upper bound for rescaled surviving neurons.
> - $c_0$, $M$, $C_0$ — lower size, upper projection and integrated error constants from the sign estimate.
> - $\rho$ — fixed small physical exit size.
> - $u$, $U$ — norm and direction of the new physical neuron, with $u_{\mathrm{start}}$ the norm at the comparison time.
> - $E$ — velocity error after dividing by cubed physical norm.
> - $\kappa$ — lower bound on the radial growth coefficient.
> - $\gamma$ — smaller intermediate physical norm.

## Remarks

A last arrival can be absent on this clock. The [[The last two growth equations on the tetrahedron select uncovered vertices|one-vertex formula]] gives a test for this from the surviving states. The [[Predicting four loss drops from the starting weights on the tetrahedron|finite experiment]] instead has a time limit. A missing event by that time cannot distinguish an infinite wait from a longer finite one.
