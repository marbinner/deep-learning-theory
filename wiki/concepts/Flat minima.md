---
type: concept
summary: The hypothesis that minima of the training loss in wide, flat basins generalize better than sharp ones, the measurements for it, and the objection that sharpness depends on the parametrization.
home: "[[Generalization]]"
prerequisites: ["[[Gradient descent]]", "[[Sharpness]]"]
frameworks: []
models: []
explains: []
status: contested
review: draft
---

> [!claim]
> The flat-minima hypothesis holds that a minimum of the training loss around which the loss rises slowly generalizes better than a sharp one. The evidence that a flatter minimum generalizes better is a measured correlation between batch size, the sharpness of the final solution and its test accuracy, not a theorem; a bound relates the test loss to the worst training loss in a neighbourhood, but it does not compare minima. A rectified network, moreover, can be rescaled so that a minimum becomes arbitrarily sharp while the function it computes, and so its generalization, stays the same.

**Flat minima** are minima of the training loss in wide basins, where the loss rises only slowly as the parameters move away, as opposed to **sharp minima**, in narrow basins where it rises quickly. The flat-minima hypothesis is that a flatter minimum generalizes better. It is a standing explanation of why overparameterized networks generalize at all: [[keskar2016large]] introduces its measurements as support for a view already in the literature, and [[dinh2017sharp]] describes it as gaining popularity. What supports it is a correlation measured on trained networks, chiefly that large-batch training ends at sharper minima and at lower test accuracy than small-batch training ([[keskar2016large]]); a bound of [[foret2021sharpness]] relates the test loss to the worst training loss in a neighbourhood, but it compares no two minima. The objection is that the sharpness of a minimum is not a property of the function the network computes: rescaling the weights of a rectified network changes it without changing the function ([[dinh2017sharp]]). What is at stake is whether a geometric property of the loss surface can explain generalization, or whether it is an artefact of the parametrization.

> [!contested]
> The hypothesis is supported by the correlation that [[keskar2016large]] measures between batch size, sharpness and test accuracy, and it is objected to by [[dinh2017sharp]], who show that the sharpness of a minimum of a rectified network can be changed arbitrarily by a rescaling that leaves the function unchanged. The wiki records no result that settles the question either way: the observation of [[Large-batch training ends at sharper minima than small-batch training]] is a correlation across batch sizes, and the theorems of [[dinh2017sharp]] are about the dependence of sharpness on the parametrization, not about generalization.

## Intuition

A minimum is [[Flatness (definition)|flat]] when the loss varies slowly in a relatively large neighbourhood of it, and sharp when it increases rapidly in a small neighbourhood. The notion is comparative and needs a measure, and the literature uses several. The **volume** of the region around a minimum on which the loss stays within a tolerance is one ([[dinh2017sharp]], Definition 1). The **largest eigenvalue of the Hessian** is another, the [[Sharpness (definition)|sharpness]] as this wiki defines it. The **largest increase of the loss over a bounded neighbourhood**, normalised by one plus the loss at the point, is the [[Neighborhood loss sharpness (definition)|neighbourhood loss sharpness]] that [[keskar2016large]] proposes because computing Hessian eigenvalues is prohibitive for a deep network. The three are different quantities, and the sources on this page do not use the same one.

Two arguments connect flatness to generalization. The first is robustness: if the loss is nearly constant in a neighbourhood of the solution, then a perturbation of the parameters of the size that the neighbourhood fixes changes the predictions, and the test loss, by little. [[dinh2017sharp]] states that all the works it reviews rely on this robustness to low precision arithmetic or noise in the parameter space. The second is description length: a flat minimum can be specified with lower precision than a sharp one, so it needs fewer bits to describe, and [[keskar2016large]] cites the minimum description length principle, under which models that need fewer bits generalize better. The same paper notes the Bayesian view of learning as an alternative route. A bound of [[foret2021sharpness]] relates the test loss of a parameter vector to the worst training loss in a neighbourhood of it.

## The smallest model that shows it

The smallest setting in which the volume measure can be computed is a loss with two minima of equal value. The original note [[The volume of a quadratic well within a tolerance]] computes, for a quadratic loss with a positive definite Hessian, that the region within a tolerance of the minimum is an interval in one dimension and an ellipsoid in $p$ dimensions, and gives its volume in closed form; the site lists it under research on this topic. The measure is the volume $\varepsilon$-flatness of [[dinh2017sharp]], Definition 1, and the comparison of two minima of equal value is the one the hypothesis needs.

The same model shows where the measure fails. For a rectified network it does not even rank minima: [[dinh2017sharp]] prove that the region of almost constant loss around every minimum whose two weight matrices are not zero has infinite volume, as the theorem below states, so those minima are equally flat under the measure.

![[A rectified network minimum has an infinite region of almost constant loss]]

The flat direction that makes the volume infinite is the rescaling symmetry of the network: multiplying the first layer's weights by a factor and dividing the second layer's by it leaves the function unchanged. The symmetry is not a peculiarity of the volume measure. It also makes the spectral norm of the Hessian arbitrarily large at an observationally equivalent parameter, which is the objection of [[dinh2017sharp]] in its sharpest form.

