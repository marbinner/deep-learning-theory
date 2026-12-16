---
type: concept
summary: "How the posterior kernel of a Bayesian network adapts to the data at finite width, exactly and in the limits of large width and of width proportional to sample size."
home: "[[Feature learning]]"
prerequisites: ["[[Gaussian processes]]", "[[Kernel methods]]"]
frameworks: ["[[Infinite-width limits]]", "[[Bayesian deep learning]]"]
models: ["[[Deep linear network]]"]
explains: []
status: partial
review: draft
---

> [!claim]
> At finite width the kernel that a Bayesian network's posterior predictive uses is random, and the labels reweight it in favour of the kernels under which they are more probable; in the limit where width, input dimension and sample size grow together, the average kernel of a hidden layer equals the Gaussian process kernel to leading order in the width and carries a correction of order one over the width that is proportional to the target Gram matrix for one output, and for many outputs is built from the same similarity matrix but is not proportional to it.

A Bayesian network at infinite width is the [[Neural network Gaussian process|neural network Gaussian process]], a Gaussian process whose kernel is fixed by the architecture and the prior. At finite width that kernel is a random matrix, and the posterior distribution over it depends on the sample, so that a Bayesian network can adapt its representations to the data. [[zavatoneveth2022representation]] compute how the average kernel of a hidden layer moves, [[bassetti2025feature]] give the exact finite-width posterior over it, and [[li2021statistical]] compute it in the limit where the width, the input dimension and the sample size grow together.

## Intuition

Everything a Bayesian network predicts passes through the kernel of its last hidden layer, because the readout is linear. Conditional on the hidden layers, the readout is a linear model with a Gaussian prior, so the predictive distribution is the one that Gaussian process regression gives with that kernel; [[bassetti2025feature]] write this out at finite width, and the predictive is a mixture of Gaussians whose components are exactly that regression with different random kernels. Since the kernel is random, the sample selects among the kernels: Bayes' rule multiplies the distribution of the kernel by the likelihood of the labels, so a kernel under which the labels are more probable receives more posterior weight. The quantity this page is about is the resulting [[Posterior feature kernel of a Bayesian network|posterior feature kernel]] of a hidden layer.

[[zavatoneveth2022representation]] say that the leading correction to an average hidden-layer kernel has two classes. One is the deviation of the prior average of the observable from its infinite-width value; it does not depend on the outputs and so is not feature learning, and for a fully connected network it is of order the inverse width, while for a deep linear or one-hidden-layer network the prior average equals the infinite-width value at any width. The other class is the output-dependent term, the covariance between the layer's kernel and the last hidden layer's kernel, multiplied by a matrix that the labels fix; for an MLP it is of order the inverse width and dominates, and it is the part that is feature learning.

## The smallest model that shows it

The tractable case is the [[Deep linear network (definition)|deep linear network]]. [[bassetti2025feature]] write its posterior at any width in closed form, without expanding in the inverse width: take a network with $L$ layers, $L-1$ of them hidden, all of width $m$, and one output, with independent Gaussian weights and a Gaussian likelihood. Their result is that the posterior predictive is a mixture of Gaussians, the mixture being over random scales of the kernel, one per hidden layer.

![[The finite-width posterior predictive is a mixture of Gaussians reweighted by the labels]]

The representation of [[bassetti2025feature]] shows where the sample enters: in the mean and variance of each Gaussian, through the Gram matrix of the kernel on the training inputs, and in the weights of the mixture, through the quadratic form of the labels under each kernel. Everything else is fixed by the prior and the architecture. As the width grows at a fixed sample, their result says that the measure over the kernel loses its dependence on the labels at leading order:

