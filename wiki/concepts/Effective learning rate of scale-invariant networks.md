---
type: concept
summary: In a network whose output does not change when a layer's weights are rescaled, the norm of the weights sets the effective learning rate, and weight decay and gradient noise settle the norm at an equilibrium.
home: "[[Training dynamics]]"
prerequisites: ["[[Weight decay]]", "[[Normalization layers]]"]
status: partial
review: draft
---

> [!claim]
> When a layer's output is unchanged by a positive rescaling of its weights, the direction of the weights is updated at a rate divided by their squared norm. Weight decay shrinks that norm and so raises the effective learning rate, and under stochastic gradient descent the norm settles at an equilibrium set by the learning rate, the decay strength and the gradient noise.

**Effective learning rate of scale-invariant networks** is the rate at which training moves the part of the weights that matters for the function the network computes, when a normalization layer makes the output independent of the scale of those weights. In a network with [[Batch normalization (definition)|batch normalization]], [[Layer normalization (definition)|layer normalization]] or [[Weight normalization]], scaling a layer's weights by a positive constant leaves its output unchanged, so the loss cannot depend on the norm of the weights ([[vanlaarhoven2017l2]], Section 2; [[zhang2019three]], Section 4.1). The norm nevertheless enters every gradient step: the gradient scales inversely with the norm, so the normalized direction of the weights is updated with the learning rate divided by the squared norm. The result is that on these scale-invariant layers [[Weight decay]] acts not by making the function simpler but by setting the scale of the weights, and therefore the effective learning rate ([[vanlaarhoven2017l2]], Section 3.1; [[zhang2019three]], Section 4.1). [[wan2021spherical]] analyses how the norm approaches the value at which the shrink from the decay balances the growth from gradient noise, and the experiments of [[zhang2019three]] measure how much of the benefit of weight decay in batch-normalized image classifiers is reproduced by matching that effective learning rate.

## Intuition

Divide the weight vector $v$ of a scale-invariant layer into a radius $\lVert v \rVert$ and a direction $\hat v = v / \lVert v \rVert$. The function computes the same value along the whole ray, so only the direction changes what the network does. The loss, as a function of those coordinates, does not depend on the radius ([[wan2021spherical]], Section 3; [[vanlaarhoven2017l2]], Section 3.1).

The gradient inherits that independence. Differentiating along the ray gives a gradient perpendicular to the weights, and because the loss is constant under $v \mapsto \alpha v$, the gradient at scale $\alpha$ is the gradient at unit scale divided by $\alpha$: its size falls as the weights grow, and its size grows as the weights shrink ([[vanlaarhoven2017l2]], Section 3; [[wan2021spherical]], Section 3). A [[Stochastic gradient descent (definition)|stochastic gradient descent]] step on the normalized weights is therefore the same step with learning rate $\eta / \lVert v \rVert^2$, where $\eta$ is the learning rate in the parameters. Halve the norm and the same loss change turns the direction four times as far.

Two forces move the radius. A step along the gradient is perpendicular to the weights, so its second-order effect increases the squared norm by the squared length of the step; it can only push the radius out ([[wan2021spherical]], Section 3). Weight decay multiplies the weights by a factor below one and pulls the radius in. At a large radius the decay wins and the norm falls; at a small radius the gradient term wins and the norm rises. The balance is the equilibrium weight norm, and as the norm settles the effective learning rate settles with it ([[vanlaarhoven2017l2]], Section 4; [[wan2021spherical]], Section 4). Without weight decay the gradient term only increases the norm: [[vanlaarhoven2017l2]] says the weights can grow unbounded and the effective learning rate goes to zero (Section 3.1), and [[wan2021spherical]] reports that [[zhang2019three]] states the potential risk that training without weight decay converges to a stationary point by reducing the effective learning rate through an increasing weight norm rather than by reducing the loss (Section 3).

## The smallest model that shows it

