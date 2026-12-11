---
type: concept
summary: How the minibatch noise of stochastic gradient descent biases training towards flatter minima, and how the ratio of learning rate to batch size sets the strength of the bias.
home:
  - "[[Generalization]]"
  - "[[Training dynamics]]"
prerequisites: ["[[Stochastic gradient descent]]", "[[Flatness (definition)]]", "[[Sharpness (definition)]]"]
frameworks: ["[[Stochastic differential equation approximations of SGD]]"]
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> The minibatch noise of stochastic gradient descent keeps the parameters moving around a minimum, and its scale, the learning rate times the number of training examples over the batch size, sets how strongly training is biased towards wide minima over sharp ones, in the models where that has been derived and the experiments where it has been measured.

**Implicit regularization of SGD** is the selection of a minimum by the noise of the minibatch gradient rather than by the value of the loss alone. Two minima can have the same training loss and different widths, and the noise makes training spend more time, and end more often, in the wider one. The effect matters because it is one account of why small-batch training generalizes better than large-batch training at the same training loss, and because it makes the batch size and the learning rate into quantities that change what training selects, not only how fast it runs. The page states the noise scale ([[Noise scale of stochastic gradient descent]]), the stochastic-differential-equation account of how the noise samples minima ([[SGD favours wider minima over narrower ones at a higher noise scale]]), the trade-off between width and expected loss that it implies ([[The expected training loss at the end of SGD is proportional to the ratio of learning rate to batch size times the trace of the Hessian]]), and the measurements of the effect in both directions ([[A higher learning rate to batch size ratio gives flatter minima and better generalization]], [[Large-batch training finds sharper minima than small-batch training]]).

## Intuition

At every step SGD moves against the gradient of a batch, not of the whole training sample. Near a minimum the average gradient is small, but the difference between the batch gradient and the full gradient does not vanish: it keeps pushing the parameters, and the push is easier in directions in which the loss rises slowly. The parameters therefore spend more time near a wide, [[Flatness (definition)|flat]] minimum, where a given displacement costs less loss, than near a narrow one. The size of the push is the noise scale: the learning rate times the number of training examples over the batch size, so it grows with the learning rate and the sample size and falls with the batch size. Doubling the batch halves the variance of the noise, and doubling the learning rate doubles it. A large batch is therefore a low temperature, at which the gradient can settle into a sharp minimum; a small batch or a large learning rate is a high temperature, at which the noise can carry the parameters out of a sharp basin and into a wider one. The account is about where the trajectory spends its time, not about a single step: a finite run need not reach the wider minimum, and the statements below say at which point in the limit they apply.

## The smallest model that shows it

The smallest model has two minima, each a quadratic bowl, with the same loss at the bottom and different curvature. Let the first be the narrow minimum and the second the wide one, so that the Hessian of the first has the larger determinant. The ratio of the probabilities of ending in the two, in the limit of the statement below, is the square root of the ratio of the determinants times the exponential of the difference in the loss over twice the temperature. With equal depths the exponential is one, and the wide minimum is the more likely at every temperature, by the ratio of the widths. If the narrow minimum is the deeper one by a fixed amount, the exponential favours it at a low temperature; as the temperature rises the exponential tends to one and the width factor takes over, so there is a temperature above which the wider minimum is the more likely one. The temperature is the learning rate times the variance of the gradient noise over the batch size, so raising the learning rate or lowering the batch size raises it and moves the model across that threshold.

The scale of the noise is a quantity of its own:

![[Noise scale of stochastic gradient descent]]

The ratio of the probabilities of two minima follows from the stationary distribution of the stochastic differential equation:

![[SGD favours wider minima over narrower ones at a higher noise scale]]

## Formal statement

The theory makes the trade-off between width and loss quantitative. Under the quadratic approximation of the loss around a minimum of zero loss, and with the gradient covariance equal to the Hessian, the stationary distribution of the stochastic differential equation has a closed-form expected loss:

![[The expected training loss at the end of SGD is proportional to the ratio of learning rate to batch size times the trace of the Hessian]]

The expected loss is the ratio of the learning rate to the batch size times a quarter of the trace of the Hessian, and the trace is the source's measure of the width: a smaller trace is a wider minimum. At a fixed ratio, a wider minimum therefore has a lower expected loss, and the ratio of the expected loss to the trace is a quarter of the ratio itself. Read the other way, the ratio is the price, in units of the trace, that the trajectory pays for the width it explores: raising the ratio raises the expected loss at the same width, and lowering it lets the gradient settle into a narrower minimum. The statement assumes the quadratic bowl, the equality of the gradient covariance and the Hessian, a constant learning rate and the limit of infinite time; it assumes nothing about the target, the architecture or the initialization. The data enters only through the assumption that the gradient covariance over the training sample equals the Hessian. The Gibbs–Boltzmann statement does not use the quadratic bowl or the equality of the covariance and the Hessian: it assumes an isotropic gradient covariance instead, and adds a small noise scale and a loss that grows without bound at infinity; it is the one that turns the width into a probability.

## Evidence and limits

The effect has been measured in both directions. On a grid of learning rates and batch sizes, the ratio is varied on one architecture and one dataset:

![[A higher learning rate to batch size ratio gives flatter minima and better generalization]]

And with the batch size alone varied, large batches are compared with small ones:

![[Large-batch training finds sharper minima than small-batch training]]

The two measurements agree in direction: a higher ratio, whether through a larger learning rate or a smaller batch, goes with a flatter endpoint, and a large batch goes with a sharper one. Neither is a proof. The first is a correlation over a grid of hyperparameters on 4-layer networks on [[Fashion-MNIST]]; the second compares two batch sizes with Adam on two convolutional networks on CIFAR-10, and its sharpness is the paper's neighbourhood metric rather than the largest Hessian eigenvalue. The theory is heuristic: the quadratic bowl and the equality of the covariance and the Hessian are assumptions, and the isotropic case is one the source itself calls too restrictive to transfer directly to practice.

Two further limits belong to the page. The first is that the ratio is not a free parameter at every scale: [[jastrzebski2018three]] report that the equivalence of runs with the same ratio breaks down when the learning rate and the batch size are scaled up too far, which is where the discretization error grows with the learning rate and the central limit theorem behind the noise model breaks down for a large batch and a small dataset (Section 3.5). The second is that the [[Sharpness (definition)|sharpness]] of a minimum is not invariant to the parametrization of the network, which is the objection that [[dinh2017sharp]] raise to reading a minimum's sharpness as a property of the function it computes; the hypothesis that flat minima generalize better, and the objections to it, are on [[Flat minima]].

## Relation to other ideas

- [[Implicit bias of gradient descent]] is the selection among minimizers by the path of the algorithm, without minibatch noise; this page is the selection by that noise.
- [[SGD noise]] is the structure of the noise itself: its scale, its covariance and its dependence on the loss. The noise scale here is the single number that the theory keeps from it.
- [[Batch size and learning rate scaling]] is the ratio as a practical rule, and the schedules that keep it fixed or change it during training.
- [[Stochastic differential equation approximations of SGD]] is the approximation that the derivations rest on, and the conditions under which it is valid.
- [[Flat minima]] is the hypothesis that wide minima generalize better, and the evidence for and against it; [[Sharpness-aware minimization]] is the explicit search for flat regions that the hypothesis motivates.
- [[Edge of stability]] is the sharpness dynamics of full-batch training, where the noise scale is zero and the sharpness rises to the stability threshold instead of being selected by noise.

What is open is a proof for deep networks. [[keskar2016large]] state as an open question whether one can prove that large-batch methods typically converge to sharp minimizers, and the derivations here are for a quadratic approximation of the loss rather than for a network's loss surface (Section 4).
