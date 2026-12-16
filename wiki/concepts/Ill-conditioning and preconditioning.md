---
type: concept
summary: "How the spread of curvature across directions limits gradient descent, and what normalization, preconditioning and adaptive methods change about it."
home: "[[Optimization]]"
prerequisites: ["[[Gradient descent (definition)]]", "[[Hessian spectrum]]"]
frameworks: []
models: ["[[Quadratic models of training]]"]
architectures: []
explains: []
status: partial
review: draft
---

> [!claim]
> When the eigenvalues of the Hessian are spread over a wide range, gradient descent moves at the pace of the flattest direction, and the condition number measures that spread. Preconditioning, adaptive coordinate scaling and normalization change the geometry or the curvature, with clean proofs on quadratics and strongly convex objectives and per-layer or empirical evidence on deep networks.

**Ill-conditioning and preconditioning** is the study of how the spread of curvature across directions limits first-order optimization, and of the methods that rescale or reparametrize the problem to reduce that limitation. The curvature in a direction is the second derivative of the training objective, and at a point where the Hessian $H$ is positive definite its spread is the condition number $\lambda_{\max}(H)/\lambda_{\min}(H)$: the largest curvature divided by the smallest. A scalar gradient step uses the same learning rate in every direction, so the steepest direction forces a small step while the flattest direction advances slowly; a matrix-valued step, a coordinate-wise rescaling, or a reparametrization of the network can treat the directions differently.

The theory is sharpest for [[Quadratic model of training (definition)|quadratic models of training]] and for strongly convex objectives, where the rate of [[Gradient descent (definition)|gradient descent]] is written in terms of the two curvature bounds and the condition number ([[rotaru2024exact]]; [[bottou2018optimization]], Section 7.1, Equation (7.2), and Section 4.2). On a deep network the objective is non-convex and its Hessian changes along the run, and the evidence for the same mechanisms is partly per-layer theorems and partly measurements of the Hessian spectrum and of update directions ([[santurkar2018how]]; [[ghorbani2019investigation]]; [[pan2023toward]]). This page collects both sides and separates what is proved from what is observed. The exact curvature-based updates are treated on [[Second-order and natural gradient methods]], normalization layers on [[Normalization layers]], and adaptive optimizers on [[Adaptive gradient methods]].

> [!notation]
> - $\kappa$ — the condition number of the training objective, the ratio of the largest to the smallest eigenvalue of its Hessian. Some statements embedded below use $\kappa$ for another constant in their own notes; in this article it means the condition number.
> - $C$ — the lower curvature bound of the training objective.
> - $\mu$ — the Polyak–Łojasiewicz constant, equal to the lower curvature bound when the objective is strongly convex.
> - $\beta$ — the smoothness exponent of the source's effective smoothness of the loss with respect to a layer's activations.

## Intuition

Picture the objective near a point as a valley with one steep wall and one long, flat floor. A gradient step points across the valley as much as along it. If the step is large enough to move quickly along the floor, it overshoots the wall and the loss grows; if it is small enough to stay stable across the wall, the motion along the floor is slow. The difficulty is not the steepness or the flatness alone but their ratio: an objective with all curvatures equal, even if all are large or all small, has no such mismatch, while an objective whose eigenvalues differ by a factor of a thousand is limited by the spread.

The condition number makes the trade-off quantitative. A step of size $\eta$ is stable against the largest curvature when $\eta U < 2$ and lowers the objective under the descent lemma. Along the flattest direction with curvature $C$, the error shrinks by approximately $1 - \eta C$, which is close to one when $C/U$ is small and $\eta$ is set by $U$. The best scalar step balances the two and leaves a linear rate whose factor is set by the ratio $C/U = 1/\kappa$. The convergence statements below make this precise for quadratics, for strongly convex objectives and under the Polyak–Łojasiewicz inequality.

Preconditioning replaces the scalar step by a positive-definite matrix $\Phi$ that multiplies the gradient. Its columns can be thought of as a choice of units for the parameters: after a linear change of variables with matrix $P$, gradient descent becomes gradient descent with $\Phi = \eta P^2$. Choosing $\Phi$ proportional to the inverse Hessian turns the quadratic into a sphere and makes all directions equally curved; the exact choice is Newton's method. The choice is usually approximate: a diagonal matrix built from gradient magnitudes, a block or Kronecker approximation, or the per-layer reparametrization that batch normalization induces. Each changes the effective geometry, and each has a price in computation, noise or approximation error.

## The smallest model that shows it

Take the two-dimensional quadratic

$$\mathcal{L}(\theta) = \tfrac{1}{2}\lambda_{\min}\theta_1^2 + \tfrac{1}{2}\lambda_{\max}\theta_2^2, \qquad 0 < \lambda_{\min} \le \lambda_{\max},$$