Take one normalized unit with input $x \in \mathbb{R}^2$ and weight vector $v \in \mathbb{R}^2$, computing $\varphi\bigl(\langle v, x \rangle / \lVert v \rVert\bigr)$ for an activation $\varphi$. Its output depends on the direction of $v$ and not on its norm, so its loss $\mathcal{L}$ satisfies $\mathcal{L}(\alpha v) = \mathcal{L}(v)$ for every $\alpha > 0$ (compare [[vanlaarhoven2017l2]], Section 2, and [[wan2021spherical]], Section 1).

Write $v = \alpha \hat v$ with $\alpha = \lVert v \rVert$ and $\lVert \hat v \rVert = 1$. Differentiating the identity $\mathcal{L}(\alpha \hat v) = \mathcal{L}(\hat v)$ gives $\nabla_v \mathcal{L}(\alpha \hat v) = \alpha^{-1} \nabla_{\hat v} \mathcal{L}(\hat v)$. One step of stochastic gradient descent with weight decay of strength $\lambda$ and learning rate $\eta$ is

$$v^+ = (1 - \eta\lambda)\,v - \eta\,\nabla_v \mathcal{L}(v).$$

Dividing by $\alpha$ gives the update of the direction,

$$\hat v^+ = (1 - \eta\lambda)\,\hat v - \frac{\eta}{\alpha^2}\,\nabla_{\hat v} \mathcal{L}(\hat v).$$

The direction sees the learning rate $\eta / \alpha^2 = \eta / \lVert v \rVert^2$: that is the [[Effective learning rate of a scale-invariant layer|effective learning rate]] that [[Weight decay raises the effective learning rate of a scale-invariant layer]] states for one step ([[vanlaarhoven2017l2]], Section 3.1; [[zhang2019three]], Equation 9). Weight decay shrinks $\alpha$ and so raises it.

The norm itself follows from the same step. Because the gradient is perpendicular to $v$ ([[wan2021spherical]], Section 3), the update of the squared norm has the form

$$\lVert v^+ \rVert^2 \approx (1 - \eta\lambda)^2 \lVert v \rVert^2 + \frac{\eta^2}{\lVert v \rVert^2}\,\lVert \tilde g \rVert^2,$$

where $\tilde g = \lVert v \rVert \nabla_v \mathcal{L}(v)$ is the gradient at the weight scaled to unit norm. In equilibrium the two terms balance, and for a fixed value of $\lVert \tilde g \rVert^2$ the balance is at $\lVert v \rVert^2 \propto \sqrt{\eta/\lambda}$. [[vanlaarhoven2017l2]] makes this calculation under a Gaussian model of the stochastic gradients (Section 4), and [[wan2021spherical]] turns it into a convergence theorem under assumptions on the moments of $\lVert \tilde g \rVert^2$ (Theorem 1).

> [!example]
> In the same one-unit model with $\eta = 0.1$ and $\lambda = 10^{-3}$, a direction step of size $\eta/\lVert v \rVert^2$ is a thousand times smaller when $\lVert v \rVert = 100$ than when $\lVert v \rVert = \sqrt{10}$, although the function the unit computes is the same in both cases.

## Formal statement

The definition isolates the rate at which the normalized weights move.

![[Effective learning rate of a scale-invariant layer]]

The exact one-step identity for stochastic gradient descent with weight decay, and for momentum, is the next statement.

![[Weight decay raises the effective learning rate of a scale-invariant layer]]

The scale of the weights is not fixed by the function, so it evolves during training. Under the assumption that the squared norm of the unit gradient has a locally constant conditional mean, a bounded conditional variance and a positive lower bound, the squared weight norm converges in mean square to the equilibrium value.

![[Weight norm converges to its equilibrium under SGD with weight decay]]

The equilibrium norm is the fixed point of that balance.

![[Equilibrium weight norm of a scale-invariant layer]]

The assumption on the unit gradient is over the trajectory rather than over the data or the architecture; [[Unit gradient norm has a locally constant mean and bounded variance]] states it. In the source, the moment conditions are checked for a layer of ResNet50 trained on ImageNet with a fixed learning rate, and the paper states the analogous theorem for stochastic gradient descent with momentum ([[wan2021spherical]], Theorem 2 and Section 5.1).

