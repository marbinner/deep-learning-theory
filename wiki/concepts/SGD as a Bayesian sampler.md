---
type: concept
summary: The hypothesis that training samples functions roughly in proportion to the volume of the parameters that compute them, the measurements that support it, and the stationary-distribution argument that limits it.
home: "[[Generalization]]"
prerequisites: ["[[Stochastic gradient descent]]", "[[Bayesian deep learning]]"]
status: partial
review: draft
---

> [!claim]
> Run stochastic gradient descent to zero training error on an overparameterized network, and the functions it finds are, to first order, distributed as the Bayesian posterior over functions whose prior is the volume of the parameters that compute each function. In the quadratic approximation around a minimum, the stationary distribution of constant-step-size SGD is a Gaussian posterior when its gradient is preconditioned by the inverse noise covariance.

**SGD as a Bayesian sampler** is the hypothesis that training does not select one function among the many that fit the data but samples them, in proportion to the volume of parameter space that computes each. It is a claim about the distribution over functions that a trained network expresses, and not only about the parameters it reaches: the object that is compared with a posterior is the function, and two very different parameter vectors that compute the same function on the inputs of interest count as one.

The hypothesis matters because of what it would explain. If the functions that SGD finds are distributed as a Bayesian posterior, then which functions are found is decided mainly by the prior over functions of the untrained network, and the generalization of overparameterized networks is primarily a property of that prior rather than of the optimizer. [[mingard2021sgd]] measure the two distributions and draw that conclusion from the agreement; the page reports their measurement and the separate argument, from the stationary distribution of a stochastic process, that makes the same idea precise in a quadratic model ([[mandt2017stochastic]]).

## Intuition

A network maps parameters to functions many-to-one. The [[Parameter-function map]] records which parameter vectors compute which functions, and the [[Volume of a function in parameter space|volume]] of a function is the probability that random parameters compute it. An overparameterized network has an enormous number of functions consistent with any training sample, and their volumes differ by many orders of magnitude. Conditioning the volume on the sample gives the [[Bayesian posterior over functions]]: the prior restricted to the functions that fit the data, renormalized.

Why should a gradient method sample from that distribution? The picture is a landscape. Each function that fits the sample is computed on a region of parameter space, and the volume of that region is the probability that a random initialization lands on it. The source reads the posterior probability of a function as this basin volume and the optimiser probability as its basin of attraction, the measure of initial parameters from which the optimizer converges to it with high probability ([[mingard2021sgd]], Section 6). If the volumes differ enough, the probability that the optimizer finds a function correlates with its volume even when the optimizer never reaches equilibrium.

The second picture is a stationary distribution. A constant-step-size method does not converge to a minimum; it bounces around one, and the distribution of the iterates settles to a stationary law that the learning rate, the batch size and the curvature determine. For a quadratic loss that law is a Gaussian, and its covariance is proportional to the learning rate and the noise covariance, and inversely proportional to the Hessian and the batch size ([[Constant-step-size SGD has a Gaussian stationary distribution]]). The stationary law is therefore a Gibbs distribution at a temperature set by the optimizer when the noise covariance is isotropic: it weights a region by its volume times the exponential of its negative loss, and among minima of equal depth the wider one has more weight ([[SGD favours wider minima over narrower ones at a higher noise scale]]).

The two pictures are related and not identical. The landscape argument is about which basin a finite run reaches first, and the stationary-distribution argument is about where an infinitely long run spends its time; the first does not need equilibrium, and the second needs a loss that is quadratic near the minimum. [[mingard2021sgd]] warn that the statistical-mechanics analogies behind the second may hold only on prohibitively long time-scales, and they prefer the arrival-of-the-frequent analogy, which does not need a steady state (Section 6). Both make the volume of a function, or of a basin, the quantity that decides the distribution. [[mingard2021sgd]] call the agreement they measure "well, almost": it holds to first order, on a log scale, and the deviations that remain depend on the hyperparameters and the optimizer (Section 8).

## The smallest model that shows it

The smallest model in which the stationary distribution can be written down is a loss that is quadratic near its minimum, with a constant learning rate and Gaussian gradient noise, and with the discrete update approximated by a stochastic differential equation. Under those conditions the iterates follow an Ornstein–Uhlenbeck process, and its stationary distribution is Gaussian.