with condition number $\kappa = \lambda_{\max}/\lambda_{\min}$. This is [[A strongly convex quadratic objective|a strongly convex quadratic]] and a [[Quadratic model of training (definition)|quadratic model of training]] at a point.

On a quadratic the eigenvalues of the Hessian decouple the iteration into one independent one-dimensional problem per eigenvector. The next statement makes that exact, and it also gives the stability threshold.

![[Gradient descent on a quadratic model is decoupled along the eigenvectors of the Hessian]]

The coordinate along an eigenvector with eigenvalue $\alpha_j$ evolves by the factor $1 - \eta\alpha_j$, so convergence requires $0 < \eta\alpha_j < 2$ for every positive eigenvalue. With the step $\eta = 2/(\lambda_{\max}+\lambda_{\min})$, each coordinate's error is multiplied in magnitude by the factor $(\kappa-1)/(\kappa+1)$ per step: the slow coordinate keeps its sign, and the steep coordinate alternates in sign with the same magnitude factor. When $\kappa = 100$ this factor is $99/101 \approx 0.98$: about $50$ steps are needed to reduce the error by a factor of $\mathrm{e}$, while the steep coordinate oscillates with the same magnitude factor per step. The same calculation with the roles of the coordinates reversed gives the same rate, because only the ratio matters. For a quadratic whose curvature is uneven across coordinates rather than across an arbitrary eigenbasis, [[pan2023toward]] open with a diagonal example with curvatures $200$ and $2$ and use it to motivate coordinate-wise scaling; the wiki records it as [[Adam reduces the loss faster than SGD on a diagonal quadratic with uneven curvature]].

## Formal statement

The scalar-step results are stated in terms of the two curvature bounds and the condition number.

![[Condition number of the training objective]]

The exact worst-case analysis of gradient descent with a constant step size gives the best step size and the rate for every strongly convex objective with curvature bounds $0 < C < U$:

![[The optimal constant step size of gradient descent on a strongly convex objective is two over the sum of the curvature bounds]]

The rate in the proposition is worst-case over all objectives in the class, not the rate of a particular run, and the finite-step optimal step size is below the limit $2/(U+C)$. The factor $(U-C)/(U+C)$ is $(\kappa-1)/(\kappa+1)$ in the condition number, the same factor that the two-dimensional quadratic shows for the distance to the minimizer.

The condition number also controls the simpler bound obtained from the Polyak–Łojasiewicz inequality, which does not require convexity:

![[Gradient descent converges linearly under the Polyak-Lojasiewicz condition]]

On a strongly convex objective the Polyak–Łojasiewicz constant can be taken as the lower curvature bound $C$, so the rate $(1-\mu/U)^k$ reads $(1-C/U)^k = (1 - 1/\kappa)^k$: the factor is again the inverse condition number, and the figure shows how the bound worsens as that ratio falls. The inequality is weaker than strong convexity and applies in non-convex settings where it holds on the whole space, but the dependence on the ratio of the two curvature constants is the same.

Preconditioning is the change of variables that removes the mismatch in directions. The next statement is the basic identity behind it.

![[A linear change of variables turns gradient descent into a preconditioned iteration]]

The iteration on the right is the general [[Preconditioned stochastic gradient descent]] update with a constant preconditioner:

![[Preconditioned stochastic gradient descent]]

