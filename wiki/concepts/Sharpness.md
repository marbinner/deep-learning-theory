---
type: concept
summary: "Measures of curvature at a solution, chiefly the largest eigenvalue of the Hessian."
home: "[[Optimization]]"
prerequisites: ["[[Gradient descent]]"]
frameworks: []
models: []
explains: ["[[Edge of stability]]", "[[Progressive sharpening]]"]
status: partial
review: draft
image: edge-of-stability-sharpness
---

> [!claim]
> The sharpness of a point of parameter space is the largest eigenvalue of the Hessian of the training loss there, and it is the quantity that decides whether a step of gradient descent stays stable: above the value $2/\eta$ the step diverges along the top eigenvector, and full-batch training carries the sharpness to that value and keeps it hovering at or just above it.

**Sharpness** is the largest eigenvalue $\lambda_{\max}(H)$ of the Hessian $H$ of the training objective at a point $\theta$ of parameter space, the curvature of the loss in its direction of steepest curvature. The name is used across the literature for several quantities — a neighbourhood maximum of the loss, the trace or the spectral norm of the Hessian, a volume of flatness — and this wiki uses the one of [[cohen2021gradient]], the largest eigenvalue of the Hessian of the training loss, which is the quantity the step size of a gradient method has to respect. [[cohen2021gradient]] report two empirical phenomena. In the first, [[Progressive sharpening]], so long as the sharpness is below $2/\eta$ it tends to rise. In the second, the [[Edge of stability|edge of stability]], once the sharpness crosses $2/\eta$ it hovers right at or just above that value while the training loss behaves non-monotonically over short timescales yet still decreases over long timescales. The paper does not claim the sharpness is related to generalization; the connection between a small sharpness and better generalization is the hypothesis of [[Flat minima]], and [[dinh2017sharp]] object that the sharpness of a minimum is not a property of the function it computes.

## Intuition

The Hessian $H(\theta) = \nabla_\theta^2 \mathcal{L}(\theta)$ is the matrix of second derivatives of the loss at $\theta$. Its eigenvalues are the curvatures of the loss along mutually orthogonal directions, and its largest eigenvalue $\lambda_{\max}(H)$ is the curvature in the direction in which the loss curves most steeply. A point with a large sharpness is one where the loss rises quickly if the parameters are moved in that direction; a point with a small sharpness is flat in its steepest direction.

The sharpness enters optimization through the step size. A step of [[Gradient descent (definition)|gradient descent]] of size $\eta$ moves the parameters against the gradient, and the loss decreases at that step only if the step is small enough for the curvature not to overshoot. On a quadratic objective the calculation is exact: along an eigenvector of the Hessian with eigenvalue $a_i$, the coordinate evolves by the factor $1 - \eta a_i$, which stays inside the unit circle — and so the coordinate converges — only when $a_i < 2/\eta$. Above that value the coordinate oscillates with growing amplitude, and the iterates diverge along that eigenvector. The value $2/\eta$ is therefore the stability threshold, and the sharpness is the quantity compared with it.

The sharpness also enters the question of generalization through the idea of a flat minimum. A minimum is [[Flatness (definition)|flat]] if the loss rises only slowly under a perturbation of the parameters, and sharp if it rises quickly; the hypothesis that flat minima generalize better is supported empirically by [[keskar2016large]], which traces the sharp and flat notion to Hochreiter and Schmidhuber. The sharpness is one measure of this flatness — the largest eigenvalue of the Hessian — but it is not the only one, and the sources do not always mean the same quantity. [[keskar2016large]] propose a computable neighbourhood measure of sharpness because the computation of the Hessian eigenvalues is prohibitive in deep learning applications, and [[dinh2017sharp]] show that the sharpness of a minimum can be changed by rescaling the weights of the network without changing the function it computes, so that the sharpness of a minimum is not a property of the function alone.

## The smallest model that shows it

The smallest model in which the threshold is exact is a quadratic objective. Let the loss be

$$\mathcal{L}(\theta) = \frac{1}{2}\theta^\top A\theta + r^\top\theta + c ,$$

with $A$ a symmetric matrix. In the coordinate system of the eigenvectors of $A$ the coordinates evolve independently, each by the factor $1 - \eta a_i$ where $a_i$ is its eigenvalue, and gradient descent converges along every coordinate exactly when $a_i < 2/\eta$. The statement below is the proposition of [[cohen2021gradient]] that makes this precise.

![[Gradient descent diverges on a quadratic above the stability threshold]]

The same threshold appears in a trained network, not only in a quadratic. [[cohen2021gradient]] report that full-batch gradient descent on neural network objectives raises the sharpness to $2/\eta$ and then keeps it there, the [[Edge of stability]], and that before reaching it the sharpness tends to rise, the [[Progressive sharpening]]. The figure at the top of the page shows both in a small network: with a learning rate small enough to stay stable the sharpness keeps rising, and with larger learning rates it rises past $2/\eta$ and then hovers around it.

## Formal statement

The sharpness is defined in its own note, with the passage of [[cohen2021gradient]] in which the source fixes the meaning of the word.

![[Sharpness (definition)]]

The stability of a step is governed by the sharpness through the threshold $2/\eta$. The condition that the sharpness stays below this threshold is what the classical analyses of gradient descent rely on, directly or through $L$-smoothness, and [[cohen2021gradient]] report that it is violated in practice.

![[Sharpness below the stability threshold]]