![[Constant-step-size SGD has a Gaussian stationary distribution]]

The equation for the covariance says what the width of the stationary distribution is made of. It is proportional to the learning rate and to the noise covariance of one example, and inversely proportional to the Hessian at the minimum and to the batch size: a larger learning rate or a smaller batch makes the iterates wander further, and a sharper minimum pulls them back more strongly. The width is set by the optimizer and the curvature, and the data enter only through the curvature and the noise.

Two minima make the volume visible. If the loss has two basins, the Laplace approximation around each gives the probability of ending in one relative to the other, and the ratio separates into a factor from the widths of the two minima and a factor from their depths.

![[SGD favours wider minima over narrower ones at a higher noise scale]]

The first factor is set by the widths, and so by the volumes, of the two basins, and the function-space picture calls the volume of a basin the volume of its function ([[mingard2021sgd]], Section 6). At a low temperature the depth dominates; at a high temperature the width does. The model is a quadratic, and a network's loss is not; the source of the ratio says that its assumptions are too restrictive to transfer directly to practical training ([[jastrzebski2018three]], Section 2.3).

The function-space statement can be read off the definitions without a model. Take a training sample that two functions $f_1$ and $f_2$ both fit. Both have the same likelihood, so the ratio of their posterior probabilities is the ratio of their volumes, $P_{\mathrm{B}}(f_1 \mid S)/P_{\mathrm{B}}(f_2 \mid S) = V(f_1)/V(f_2)$. A sampler that returns the two in that ratio is a Bayesian sampler. The question of the page is whether SGD is one, and the quadratic model above answers it only for the parameter-space distribution, not for the distribution over functions.

## Formal statement

Four definitions fix the objects. The first is the map from parameters to functions, which decides which functions a model can express and which parameter vectors compute each.

![[Parameter-function map]]

The second is the volume of a function, the prior that random parameters induce over functions.

![[Volume of a function in parameter space]]

The third conditions that prior on the training sample, which is the Bayesian posterior the hypothesis is about.

![[Bayesian posterior over functions]]

The fourth is the counterpart of the posterior for a trained network: the probability, over the initialization, that the optimizer returns a function.

![[Optimiser probability]]

With these objects, the hypothesis is a comparison of two distributions over the same functions. [[mingard2021sgd]] estimate both for fully connected, convolutional and LSTM networks on four classification datasets, training to zero training error with SGD or Adam and comparing the frequency of each function with its posterior probability.

![[SGD finds functions in proportion to their Bayesian posterior]]

The measurement is of a correlation between two distributions, not of an equality. For the functions that carry most of the probability the two agree closely on a log scale, and the functions that the posterior favours are among those that the optimizer finds; the source reports that the agreement is to first order and that the remaining differences depend on the batch size, the learning rate and the optimizer (Section 5). It also reports that the functions the posterior favours are those of low generalization error, which is why the agreement bears on generalization at all.

![[The Bayesian posterior over functions is biased towards low-error functions]]

The bias is the reason the hypothesis explains anything: the posterior puts most of its mass on a tiny fraction of the functions that fit the sample, and those functions are the ones with low error. If SGD samples the posterior, it inherits that bias without being told to prefer simple or low-error functions.

## Evidence and limits

The evidence for the hypothesis is the measured agreement, and it has three kinds of limit: the approximation with which the posterior is computed, the range of functions over which the comparison can be made, and the settings in which the agreement weakens.

The posterior is computed with the neural network Gaussian process, which is exact only in the infinite-width limit. The networks of the experiments have wide but finite hidden layers, so the posterior against which the optimizer is compared is an approximation ([[mingard2021sgd]], Section 3.1.3). The functions themselves are distinguished by their labels on a test set of at most 100 inputs, so two networks that differ on other inputs count as one function, and the comparison says nothing about those inputs (Section 3.1.1).

The comparison covers the functions of low generalization error. Functions with many errors are too improbable for the optimizer to find in the number of runs the experiments use, so their optimizer probability cannot be measured, and the source conjectures that it follows the same exponential behaviour over the whole range of error.

![[The exponential bias of the Bayesian posterior extends to the whole range of generalisation error]]