After the linear change of variables with matrix $P$, the gradient descent step is $\theta_{t+1}=\theta_t-\eta P^2\nabla_\theta\mathcal{L}(\theta_t)$. For the quadratic model, choosing $\Phi = \eta H^{-1}$ makes every Hessian eigenvalue of the transformed problem equal to one, so the condition number is one and a single step with $\eta = 1$ reaches the minimizer. This ideal is [[Newton's method]] on a strongly convex quadratic:

![[Newton's method reaches the minimizer of a positive-definite quadratic in one step]]

On a network the exact Hessian is a $p \times p$ matrix that changes along the trajectory and need not be positive definite, so practical methods use diagonal, structured or quasi-Newton approximations; [[Second-order and natural gradient methods]] treats those approximations in detail.

## Evidence and limits

For deep networks the curvature is not fixed and is not positive definite everywhere, so the theorems above do not directly apply. The evidence on this page is of three kinds: per-layer theorems about normalization, measurements of the Hessian spectrum, and one-step comparisons of adaptive or clipped updates.

**Normalization as a reparametrization.** [[santurkar2018how]] prove two per-layer bounds comparing a network with a batch-normalization layer inserted after a linear layer to the same network without it. The first bounds the squared norm of the loss gradient in the layer's pre-normalization activations by that of the unnormalized network, up to the squared gain over the squared standard deviation and with two non-negative terms removed:

![[Batch normalization reduces the loss gradient in a layer's activations]]

The second bounds the quadratic form of the loss Hessian along the gradient in the same activations, which the source calls effective $\beta$-smoothness (the quadratic form of the loss Hessian) in the activations:

![[Batch normalization reduces the directional curvature of the loss in a layer's activations]]

Both statements are about the activations of one layer, with the gain and shift held fixed, not about the Hessian in parameter space and not a convergence rate. [[ghorbani2019investigation]] point out that these per-layer bounds yield bounds on the diagonal blocks of the overall Hessian, but do not directly imply a bound on the whole Hessian.

**Outliers of the Hessian.** [[ghorbani2019investigation]] estimate the whole Hessian spectrum through training and compare networks with and without batch normalization. In networks without it, a few eigenvalues stay far above a bulk of eigenvalues near zero, and almost all the energy of the mini-batch gradient lies in those outlier directions; with batch normalization the outliers are almost absent and the gradient is no longer concentrated there:

![[Batch normalisation keeps the Hessian free of large outliers]]

The measurements are on Resnet-32 and VGG on CIFAR-10 and on Resnet-18 on ImageNet, with the normalization removed or added on purpose; they are empirical findings, not a theorem that normalization makes the whole Hessian well-conditioned. The same paper reports that replacing mini-batch statistics by full-batch statistics brings strong outliers back and makes training much slower, while the largest eigenvalue stays about the same — evidence that the top eigenvalue alone does not determine the speed. [[Hessian spectrum]] collects the broader phenomenon on other architectures, where the number of outliers is often of the order of the number of classes.

**Coordinate scaling without an exact curvature matrix.** Adaptive and clipping methods do not compute the Hessian. [[pan2023toward]] measure the directional sharpness of update steps in transformer training and find it much larger for SGD than for Adam, Adafactor and clipped methods, and prove a one-step comparison on a non-convex objective whose curvature is concentrated on a small set of coordinates:

![[Clipped gradient descent reduces the loss more than gradient descent when a small fraction of the coordinates carries the curvature]]

The theorem is a worst-case statement about one step at a point, under a Hessian condition supported by a BERT Gauss-Newton experiment and gradient assumptions stated as natural rather than proved from the architecture; it gives no convergence rate and compares clipped gradient descent, not Adam, with gradient descent. The page [[Adam versus SGD on transformers]] records the wider evidence and the disagreements about it.

**The limit of the theory.** What is proved in general is about objectives with a fixed curvature matrix or with global curvature bounds: the rate improves as the condition number falls, an exact inverse-Hessian step removes it on a quadratic, and a change of variables turns any positive-definite preconditioner into a change of metric. For stochastic gradients the asymptotic rate cannot be made faster than sublinear by any choice of scaling matrix, because the noise sets a floor; [[bottou2018optimization]] notes that a curvature-aware scaling improves the constant that grows with the condition number instead (Sections 4.5 and 6.2.1). The Hessian of a trained network has a bulk near zero and outliers, changes along the run, and can have negative eigenvalues away from a minimum; the [[Edge of stability]] shows that the largest eigenvalue moves toward the stability threshold $2/\eta$ rather than staying at its initial value. No theorem on this page gives a global condition-number rate for gradient descent on a deep network, which is why the page is `partial`.

## Relation to other ideas

- [[Second-order and natural gradient methods]] are the exact and approximate curvature-based updates: Newton's method uses the Hessian, natural gradient uses the Fisher information matrix, and quasi-Newton, Gauss-Newton and Kronecker-factored methods approximate one of them. The [[Preconditioned stochastic gradient descent|preconditioned form]] is the common language of those methods and of adaptive optimizers.
- [[Momentum]] is another answer to the slow direction. On a quadratic objective heavy-ball and Nesterov acceleration replace the linear dependence of the rate on the condition number by a square-root dependence, and [[Nesterov accelerated gradient trains an over-parameterized two-layer network at a rate accelerated in the condition number]] carries that improvement to a wide two-layer network in the kernel regime. It changes the iteration rather than the metric.
- [[Normalization layers]] covers batch and layer normalization. The per-layer bounds above are the smoothness side of the story; normalization also makes the loss invariant to some rescalings of the weights, which changes the flat directions of the landscape.
- [[Adaptive gradient methods]] and [[Steepest descent under a norm]] describe diagonal preconditioning from a geometric viewpoint: rescaling coordinates amounts to choosing a norm, and the accumulated gradient squares of [[AdaGrad]] or the running second moments of Adam choose the diagonal scaling from data. The relation to the true Hessian is indirect, and the wiki keeps the curvature-based and gradient-statistics-based accounts apart.
- [[Sharpness]] and [[Hessian spectrum]] describe the curvature that a condition number summarizes. The sharpness is the largest eigenvalue alone, which sets the stability threshold $2/\eta$; the condition number also needs the smallest eigenvalue, and a trained network's bulk near zero makes that ratio large even when the sharpness is moderate.
- [[The Hessian at a minimum is ill-conditioned]] is one precise model of a minimum with a few large eigenvalues and all others far below them, used to study how anisotropic noise escapes such minima. It is an assumption about the spectrum, not a consequence of the training algorithm.
