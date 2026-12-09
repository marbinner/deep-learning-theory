---
type: concept
summary: "Two ends of a spectrum: weights barely move and the model stays linear, or features change substantially."
home:
  - "[[Feature learning]]"
  - "[[Training dynamics]]"
prerequisites: []
frameworks:
  - "[[Neural tangent kernel]]"
  - "[[Mean-field limit]]"
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> The scale of the initialization, not the width alone, decides whether training leaves a network close to its linearization around initialization — a kernel method with a fixed feature map — or into a rich regime in which the features change, and the two ends select different interpolating solutions.

A neural network trained by gradient descent can behave like a linear model in a fixed feature map, the gradients at initialization, or like a model whose features move and adapt to the data. These are the **lazy** and the **rich** regimes, and which one a training run is in is decided by a scale: the factor $\alpha$ by which the output of a homogeneous model is multiplied, or equivalently the scale of its initialization. [[chizat2019lazy]] showed that a large $\alpha$ makes the parameters stay within $O(1/\alpha)$ of their initialization for any smooth model, which is what makes the linearization accurate; [[woodworth2020kernel]] showed that the small-$\alpha$ end is a different world, in which the implicit bias of gradient flow interpolates between the $\ell_2$-norm solution of the kernel and sparse solutions that no kernel selects. The distinction organizes what deep learning theory can prove: the lazy end is exactly solvable, through the [[Neural tangent kernel]], and the results there are theorems; the rich end is where feature learning happens, its limit described by the [[Mean-field limit]] and by the implicit-bias results for small initialization, and its general theory is not known. Which regime a practical run is in is a matter of the initialization scheme: the sources report that standard initializations sit near the edge of the kernel regime.

```widget
id: spectral-bias-kernel-flow
caption: A wide ReLU network trained by gradient flow in the lazy regime, on the circle: the components of the target are fitted at the rates set by their eigenvalues of the initial [[Neural tangent kernel (definition)|neural tangent kernel]], so the slow wave is learned long before the fast one ([[In the lazy regime, gradient descent learns each neural tangent kernel eigenfunction at a rate set by its eigenvalue]], [[Lower-degree spherical harmonics have larger neural tangent kernel eigenvalues on the unit sphere]]). The curve is the closed form of kernel gradient flow with the limiting kernel; nothing is simulated.
```

## Intuition

Training changes the parameters, and the parameters change the output. The chain rule writes the change of the output as the inner product of the parameter change with the gradient of the output at the current parameters — the feature map of the model. If the parameters barely move, the feature map barely changes, and the training dynamics are the dynamics of a linear model in that fixed feature map: the model is lazy. If the parameters move by amounts that change the feature map, the model learns new features as it fits the data: it is rich.

The scale $\alpha$ decides between the two because it controls how far the parameters must move to fit the data. A homogeneous model of order $D$ has an output that scales as $\alpha^D$ under $\theta \mapsto \alpha \theta$: to change the output at all from a small initialization, the parameters must move by an amount that does not vanish as $\alpha \to \infty$ — but in the lazy regime the model does not need large parameter moves to fit the data, because it starts close to a solution of the linearized problem and the linearized problem is itself solvable. [[woodworth2020kernel]] phrase it the other way: the tangent kernel of a $D$-homogeneous model scales as $\alpha^{2(D-1)}$, and as $\alpha$ grows the dynamics converge to gradient flow in the reproducing kernel Hilbert space of the kernel at initialization; the solution reached is the one nearest the initialization in that norm. At the other end, $\alpha \to 0$, the kernel at initialization degenerates and the features must move for the output to change at all; the dynamics become those of the [[Mean-field limit]], and the implicit bias is no longer a kernel norm.

What the two ends compute is different. The lazy regime fits the data with the features it starts with, and its solution is a kernel regression predictor: for the neural tangent kernel this is stated and proved in [[A wide ReLU network trained by gradient flow is the neural tangent kernel regression predictor]]. The rich regime selects among interpolating solutions by a bias that depends on $\alpha$ and on the shape of the initialization, and in the models where it is computed exactly that bias changes with $\alpha$: the diagonal linear network goes from the minimum $\ell_2$-norm solution to the minimum $\ell_1$-norm one, and matrix factorization from the Frobenius to the nuclear norm.