![[At infinite width the posterior measure over the kernel obeys the prior's large-deviation principle]]

[[zavatoneveth2022representation]] compute the average kernel of a layer in the other regime, where the sample is fixed while the width grows, to leading order in the inverse width at low temperature. It is the input Gram matrix plus a term that moves it towards the target Gram matrix, larger in deeper layers:

![[At low temperature the posterior kernel interpolates between the input and target Gram matrices]]

## Formal statement

[[zavatoneveth2022representation]] conjecture a general form of the correction for any Bayesian network with a linear readout, a Gaussian likelihood and a [[A well-defined Gaussian process limit|well-defined Gaussian process limit]]: a prior term plus a covariance term.

![[The finite-width correction to a hidden-layer observable has a prescribed form]]

For a deep linear network the scale-mixture representation of [[zavatoneveth2021scale]] gives the exact finite-width formula for the first hidden layer's kernel, and a saddle-point argument recovers the conjectured covariance correction at leading order:

![[The average first-layer kernel of a deep linear Bayesian network has the conjectured correction at large width]]

For deep linear networks the covariance term is computed by [[zavatoneveth2022representation]] (Eq. (8)); at low temperature it becomes Eq. (9), which Appendix F of the former recovers from the mean kernel that [[li2021statistical]] compute in the proportional limit as the sample-to-width and output-to-width ratios both go to zero. In the proportional limit the target-dependent correction is explicit: it is of order one over the width, it is proportional to the target Gram matrix, and its coefficient is fixed by an order parameter that the sample determines:

![[The posterior kernel in the proportional limit carries a term proportional to the target Gram matrix]]

The order parameter $u_0$ and the mean squared readout $r_0$ carry the effect of the sample on the kernel in this limit: they solve the mean-field equation of [[li2021statistical]], and the kernel of every layer is a function of them. The limit is not the same as [[width to infinity with the sample size fixed]], where the sample is fixed; [[zavatoneveth2022representation]] state their results for that regime and leave the large-$p$ corrections to future work. [[li2021statistical]] write the effect of the sample in this limit as a renormalization of the kernel by $u_0$, which acts on the predictor statistics rather than on the shape of the correction.

## Evidence and limits

The theory is checked in simulations of the tractable architectures. [[zavatoneveth2022representation]] train two-hidden-layer linear networks by Langevin sampling on MNIST and report that the deviation of the empirical average kernel from its Gaussian process value decays in inverse proportion to the width, grows linearly with depth, and matches the predicted kernel element by element at larger widths, with a slight deviation at low widths (Figure 1); they report the same for one- and two-dimensional convolutional linear networks (Figures 2 and 3). The check is on linear networks, and the source says that for a nonlinear network the covariance term cannot be evaluated in closed form, so it compares only the width dependence of a three-hidden-layer ReLU network with a bottleneck (Figure 4).

The exact part of the theory covers deep linear networks, with any finite number of outputs in the fully-connected case and one output in the convolutional case, which is treated for one-dimensional convolutions with periodic boundary conditions and unitary stride. The general form is a conjecture: [[zavatoneveth2022representation]] derive it by a perturbation series and say that it may not be rigorous, that it gives no bound on the remainder, and that there may be contributions it does not capture. The proportional-limit result of [[li2021statistical]] is a mean-field integration of the weights, which the source calls exact in the thermodynamic limit.

Two conditions bound the reach of the results. The correction of [[zavatoneveth2022representation]] is of order one over the width, so it vanishes as the width grows at a fixed sample, which is why the effect is called a finite-width one; [[bassetti2025feature]] prove that the posterior measure over the random scales of the kernel obeys the same large-deviation principle as the prior measure in the same limit, with a rate function that does not depend on the labels or the temperature (Proposition 8). And the zero-temperature statements need the [[Full-rank input Gram matrix|input Gram matrix to be invertible]], which requires more input dimensions than samples; [[li2021statistical]] say that above that threshold, with more samples than input dimensions, a linear network cannot fit a generic sample exactly, unless the target is itself realized by a linear input-output mapping.

None of these results is about a network trained by gradient descent. The object is the Bayesian posterior: [[zavatoneveth2022representation]] and [[bassetti2025feature]] take a Gaussian prior on the weights and a squared-error likelihood, and [[li2021statistical]] says that its Gibbs distribution on the weights is the posterior of the weights with a Gaussian prior, not the outcome of a training run.

## Relation to other ideas

The leading term of every statement here is the [[Neural network Gaussian process]]: the fixed kernel that [[zavatoneveth2022representation]] and [[bassetti2025feature]] use as the infinite-width kernel, and the object whose posterior cannot learn features. The correction is what the network has instead when the width is finite; the statements here compute it in the two limits [[width to infinity with the sample size fixed]] ([[zavatoneveth2022representation]], [[bassetti2025feature]]) and the [[Proportional asymptotics|proportional limit]] ([[li2021statistical]]).

[[Lazy and rich regimes]] describes feature movement along a training trajectory. The statements here describe a posterior over parameters, and they do not say what a trained network does. The shared object is the kernel, which carries the representation and is the object that the statements of [[zavatoneveth2022representation]] and [[li2021statistical]] are written in terms of. [[bassetti2025feature]] recall that a Bayesian network at infinite width is equivalent to a Gaussian process whose covariance is a kernel, and cite [[lee2018deep]] for the exact relation obtained there between such networks and [[Kernel methods|kernel methods]]; that correspondence is background here, not a result these sources prove.

The exact finite-width statement is non-perturbative: it is not an expansion in the inverse width and holds at any width. [[bassetti2025feature]] describe the random rescaling of the kernel as an instance of kernel renormalization, and their abstract calls the work a dictionary that translates that physics intuition and terminology into rigorous Bayesian statistics. Their Section 4.2 makes the correspondence concrete for a single output: the saddle-point equations of their exact partition function are the same as those of [[li2021statistical]], which they recover from their Eq. (20) in the limit of an infinite inverse temperature. Whether the posterior that these results describe is the distribution that a trained network samples is a separate question, treated in [[SGD as a Bayesian sampler]].