A later theorem proves that, for a finite hypothesis class with a prior and a realizable task, the posterior probability of interpolating hypotheses with large classification error is small, with a failure probability that decays exponentially in the sample size, and specializes this to quantized fully connected and convolutional networks with a narrow teacher ([[buzu2024uniform]]). It concerns the Bayesian posterior over hypotheses, not the optimizer; the paper leaves the relation to SGD open (Section 7).

![[The volume of bad interpolating hypotheses is exponentially small in the sample size]]

A later measurement on binary-weight convolutional networks finds that, at small training-set sizes, SGD reaches atypical regions that generalize better than typical random interpolating weights, and that the generalization advantage of gradient training over random sampling generally diminishes as the training set grows ([[pakman2026revisiting]]).

![[The typical interpolating weight approaches SGD as the training set grows]]

The agreement is not universal. When a fraction of the training labels is randomised, the posterior becomes less strongly biased towards low-error functions, and the agreement between the optimizer and the posterior weakens.

![[Randomising the training labels weakens the agreement between SGD and the posterior]]

That limit is consistent with the landscape argument: the agreement needs the differences in basin volume to be large enough to overcome the number of functions at each error, and randomising the labels makes the posterior less strongly biased ([[mingard2021sgd]], Section 6).

The stationary-distribution argument gives an exact posterior only in a special case. With the gradient preconditioned by the inverse of its noise covariance, the stationary distribution of constant-step-size SGD is the Gaussian posterior of the quadratic approximation.

![[Preconditioned constant-step-size SGD samples the Gaussian posterior]]

The exactness is exact within the approximation: the loss is quadratic near the minimum, the gradient noise is Gaussian with a constant covariance, the discrete iteration is replaced by a stochastic differential equation, and the training time is infinite. Outside those conditions the stationary distribution is not the posterior, and the source says so: the coarse-grained equation for SGD has anisotropic noise and does not converge exactly to the Bayesian posterior ([[mingard2021sgd]], Section 6, citing [[mandt2017stochastic]]). The measured agreement is between the distributions of functions that SGD and the posterior assign, on the settings of the experiments; the proved and derived statements are about a Gaussian stationary distribution in a quadratic model, and one of them needs a preconditioner tuned to the noise covariance.

A further limit is the noise model. The stationary-distribution argument assumes Gaussian gradient noise with a finite covariance; the function-space agreement is measured and does not rest on that assumption. [[Heavy-tailed gradient noise]] reports measurements in which the noise of deep networks has a tail index below two, so that its variance need not exist, which is outside the assumption of the Langevin argument.

No figure of this wiki plots a distribution over functions or the stationary distribution of SGD, so the page shows none.

## Relation to other ideas

The hypothesis is one of the accounts of what the noise of SGD does. [[Implicit regularization of SGD]] is the general name for the bias that the noise introduces, and [[Flat minima]] is its best-known form: the stationary distribution of the quadratic model favours wider minima at a higher temperature, which gives one mechanism for the preference that page discusses ([[SGD favours wider minima over narrower ones at a higher noise scale]]). The volume picture weights a function by the measure of the parameters that compute it ([[mingard2021sgd]], Section 2.1), while the Laplace approximation of the Gibbs distribution weights a minimum by the inverse square root of its Hessian determinant ([[jastrzebski2018three]], Section 2.3).

[[Bayesian deep learning]] is the framework in which the posterior over functions is defined and approximated; this page asks whether training samples it. The two share the marginal likelihood and the posterior predictive, and they differ in what they take as given: the framework computes the posterior, and the hypothesis says that the optimizer reaches it.

[[Simplicity bias]] is the property of the prior that makes the hypothesis explanatory. If the volume of a function is larger for simple functions, as [[mingard2021sgd]] review for the priors of untrained networks (Section 7.3), then the posterior inherits the bias and so does a sampler that follows it.

The hypothesis sits beside two other accounts of the noise. [[SGD noise]] describes the scale and covariance of the noise that the Langevin argument turns into a temperature, and [[Heavy-tailed gradient noise]] describes the measurements that call its Gaussian form into question. The page's subject is the distribution that the noise produces, and not the noise itself; a change in the noise changes the stationary distribution without changing the question.

The open part is stated by [[mingard2021sgd]] as a conjecture, and it is the step from the functions the experiments can sample to all of them. A proof of the agreement for a network trained by SGD, rather than a measurement of it, is not in the literature this page cites.