![[A rectified network minimum can be made arbitrarily sharp by rescaling its weights]]

## Formal statement

The property that the hypothesis is about is stated first, with the measures that [[keskar2016large]] uses.

![[Flatness (definition)]]

![[Neighborhood loss sharpness (definition)]]

The measurement that supports the hypothesis is a comparison of large-batch and small-batch training. [[keskar2016large]] train four convolutional networks on CIFAR-10 and CIFAR-100 with both, and report that the large-batch solutions have a neighbourhood loss sharpness one to two orders of magnitude larger and a lower test accuracy on every configuration.

![[Large-batch training ends at sharper minima than small-batch training]]

The objection is a theorem of [[dinh2017sharp]] about the geometry of rectified networks. At a minimum whose Hessian is not zero, a rescaling that leaves the function unchanged can make the spectral norm of the Hessian as large as one likes, so a ranking of minima by sharpness is not a ranking of the functions they compute.

![[A rectified network minimum can be made arbitrarily sharp by rescaling its weights]]

A bound of [[foret2021sharpness]] in the other direction relates the test loss of a parameter vector to the worst training loss in a neighbourhood of it, which is what motivates minimizing that worst loss rather than the loss at the point.

![[A generalization bound bounds the test loss by the neighbourhood training loss]]

## Evidence and limits

- **What is measured.** [[keskar2016large]] compares the final solutions of large-batch and small-batch training on AlexNet- and VGG-style convolutional networks on CIFAR-10 and CIFAR-100, with Adam, a batch of a tenth of the training set against a batch of 256, and five runs from random starts. The test accuracy is lower for the large batch on every configuration, and the neighbourhood loss sharpness is one to two orders of magnitude larger, both in the full space and in a random subspace of dimension 100. The source also reports a batch-size threshold beyond which the test accuracy drops and the rise of the sharpness slows (Section 3).
- **What the measurement does not show.** The comparison is between final solutions of two algorithms, and the source presents the sharpness as the explanation of the accuracy gap, on numerical evidence. It lists the question of whether large-batch methods typically converge to sharp minima as open (Section 4), and it says that its sharp minimizers rise steeply only along a small subspace, about $5\%$ of the space, while being relatively flat in most other directions.
- **The objection.** [[dinh2017sharp]] show that for a rectified network the rescaling that leaves the function unchanged can make the spectral norm of the Hessian arbitrarily large, and that the volume of the region of almost constant loss is infinite at every minimum whose two weight matrices are not zero. The paper concludes that the correlation between the geometry of parameter space and generalization is meaningless unless the parametrization is specified. It does not show that flatness never relates to generalization, and it does not measure the generalization of the rescaled parameters, which compute the same function.
- **The bound.** The bound of [[foret2021sharpness]] controls the test loss of a single parameter vector by the maximum training loss over a ball around it plus a term in the magnitude of the vector, under a condition on the test loss under a Gaussian perturbation. It is a property of the point and its neighbourhood, not a statement that a smaller sharpness causes a smaller test error, and the paper uses it to motivate [[Sharpness-aware minimization]] rather than to test the flat-minima hypothesis. The paper reports that its algorithm finds minima with a smaller largest Hessian eigenvalue and improves test accuracy on the benchmarks it studies.
- **A different quantity.** The sharpness at the centre of [[Edge of stability]] and [[Progressive sharpening]] is the largest eigenvalue of the Hessian. The flat-minima hypothesis is about that quantity where a source uses it; the sources here use the neighbourhood measure ([[keskar2016large]]), the volume ([[dinh2017sharp]]) or the Hessian spectrum ([[dinh2017sharp]], [[foret2021sharpness]]).

## Relation to other ideas

The hypothesis is one of several attempts to explain generalization from the geometry of the solution; [[Generalization puzzle]] sets it beside the others. One of its measures, the largest eigenvalue of the Hessian, is the subject of [[Sharpness]]: it is the quantity in which the stability threshold of [[Gradient descent (definition)|gradient descent]] is stated, and the neighbourhood maximum is the quantity that [[keskar2016large]] measures. The two are different quantities, and a statement about one is not a statement about the other.

The flat directions that make a minimum flat are the orbits of the symmetries of the loss, which [[Symmetries of the loss landscape]] and [[Rescaling symmetry]] describe: a continuous symmetry carries a minimum to a continuum of minima of the same value. [[dinh2017sharp]] uses the rescaling symmetry for the opposite purpose, to show that the sharpness of a minimum is not a property of the function it computes.

The hypothesis motivates [[Sharpness-aware minimization]], which minimizes the maximum training loss over a neighbourhood of the parameters rather than the loss at the point ([[foret2021sharpness]]), and it is connected to the [[PAC-Bayes bounds]] through the same bound, which controls the test loss by the worst training loss in a neighbourhood. [[Implicit regularization of SGD]] is the other side of the same question: whether the noise of stochastic gradient descent biases training towards flatter solutions, which [[keskar2016large]] proposes as the explanation of why small-batch training finds them. Whether a flat minimum generalizes better, in a given parametrization and for a given architecture, is left open by the sources on this page.
