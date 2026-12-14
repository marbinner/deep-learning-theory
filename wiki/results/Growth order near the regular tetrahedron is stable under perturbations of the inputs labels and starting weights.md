---
type: result
summary: Every regular start meeting the four finite arrival hypotheses has a neighborhood with the same winning neurons and vertices and continuous growth times.
rigor: proved
kind: corollary
assumes: ["[[Centered tetrahedral inputs with positive labels]]", "[[Fixed finite width]]", "[[Initialization at a vanishing scale]]", "[[Two-layer network with an output scale]]", "[[Squared loss]]", "[[Gradient flow (definition)]]"]
quantity: ["[[Residual growth on a deformed tetrahedron]]"]
uses: ["[[Residual growth on a deformed tetrahedron]]", "[[Successive loss drops on a deformed tetrahedron follow the residuals]]", "[[Successive residuals predict all four loss drops on the tetrahedron]]", "[[The last two growth equations on the tetrahedron select uncovered vertices]]", "[[The first neuron on the tetrahedron leaves a nonzero residual]]", "[[The residual on the tetrahedron selects one of three new directions]]"]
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

Start at the [[Tetrahedral inputs with unit labels|regular inputs and unit labels]] with fixed width $m\ge4$. Suppose the [[Successive residuals predict all four loss drops on the tetrahedron|regular theorem]] applies and all four arrivals are finite. In particular each starting vector has nonzero entries and one strictly smallest magnitude, the next divergence is unique at every stage and the second and third winners have distinct projections on the then uncovered vertices at the starts of their stages.

There is an open neighborhood of these inputs, labels and unscaled starting weights, relative to the centering constraint, in which the [[Residual growth on a deformed tetrahedron|four predicted arrivals]] remain finite, vary continuously in time and keep the same neurons and vertices in order. For every fixed choice in this neighborhood the loss, timing and neuron conclusions of the [[Successive loss drops on a deformed tetrahedron follow the residuals|deformation theorem]] hold. No direction test on the perturbed trajectories is needed.

> [!notation]
> - $\varepsilon$ — the positive scale multiplying the starting parameters.
> - $\xi_j$ — fixed starting vector of neuron $j$ before scaling.
> - $a_j$ — output weight of neuron $j$, with $a$ for a single neuron.
> - $r$ — actual label residual vector along the full flow.
> - $z$ — activation argument or projection on the assigned vertex.

## Proof

**Curvature at the regular winners.** The [[The first neuron on the tetrahedron leaves a nonzero residual|first direction]], [[The residual on the tetrahedron selects one of three new directions|second direction]] and [[The last two growth equations on the tetrahedron select uncovered vertices|remaining directions]] all have positive potential and, after orientation, a positive projection at one new vertex and three strictly negative projections. We show their spherical Hessians are negative definite.

Write the sphere coordinates as $(\alpha,\sqrt{1-\alpha^2}\,v)$ with $v$ a unit vector. Then the potential factors as

$$G=\frac14\alpha(1-\alpha^2)^{3/2}P(v),\qquad P(v)=\sum_i r_i(v^\top x_i)^3.$$

At a positive critical point with $\alpha>0$ the scalar factor has strictly negative second derivative at its maximum $\alpha=1/2$, and the mixed angular derivatives vanish. The ambient Hessian of $P$ is

$$\nabla^2 P(v)=6\sum_i r_i(v^\top x_i)x_i x_i^\top.$$

Since $r_i\ge0$ and just one projection is positive, this matrix is nonpositive on the plane perpendicular to that input. It has at most one positive eigenvalue. By homogeneity and spherical stationarity, $v$ is an eigenvector with eigenvalue $6P(v)>0$. Thus on the tangent plane at $v$ the ambient Hessian is nonpositive, and the constrained Hessian subtracts $3P(v)$ times the identity. This proves strict negativity in every tangent direction.

**Keeping an arrival under perturbations.** Consider one stage, starting from the surviving states. Near the winning direction the stationary point varies smoothly with the field by the implicit function theorem in a spherical chart. Its signs, curvature and positive potential retain a common strict margin. Choose a small closed ball around the original direction with strictly inward angular field at the boundary and just this continued critical point for all nearby fields. This is possible by the negative Hessian and continuity.

Writing $q=NU$ with $N>0$ and $U$ a unit vector gives the following equations with the gradient tangent to the sphere

$$\frac{\mathrm d N}{\mathrm d\tau}=4G(U)N^3,\qquad
\frac{\mathrm d U}{\mathrm d\tau}=N^2\nabla_{\mathbb S}G(U).$$

At a fixed time just before divergence the original winner lies inside the ball with arbitrarily large $N$. Solutions up to that time depend continuously on the field and starting states by local Lipschitz bounds on a compact tube. Nearby winners therefore enter the same ball with at least half that norm. They diverge within $O(N^{-2})$ further time by the positive radial coefficient. Their angular clock, with speed $N^2$, tends to infinity since the derivative of $\log N$ in that clock is bounded. They converge in direction to the continued point. Indeed in the angular clock the squared speed is the derivative of the bounded potential and has bounded derivative, so it tends to zero and the only possible limit is the critical point in the ball.

All other original trajectories in this stage extend a little beyond the original divergence time under the unchanged field by uniqueness of the first divergence. They remain bounded there for nearby data. Taking the comparison time closer and closer to the original divergence proves continuity of that time, persistence of its winner and continuity of all retained states.

**Four switches.** The first residual update is continuous by the unique decreasing scalar root, and all subsequent ones are continuous for fixed covered vertices. Apply the preceding argument four times, shrinking the neighborhood each time. The finitely many positive margins admit a common lower bound. Intersect with the neighborhood provided by the deformation theorem for this bound to obtain the training conclusions. ∎

> [!notation]
> - $\alpha$, $v$ — oriented output coordinate and unit input direction in the sphere parametrization.
> - $G$, $q$ — current growth potential and rescaled neuron.
> - $\tau$ — scaled time in the growth calculation.
> - $P$ — cubic in the input direction.
> - $N$, $U$ — norm and unit direction of the rescaled neuron.

## Remarks

The size of the neighborhood can depend on the entire starting configuration. A nearly tied pair can exchange order under a small change. This conclusion concerns fixed perturbations followed by vanishing initialization.
