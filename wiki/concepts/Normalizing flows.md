---
type: concept
summary: "Invertible networks whose likelihood is exact by the change-of-variables formula."
home: "[[Architectures]]"
prerequisites: []
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> A normalizing flow defines a probability density exactly, not up to a constant, by pushing a simple base density through an invertible differentiable map: the density at a point is the base density at its preimage divided by the absolute Jacobian determinant. A flow with a triangular transformation represents every density that is positive everywhere with differentiable conditional distributions, and no flow represents a density that is positive on more disconnected pieces of space than its base density is.

**Normalizing flows** are generative models whose density is computed by the change of variables. The model is a transformation $T$ of a simple base variable, such as a standard Gaussian, and the density of the model at a point is the density of the base at the point's preimage, divided by the factor by which $T$ stretches volume there. Nothing is approximated: given a fitted $T$, the likelihood of a point is a number computed from $T$, with no unknown normalizing constant, and a sample is one draw from the base passed through $T$. The price is that $T$ must be invertible, so its layers cannot be arbitrary; the constructions of the field are ways of keeping invertibility while making the Jacobian determinant cheap. The review of [[papamakarios2021normalizing]] is the reference for this page, and it describes the construction, the expressive power and the trade-offs of the designs below.

## Intuition

A density is a mass per unit volume, so a transformation that stretches a small neighbourhood of the base space thins the density there and a transformation that contracts it concentrates the density. The absolute Jacobian determinant is exactly the factor of that stretching, and the density of the transformed variable is the base density divided by it. The definition makes this precise, for a transformation that is invertible and differentiable with a differentiable inverse, which is what allows the inverse to be taken and the volumes to be compared ([[papamakarios2021normalizing]], Section 2.1).

![[Normalizing flow]]

The density of the flow is therefore available from the transformation alone, and the quantity that a fit is scored by is its logarithm. This is the property that separates a flow from a model whose density is known only up to a normalizing constant: the log-density of the flow is a number that can be computed, differentiated and compared across models ([[papamakarios2021normalizing]], Sections 2.1 and 2.3.1).

![[Log-density of a normalizing flow]]

Two operations matter, and they are not the same operation. Sampling requires the forward transformation and a draw from the base; evaluating the density requires the inverse transformation and its Jacobian determinant. Which of the two a construction makes cheap is a design choice, and the constructions of the section below differ in it ([[papamakarios2021normalizing]], Section 2.1).

> [!intuition] Why composition is the whole idea
> A composition of invertible differentiable maps is invertible and differentiable, and the determinant of the composition is the product of the determinants of the factors. A flow is therefore built as a chain of simple transformations, each cheap, whose product is expressive. The review calls the chain the trajectory that samples follow and the composition the way to obtain a complex transformation from simple ones ([[papamakarios2021normalizing]], Section 2.1).

## The smallest model that shows it

The smallest nontrivial flow is two-dimensional, with a standard Gaussian base and one coupling layer; the layer has the form that the review gives ([[papamakarios2021normalizing]], Section 3.1.2), and the numbers below are computed from it. Write the base variable as $z = (z_1, z_2)$ and the observed variable as $x = (x_1, x_2)$. A coupling layer with split index $\kappa = 1$, with the identity as the transformer of the first coordinate, which is the common implementation, keeps the first coordinate and transforms the second by a strictly increasing function of it whose parameters depend on the first:

$$x_1 = z_1, \qquad x_2 = \mathrm{e}^{z_1} z_2 + z_1 .$$

![[Coupling layer]]

The transformation is invertible in one step, $z_1 = x_1$ and $z_2 = \mathrm{e}^{-x_1}(x_2 - x_1)$, and its Jacobian is lower triangular with diagonal entries $1$ and $\mathrm{e}^{z_1}$, so its determinant is $\mathrm{e}^{z_1}$. With the standard normal base density $\rho(z_1, z_2) = \frac{1}{2\pi}\exp\bigl(-\frac{z_1^2 + z_2^2}{2}\bigr)$, the density of the flow is

$$q(x_1, x_2) = \frac{1}{2\pi} \exp\left(-\frac{x_1^2}{2} - \frac{\mathrm{e}^{-2x_1}(x_2 - x_1)^2}{2}\right)\mathrm{e}^{-x_1} .$$

This is a density that the base does not have. Conditioned on $x_1$, the second coordinate is Gaussian with mean $x_1$ and variance $\mathrm{e}^{2x_1}$, so the spread of $x_2$ grows exponentially with $x_1$; unconditionally, $x_1$ is standard normal and $x_2$ has variance $\mathbb{E}[\mathrm{e}^{2z_1}] + \operatorname{Var}(z_1) = \mathrm{e}^2 + 1$, against the variance one of a standard normal. A single coupling layer is not a universal transformation, however expressive its conditioner, because each coordinate after the split is transformed with parameters that depend only on the coordinates before the split, so it cannot represent every autoregressive transformation; a flow therefore composes several of these layers, with a permutation of the coordinates between them, so that every coordinate is transformed and every coordinate interacts with the others ([[papamakarios2021normalizing]], Section 3.1.2). The example also shows the two operations of the flow in one line each: a sample is two standard normal draws passed through the map, and a likelihood is the formula above.