## The smallest model that shows it

The diagonal linear network — one hidden layer with the squared parameterization $\langle w_+^2 - w_-, x \rangle$, so the predictor is linear in $\beta = w_+^2 - w_-$ but quadratic in the weights — shows the whole transition in closed form. Trained on $n \ll d$ points by gradient flow on the squared loss from the initialization $\alpha \mathbf{1}$, it converges to the minimum of the regularizer

$$Q_\alpha(\beta) = \alpha^2 \sum_{i=1}^{d} q\!\bigl(\beta_i / \alpha^2\bigr), \qquad q(z) = \int_0^z \operatorname{arcsinh}(u/2)\, \mathrm{d}u$$

among the interpolants. For large $\alpha$ the argument of $q$ is small and $q(z) \approx z^2/4$: the regularizer is the squared $\ell_2$ norm, and the solution is the kernel solution. For small $\alpha$ the argument is large and $q(z) \approx |z| \log |z|$: the regularizer is the $\ell_1$ norm, and the solution is the sparse one. The transition between the two is the content of the results below; the two ends already differ in what they need from the data: the sparse solution generalizes from $\Omega(r^\star \log d)$ samples where the kernel solution needs $\Omega(d)$.

The same model shows why laziness is not only about width. Making the network wider does not by itself make it lazy: in the asymmetric matrix factorization model, [[woodworth2020kernel]] show that the width $k$ and the scale $\sigma$ of the initialization enter together through $\sigma \sqrt{k}$, so a wide model stays in the kernel regime even while its own weights go to zero, and reaches the rich limit only for an initialization that shrinks faster than $1/\sqrt{k}$.

## Formal statement

The lazy end is controlled by the scale of the output, for any smooth model. The next result is the basic bound: the trained gradient flow stays within $O(1/\alpha)$ of its initialization and within $O(1/\alpha)$ of the linearized flow, on any finite horizon, whatever the loss.

![[Scaling the output of a model makes its gradient flow track the linearization]]

For the square loss the horizon can be traded for the scale: the gap grows only as the square of the number of steps over $\alpha$, so laziness over a long run needs only a scale polynomial in the number of steps.

![[Scaling the output of a model with a square loss stays close to its linearization]]

When the loss is strongly convex, the lazy flow also converges, and uniformly in time: over-parameterized models converge linearly to the global minimizer of the loss, and under-parameterized ones to a local minimum.

![[Training a strongly convex loss in the lazy regime converges linearly]]

![[The lazy gradient flow of an under-parameterized model converges to a local minimum]]

At the other end of the spectrum the implicit bias is set by $\alpha$ as well, and it is not a kernel norm. In the diagonal linear network the gradient flow limit minimizes the regularizer $Q_\alpha$ above.

![[The scale of the initialization sets the implicit bias of a diagonal linear network]]

In between, the kernel description of the lazy regime is quantitatively exact at large but finite width.

![[Finite-width networks follow the dynamics of their linearization]]

and the trained network of any width that is a polynomial in the sample size predicts like the kernel regression predictor.

![[A wide ReLU network trained by gradient flow is the neural tangent kernel regression predictor]]

What the lazy regime learns, and in what order, is set by the eigenvalues of the kernel at initialization.

![[In the lazy regime, gradient descent learns each neural tangent kernel eigenfunction at a rate set by its eigenvalue]]

![[Lower-degree spherical harmonics have larger neural tangent kernel eigenvalues on the unit sphere]]

## Evidence and limits

**The lazy regime is a weak model.** The sharpest evidence against reading deep learning as lazy training is empirical: on CIFAR-10, scaling the output of VGG-11 and ResNet-18 until the activations are stable and training is linearized drops the test accuracy from about 90% to about 60%.

![[Lazy training degrades the accuracy of convolutional networks]]