The rise of the sharpness towards the threshold is [[Progressive sharpening]], reported empirically across architectures and tasks; [[li2022analyzing]] prove it for a two-layer fully connected linear network under assumptions on the data spectrum and the labels, and only up to the first time the deviation becomes small or the sharpness reaches $1/\eta$.

![[Sharpness rises throughout gradient descent training on CIFAR-10]]

![[The sharpness of a two-layer linear network rises under gradient descent]]

At the threshold the loss stops falling at every step but keeps falling over long timescales; the behaviour is stated in full in the note below, and the phenomenon is the subject of [[Edge of stability]].

![[Full-batch gradient descent reaches the edge of stability]]

Two further results describe what happens at and above the threshold. [[ahn2022understanding]] prove that, if every stationary point in a region has either a negative smallest or a largest Hessian eigenvalue above $2/\eta$, then gradient descent initialized outside a measure-zero set does not converge to any stationary point in that region. [[arora2022understanding]] prove that normalized gradient descent, perturbed by noise and under assumptions on the loss and on its initialization, tracks a flow on the manifold of minimizers that decreases the largest Hessian eigenvalue, with high probability and only as long as that flow exists.

![[Gradient descent cannot converge above the stability threshold]]

![[Normalized gradient descent at the edge of stability reduces the sharpness]]

The sharpness is a function of the point at which the Hessian is evaluated, and at a point where the largest eigenvalue is unique it is differentiable, with its gradient the third derivative of the loss along the top eigenvector. [[damian2023self]] call this identity their key insight: the missing term in the Taylor expansion of the gradient after diverging in the top-eigenvector direction equals the gradient of the sharpness. The paper states it as Lemma 2 without a proof and uses it again in the proof of Lemma 12.

![[Gradient of the sharpness is the third derivative along the top eigenvector]]

## Evidence and limits

- **What is measured.** The sharpness as largest Hessian eigenvalue is measured by [[cohen2021gradient]] across fully connected, convolutional, ResNet and VGG networks on image classification, language modelling, synthetic regression and Gaussian data, and by [[ghorbani2019investigation]] and [[papyan2018full]] through the bulk and outliers of the Hessian spectrum. Each paper reports what it measured; this page does not add a general claim about where the measurements are made.
- **What is not claimed.** [[cohen2021gradient]] state that they do not claim the sharpness is related to generalization. The connection between a small sharpness and better generalization is the hypothesis of [[Flat minima]], supported empirically by [[keskar2016large]] and objected to by [[dinh2017sharp]]; [[foret2021sharpness]] is motivated by the connection but does not test it. Whether the two are the same question is left open here, and this page keeps the two apart.
- **The sharpness is not a property of the function.** [[dinh2017sharp]] show that for a rectified network a minimum can be made arbitrarily sharp in the neighbourhood-loss measure when the parametrization is also allowed to change, by rescaling its weights without changing the function it computes, so that a ranking of minima by sharpness is not invariant to reparametrization; within the rectified-network section the paper proves only that the full-space measure can be made high. As [[dinh2017sharp]] put it, the correlation between the geometry of parameter space and generalization is meaningless unless the parametrization is specified.
- **The threshold is for full-batch gradient descent.** [[cohen2021gradient]] report that stochastic gradient descent does not settle at a fixed sharpness in the same way, and the edge of stability is stated for the full-batch case and its gradient-flow limit.
- **The quantity varies with the loss.** This page's own observation: the sharpness depends on the factor in front of the loss and on the loss itself, so a comparison of sharpness across objectives has to fix the objective. [[dinh2017sharp]] make the same point for the parameterization: rescaling the weights of one layer by a factor and of the next by its inverse transforms the Hessian by that factor squared in each block.

## Relation to other ideas

The sharpness is the quantity at the centre of [[Edge of stability]] and [[Progressive sharpening]], the two phenomena that describe what full-batch training does with it. It is the largest eigenvalue of the operator whose spectrum [[Hessian spectrum]] describes. [[papyan2018full]] confirm that the Hessian spectrum has a bulk-and-outliers structure at the scale of modern networks, and [[ghorbani2019investigation]] report that with batch normalization the largest eigenvalue tends not to deviate from the bulk, while without it the outliers grow much larger and further from the bulk. The step size that respects the sharpness is the step size of [[Gradient descent (definition)|gradient descent]]; [[cohen2021gradient]] note that many convergence analyses assume $L$-smoothness, a bound on the sharpness along the trajectory, and that at the edge of stability this condition is violated.

The sharpness is one measure of the flatness of a minimum, the property that [[Flat minima]] concerns. [[keskar2016large]] propose a computable neighbourhood measure of sharpness, [[Neighborhood loss sharpness (definition)]], because the computation of the Hessian eigenvalues is prohibitive in deep learning applications, and [[foret2021sharpness]] turn the idea into an algorithm, [[Sharpness-aware minimization]], that minimizes the maximum training loss over a neighbourhood of the parameters. The generalization bound that motivates that algorithm is stated below.

![[A generalization bound bounds the test loss by the neighbourhood training loss]]

The objection to reading flatness as the cause of good generalization is [[dinh2017sharp]]: the sharpness of a minimum is not a property of the function the minimum computes, and so is a less relevant measure of how well the function generalizes. [[foret2021sharpness]] are motivated by the connection between the sharpness of the loss landscape and generalization, and turn it into an algorithm; the flat-minima hypothesis itself is the subject of [[Flat minima]].