## Evidence and limits

In experiments with convolutional networks that use batch normalization, weight decay applied to the batch-normalized layers accounts for most of its generalization benefit, and rescaling the weights of a network trained without decay to match the norms of a decayed one closes almost the entire gap ([[zhang2019three]], Section 4.1).

![[Weight decay in a batch-normalized network acts through the effective learning rate]]

The same paper also measures the effective learning rate of the first layer of ResNet32 on CIFAR-100 over training: without weight decay the effective learning rate falls quickly as the weight norm grows, while with weight decay it stays roughly constant within each learning-rate stage ([[zhang2019three]], Section 4.1 and Figure 3). [[vanlaarhoven2017l2]] reports the predicted dependence of the weight norm on the learning rate and the decay strength for Nesterov momentum and Adam on CIFAR-10, that the test error is roughly constant along curves of constant effective learning rate, and that normalizing the weights after every step almost removes the effect of the decay strength (Section 6).

The statement of this page has several limits. The identity is an algebraic one-step statement about one layer; it says what an update does to the normalized weights and not that the resulting function generalizes better, and [[zhang2019three]] finds that with K-FAC a batch-normalized network gains from weight decay through a smaller effective damping rather than through the effective learning rate (Section 4.3). The convergence theorem assumes a scale-invariant loss and the moment bounds on the unit gradient; it says the norm reaches its equilibrium at a linear rate and does not require the loss to have decreased, so it is not a convergence statement for optimization ([[wan2021spherical]], Section 4 and Appendix B.1). Experiments reported in the cited sections are on convolutional vision models (image classification on CIFAR-10, CIFAR-100 and ImageNet, and detection and segmentation on MSCOCO; [[vanlaarhoven2017l2]], Section 6; [[zhang2019three]], Section 3; [[wan2021spherical]], Section 5); [[zhang2019three]], Section 4.2 also reports experiments with fully connected networks on MNIST; none of the sources reports transformer or language-model experiments; [[wan2021spherical]] leaves the theoretical analysis of the adjusted momentum quantity to future work, and its proof that the angular update (the angle between successive weight vectors) converges to a value set by the hyperparameters assumes zero variance of the squared unit gradient norm for SGD and of the adjusted momentum quantity for momentum SGD (Section 4 and Theorem 3). [[vanlaarhoven2017l2]] says that it knows of no first-order method that fully removes the dependence of the effective learning rate on the weight scale, apart from fixing the norm of the weights directly (Section 7).

## Relation to other ideas

**Weight decay and normalization.** The invariance that makes the penalty ineffective is described on [[Normalization layers]], and the interaction with the penalty on [[Weight decay]], where [[Weight decay raises the effective learning rate of a scale-invariant layer]] and [[Weight decay in a batch-normalized network acts through the effective learning rate]] are embedded. A network with [[Weight normalization]] also has a scale-invariant weight, and [[vanlaarhoven2017l2]] distinguishes its weight-normalizing update, which rescales the weights to unit norm after every step, from Weight Normalization, in which the norm enters the gradient and is not fixed (Section 5.5).

**Optimizers other than stochastic gradient descent.** [[vanlaarhoven2017l2]] derives $\eta / \lVert v \rVert$ for RMSProp and Adam, and states that the dependence on the weight norm is only partially removed, while second-order methods such as Newton's method have effective learning rate $\eta$ (Section 5 and Table 1). That is one reason the choice of optimizer changes how a normalized network interacts with weight decay.

**Trajectory and stability.** Because the effective learning rate changes as the norm evolves, the two are coupled: [[wan2021spherical]] proves the convergence of the weight norm at rate $1 - 4\lambda\eta$ for stochastic gradient descent, and notes that after a learning-rate drop the norm takes time to reach its new equilibrium (Section 5.2 and Corollary 3.1). The relation between the effective learning rate and the stability threshold of gradient descent on a scale-invariant loss is the subject of [[Edge of stability]], and the choice of solution when the scaling symmetry is not fixed is discussed under [[Implicit bias beyond homogeneous models]].