The authors read this as showing that the successes of these architectures are not explained by the lazy regime. The same paper's own two-layer experiment shows the mechanism: lazy training interpolates the data with a small displacement in parameter space and finds none of the true features, and its generalization plateaus at the performance of the linearized model (Section 3.1 of [[chizat2019lazy]]).

**The kernel regime is exact at large width but not everywhere.** The equivalence theorems are for the squared loss and gradient flow, at widths that are polynomials in the sample size, and the constants hide a dependence on the conditioning of the kernel. [[lee2019wide]] report that finite-width networks follow their linearization in practice — the change of the weights scales as $1/\sqrt{n}$ with the width (Figure 1 of [[lee2019wide]]) — but the agreement is measured, not proved, away from the limit.

**The rich end is computed, not understood.** The exact transition is proved for the diagonal linear network, for deep linear networks and for commuting matrix factorization; for these models the small-$\alpha$ limit is $\ell_1$ or nuclear-norm minimization. Beyond them the rich limit is not characterized: the source of the transition result says that its own analysis of the intermediate regime is out of reach even for non-commutative matrix factorization (Section 6 of [[woodworth2020kernel]]), and the still-open conjecture on the rich limit of matrix factorization is cited there. What is proved on the rich side of general neural networks is the mean-field limit ([[Mean-field limit]]) and the maximum-margin direction of separable homogeneous networks ([[Gradient descent on separable data converges to the maximum-margin direction]]), both of which are limits of the dynamics and not a theory of which function is learned.

**The two ends are idealizations.** Every $\alpha > 0$ is intermediate: [[woodworth2020kernel]] find that polynomially large $\alpha$ already suffices to reach the kernel solution but exponentially small $\alpha$ is needed for the sparse one, in the diagonal model of depth two, so the kernel side of the spectrum is wide and the rich side is narrow in $\alpha$; at depth three and above the transition to the rich limit is polynomial instead (Section 5 of [[woodworth2020kernel]]). Standard initializations sit near the edge: with $\alpha \approx 1$ — the standard He initialization — the models in the source's experiments both achieve good test error and are just about to enter the kernel regime (Section 7 of [[woodworth2020kernel]]).

**Where the spectrum shows up.** Grokking is described by [[Grokking as delayed feature learning from a lazy start]] as a run that starts lazy and leaves the regime, the delay controlled by how lazy the start is. The scaling-law models of [[bahri2024explaining]] hold a network only in the large-width limit, where its kernel is the one at initialization; the source itself names the evolution of the kernel during training as the direction its theory leaves to future work (Section 4 of [[bahri2024explaining]]). Both readings depend on the lazy/rich distinction and neither settles it.

## Relation to other ideas

- The [[Neural tangent kernel]] is the kernel of the lazy regime: the object that makes the regime exactly solvable, and the page that collects the results above about it.
- The [[Mean-field limit]] is the infinite-width description of the other end: the scaling in which weights move by amounts of order one and the function evolves nonlinearly. [[chizat2019lazy]] show the two scalings are the two ends of the same family, $m \alpha(m) \to \infty$ lazy and $\alpha(m) = 1/m$ critical (Section 1.2 of [[chizat2019lazy]]).
- [[Lazy training]], planned, will collect the scaling itself: the criterion $\kappa \ll 1$ and the rescaled models of [[chizat2019lazy]]. This page frames the two ends as a spectrum with the implicit bias changing between them; that page is about the lazy end.
- [[Limitations of the kernel regime]], planned, will collect what kernel methods cannot learn: the sample-complexity lower bounds that apply to the lazy regime through the kernel ([[Kernel methods need polynomially many samples in the degree of the target]]).
- [[Learning dynamics of deep linear networks]] describes a regime in which the weights move by amounts that change the learned map — the dynamics of this page's rich end for a network that computes a linear map.
- The implicit bias that the scale selects is a selection among interpolating solutions; see [[Implicit bias of gradient descent]]. The order in which the lazy regime fits the directions of the data is [[Spectral bias]].