## Formal statement

The property that the construction is asked to have is universality: that a flow can represent every density in a class, with no approximation error. The definition makes the class of densities part of the claim.

![[Universal density approximation]]

The first theorem says that the class of flows has the property for every density that is positive everywhere with differentiable conditional distributions, and it does so by a construction: the transformation is built from the conditional cumulative distribution functions of the target.

![[A flow represents any density that is positive everywhere]]

The construction is exact but it is not yet a recipe for a layer that is cheap to evaluate. The next result shows that a composition of coupling layers, the practical building block of the smallest model above, attains the same universality when the layers split off one coordinate at a time.

![[A composition of d coupling layers is a universal density approximator]]

The second family of flows replaces the finite composition by an ordinary differential equation. The transformation is the solution of the equation, its inverse is the same equation integrated backwards, and the cost of the two directions is the same, unlike the asymmetry of an autoregressive flow ([[papamakarios2021normalizing]], Section 4.1).

![[Continuous-time flow]]

For a continuous-time flow the log-determinant of a Jacobian is replaced by the trace of the Jacobian of the velocity field, integrated over the time of the flow. The theorem is the continuous-time change of variables, and it needs only that the velocity field be uniformly Lipschitz in the state and continuous in time, which is the condition under which the equation has a unique solution.

![[The log-density of a continuous-time flow changes at the trace of the Jacobian]]

The two families meet: an Euler step of a continuous-time flow is a residual transformation, and a continuous-time flow is a flow in the sense of the definition, so the exact likelihood of the page applies to both. The review presents the continuous-time construction as the second part of the same subject ([[papamakarios2021normalizing]], Section 4).

## Evidence and limits

The exactness of the likelihood is not an approximation and does not depend on the dimension: it is the change-of-variables identity, and it holds for every flow whose transformation is a diffeomorphism. What the theorems do not give is a statement about a trained model. The representation theorem chooses the transformation for the target, and the review says of its own construction that it "makes no guarantees about the flow's behavior in practice" ([[papamakarios2021normalizing]], Section 3.1). Whether a flow of a given depth and width approximates a given density, and how many samples that takes, is left open by the review, which names the approximation capabilities for finite samples and finite depth as a direction for future work ([[papamakarios2021normalizing]], Section 7).

The positivity condition of the representation theorem cannot be dropped: a flow's transformation is a homeomorphism, so it carries connected components of the support onto connected components, and a density that is positive on more disconnected pieces than the base density is not the density of any flow with that base ([[papamakarios2021normalizing]], Section 5.5).

![[The density of a flow is positive on the same connected components as its base density]]

The review's remedy is to enlarge the model rather than the transformation: a latent variable, or a flow in a space of higher dimension whose extra coordinates are integrated out, can put mass on disconnected pieces, at the cost of an exact likelihood that is no longer available in closed form ([[papamakarios2021normalizing]], Section 5.5).

Two further limits are practical rather than mathematical. A flow's likelihood is exact but its evaluation is not free: the Jacobian determinant of a general transformation costs cubic time in the dimension, and the constructions of the field are chosen so that it costs linear time, by restricting the form of each layer so that its Jacobian determinant is a product of diagonal entries ([[papamakarios2021normalizing]], Section 3). And a deep flow of many transformations, such as the 320 sub-transformations that the review reports for Glow, is an engineering object whose training is stabilized by normalization layers and whose cost is paid in depth ([[papamakarios2021normalizing]], Section 3.4).

## Relation to other ideas

- **Diffusion models.** The deterministic sampler of a diffusion model is a continuous-time flow. The [[Probability flow ODE]] is the ordinary differential equation whose trajectories share the marginal densities of the diffusion process, and because it is deterministic and invertible it gives an exact change of variables and an exact likelihood by the instantaneous change of variables. The flow of this page and that sampler are the same mathematical object with different velocity fields: the velocity of the probability flow is built from the score of the noised data ([[Probability flow ODE]]).
- **Variational inference.** A flow can serve as the approximate posterior of a variational method: the review traces the use of flows in variational inference to the work that introduced them there, and describes the reverse Kullback–Leibler divergence that is minimized ([[papamakarios2021normalizing]], Sections 2.3.2 and 2.4).
- **Residual networks.** A residual transformation that adds to the state a function of the state is invertible when that function is contractive, and its log-determinant is estimated by a power series; the review calls the resulting model a residual flow and notes the resemblance to a residual network ([[papamakarios2021normalizing]], Section 3.3). A residual network does not constrain its residual to be contractive, and the cost of the constraint is that sampling and density evaluation are iterative or approximate.
- **Adversarial training.** A flow need not be trained by likelihood: the review notes that a flow can be the generator of an adversarial model and trained with its losses ([[papamakarios2021normalizing]], Section 2.3.4).
- **What the page does not settle.** The representation theorems are about existence, not about the number of layers or the accuracy of a flow of a given size, and the review names the approximation capabilities of flows at finite sample and finite depth as a direction for future work ([[papamakarios2021normalizing]], Section 7). It also states the dependence of an autoregressive flow on the order of its coordinates as a practical limitation, and the smallest number of coupling layers of a universal flow as an open problem ([[papamakarios2021normalizing]], Sections 3.1.2 and 3.2).