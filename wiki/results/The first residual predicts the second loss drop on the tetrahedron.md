---
type: result
summary: At small initialization, changing the residual once predicts the time, neuron and preferred vertex at the next small loss drop, under separation and distinct projection conditions.
rigor: proved
kind: theorem
assumes: ["[[Tetrahedral inputs with unit labels]]", "[[Fixed finite width]]", "[[Initialization at a vanishing scale]]", "[[Two-layer network with an output scale]]", "[[Squared loss]]", "[[Gradient flow (definition)]]"]
quantity: ["[[Growth time of a neuron on tetrahedral inputs]]", "[[Residual growth time on tetrahedral inputs]]"]
uses: ["[[The first neuron on the tetrahedron leaves a nonzero residual]]", "[[The residual on the tetrahedron selects one of three new directions]]", "[[Neuron contributions on the tetrahedron follow an inverse square law near the first growth time]]"]
architectures: ["[[Multilayer perceptron]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-14"
about: ["[[Neuron alignment and condensation]]"]
review: draft
---

The neuron that grows first changes the prediction errors on the training set. Those errors determine a second growth problem for the neurons still near zero.

On the [[Tetrahedral inputs with unit labels|tetrahedron with labels one]], train both layers of a bias-free network by [[Gradient flow (definition)|gradient flow]] on half the mean [[Squared loss|squared loss]],

$$f(x)=\sum_{j=1}^m a_j\varphi(w_j^\top x),\qquad \varphi(z)=z^2\tanh z,\qquad
\mathcal L=\frac18\sum_{i=1}^4(1-f(x_i))^2.$$

Keep $m\ge 2$ fixed. Start at $(a_j,w_j)=\varepsilon\xi_j$ with each $\xi_j$ fixed, all four entries nonzero and one strictly smallest in magnitude. Assume a unique first [[Growth time of a neuron on tetrahedral inputs|growth time]] $T_1$. Number the first neuron and its predicted vertex first, as in the [[Residual growth time on tetrahedral inputs|residual growth calculation]].

Assume the earliest [[Residual growth time on tetrahedral inputs|residual growth time]] $T_2$ is finite and unique. At the switch, the input weights of that second neuron in the growth calculation must have pairwise distinct projections on $x_2,x_3,x_4$.

As $\varepsilon\to0$, the loss on the scaled clock $\tau=\varepsilon^2t$ tends to $1/2$ before $T_1$ and to $49/122$ between $T_1$ and $T_2$, uniformly on compact subintervals of those intervals. For every sufficiently small **fixed** $\delta>0$ the first times $t_1,t_2$ at which

$$\mathcal L(t_1)=0.45,\qquad \mathcal L(t_2)=49/122-\delta$$

exist for small enough $\varepsilon$ and satisfy

$$\varepsilon^2t_1\to T_1,\qquad \varepsilon^2t_2\to T_2.$$

At $t_1$ the first predicted neuron has the largest prediction norm and its peak is at the first vertex. At $t_2$, among all neurons except the first, the second predicted neuron has the largest Euclidean norm of its four predictions. Its largest signed prediction is on the vertex selected by the [[The residual on the tetrahedron selects one of three new directions|limiting direction of the residual equation]]. Both choices hold for all sufficiently small $\varepsilon$.

> [!notation]
> - $\varepsilon$ — the positive scale multiplying the starting parameters.
> - $\xi_j$ — fixed starting vector of neuron $j$ before scaling.
> - $\zeta_j$ — the rescaled state of a remaining neuron at the switch of residuals.
> - $r$ — label minus prediction on the four vertices, with $r^\star$ the fixed residual in step two.
> - $\rho$ — a small upper bound on physical neuron size.
> - $a_j$ — output weight of neuron $j$.
> - $z$ — argument of the activation.
> - $\delta$ — fixed decrease in loss below the first plateau.
> - $t_1$ — first crossing time of the upper threshold, with $t_2$ that of the lower threshold.

## Proof

**Between the drops.** Before $T_1$ the rescaled parameters converge on compact time intervals to the leading trajectories by the bounded part of the [[Neuron contributions on the tetrahedron follow an inverse square law near the first growth time|first growth approximation]]. The predictions tend to zero there. The [[The first neuron on the tetrahedron leaves a nonzero residual|plateau lemma]] gives entry times $t_0$ with scaled limit $T_1$, loss tending to $49/122$ and remaining rescaled states tending to $\zeta_j$.

Fix a scaled endpoint strictly between $T_1$ and $T_2$. Restart the clock at $t_0$ and compare each remaining rescaled neuron with the solution from $\zeta_j$ in the constant field $\nabla G_{r^\star}$. These solutions are bounded through a slightly longer interval. Stop if a rescaled norm exceeds a common bound larger than their maximum by one. Up to the stop the remaining physical norms are $O(\varepsilon)$, so the plateau lemma makes the actual residual uniformly $r^\star+o(1)$. The Taylor expansion in the [[Residual growth time on tetrahedral inputs|growth calculation]] gives a uniform $o(1)$ field error on this bounded set. The Grönwall inequality precludes the stop and gives convergence. The vanishing shift of the starting clock does not affect the conclusion.

This proves both loss limits. Continuity and loss monotonicity give the assertion for $t_1$ and rule out a crossing below the plateau by a fixed amount before any such endpoint.

To identify the first neuron at $t_1$, take the small exit projection in the plateau proof so small that the loss at exit is still above $0.45$. On the compact symmetric segment of that proof the isolated flow reaches loss strictly below $0.45$ in a common finite duration. Through that duration the other units stay $O(\varepsilon)$ and the first stays in its sign region. At the crossing its prediction norm must be bounded away from zero since the loss differs from $1/2$ by a fixed amount. Its only positive prediction is at the first vertex.

**From a large rescaled neuron to a small physical one.** Write $G=G_{r^\star}$. The [[The residual on the tetrahedron selects one of three new directions|direction lemma]] gives an isolated strict positive maximum approached by the selected residual trajectory on the sphere. Choose a small closed spherical neighbourhood of it on which the preferred vertex is unchanged and $G>0$. Inside it take the component of a superlevel set containing the maximum, with level strictly above every value on the neighbourhood boundary and below the maximum. Choose a regular level, possible since the lemma's proof gives only finitely many positive critical values. On the component boundary the spherical gradient points strictly inward with norm bounded away from zero.

Write the selected physical neuron as $uU$ with $u>0$ its norm and $U$ its direction. As long as all neurons other than the first have norm at most a small $\rho$ after $t_0$, its physical velocity is

$$\frac{\mathrm d}{\mathrm dt}(uU)=u^3\big(\nabla G(U)+E\big).$$

The norm of $E$ can be made uniformly as small as desired by first choosing $\rho$ small and then $\varepsilon$ small. Indeed the Taylor remainder after division by $u^3$ is $O(u^2)$ and the residual error is small by the plateau lemma. Projecting onto the tangent space gives the spherical gradient plus the projected error, times $u^2$. Thus the component is forward invariant up to exit at size $\rho$ or another remaining neuron reaching $\rho$. Projecting radially gives $\dot u\ge\kappa u^3$ there for a fixed $\kappa>0$, since $U^\top\nabla G(U)=4G(U)$. Fix $\rho$ and $\kappa$ now.

Choose a fixed scaled time $\tau_\star$ sufficiently close to $T_2$ from below. The selected residual trajectory has large norm $M$ there and direction inside the component. By the compact interval comparison, for small $\varepsilon$ the physical neuron starts this part inside the component with norm $u_\star\ge\varepsilon M/2$ and $u_\star\to0$. The other neurons apart from the first and the selected one have bounded rescaled norms there, uniformly as $\tau_\star\to T_2$, by uniqueness. They stay bounded on a scaled interval of fixed positive length, since the derivative of any such norm is bounded above by a constant times its cube for small physical size and bounded loss. The selected neuron takes at most $2/(\kappa M^2)$ additional scaled time to reach $\rho$ by integrating the radial inequality. Taking $M$ sufficiently large therefore ensures the others stay $O(\varepsilon)$ through this exit.

**Paying for growth by a loss decrease.** The loss drop between entry into this last interval and exit is

$$\int \lVert\dot\theta\rVert^2\,\mathrm dt
\ \ge\ \int\dot u^2\,\mathrm dt
\ \ge\ \int_{u_\star}^{\rho}\kappa u^3\,\mathrm du
=\frac{\kappa}{4}(\rho^4-u_\star^4).$$

The starting loss tends to $49/122$. Take $0<\delta<\kappa\rho^4/4$. The crossing occurs by exit for all small enough $\varepsilon$. Its upper limiting scaled time is at most $\tau_\star+2/(\kappa M^2)$. Letting $\tau_\star\to T_2$ sends $M$ to infinity and proves the time limit.

At the crossing the first neuron alone still has loss at least $49/122$ because it remains in the sign region of the plateau lemma. The difference between this loss and the full loss is bounded by a constant times $u^4+\varepsilon^4$ from the remaining predictions. Hence $u$ is bounded away from zero for fixed $\delta$. The component can be chosen so that the selected neuron's peak prediction divided by $u^4$ is uniformly positive by continuity of the leading cubic response and smallness of $\rho$. Every remaining competitor contributes $O(\varepsilon^4)$. This proves the neuron and vertex claims. ∎

> [!notation]
> - $u$ — physical norm of the neuron predicted to grow second, with $u_\star$ its value at the comparison time.
> - $U$ — its physical direction on the unit sphere.
> - $E$ — error in its velocity after division by the cube of its norm.
> - $\kappa$ — positive lower bound on radial velocity divided by cubed norm.
> - $\tau_\star$ — a scaled comparison time shortly before the second divergence.
> - $M$ — norm of the second residual trajectory at that comparison time.

## Remarks

The proof gives no numerical range for $\delta$. The [[Updating the residual changes which neuron grows second on the tetrahedron|finite experiment]] tests one particular threshold. Ties, growing width and the eventual loss after the second drop are outside the conclusion.
