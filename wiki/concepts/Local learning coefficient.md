---
type: concept
summary: The exponent with which the volume of low-loss parameters around a minimum grows as the tolerance shrinks, a local effective parameter count from singular learning theory.
home: "[[Generalization]]"
prerequisites: ["[[Generalization puzzle]]", "[[Sharpness]]"]
frameworks: ["[[Singular learning theory]]"]
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> The local learning coefficient is the exponent with which the volume of the parameters whose loss is within a tolerance of the loss at a local minimum grows as the tolerance shrinks: a local, data-dependent effective parameter count that can be estimated in trained networks, but no result in these papers bounds a network's generalization error by it.

**Local learning coefficient** is a complexity measure for a single solution of a learning problem, from [[Singular learning theory]]. It takes a local minimum of the population loss and asks how much of the parameter space around it has a loss almost as low. If that volume grows as a power of the tolerance, the exponent is the coefficient. In a regular model the exponent is half the number of parameters; in a singular model, and neural networks are singular, it can be smaller and rational, and it is defined at a particular minimum rather than for the model class. The coefficient is therefore read as an effective parameter count of the solution rather than of the architecture, and its global version is the quantity that the free energy of a Bayesian model uses in place of the parameter count ([[murfet2023deep]]).

The measure has a theoretical definition and a practical estimator. The definition is the volume-scaling exponent of the loss basin ([[lau2024local]], Definition 1). The estimator is the expected sample loss under a posterior localized at the minimum and tempered by the inverse logarithm of the sample size ([[lau2024local]], Definition 2), computed in practice from stochastic-gradient Langevin dynamics. Where the coefficient is known in closed form, for deep linear networks, the estimates match it up to a hundred million parameters; where it is not known, as for ResNet18 on CIFAR-10, the estimates fall as the implicit regularization of training grows stronger.

## Intuition

A statistical model is singular when different parameter vectors give the same distribution. Neural networks are singular: a rectified network can be rescaled so that the weights change while the function it computes does not ([[lau2024local]], Appendix C), and the Fisher information matrix of a feedforward rectified network is degenerate at every parameter where some weight or bias of a hidden unit is nonzero ([[murfet2023deep]], Section 3 and Appendix A.1). The classical expansion of the loss around a minimum, which assumes a positive definite Hessian, then does not apply.

The coefficient counts low-loss parameters instead of parameters. At a minimum $\theta^\star$ of the population risk, let $V(\varepsilon)$ be the volume of the parameters in a neighbourhood on which the loss is within $\varepsilon$ of its value at $\theta^\star$. The number of bits needed to specify such a parameter to within the tolerance is $-\log_2$ of the ratio of $V(\varepsilon)$ to the volume of the neighbourhood ([[lau2024local]], Eq. (3)), so the growth of $V(\varepsilon)$ as $\varepsilon$ shrinks is a description length. If the loss were quadratic in all $p$ parameters, the volume would grow as $\varepsilon^{p/2}$ and each halving of the tolerance would cost $p/2$ bits. In a singular model the volume grows as $\varepsilon^{\kappa(\theta^\star)}$ up to a logarithm, and the exponent $\kappa(\theta^\star)$ is the local learning coefficient. A smaller coefficient means more parameters have almost the same loss, so the minimum is more degenerate and cheaper to specify ([[lau2024local]], Section 3).

That is why the coefficient is read as an effective parameter count. In a regular model it is $p/2$; at a singular minimum it can be smaller, as the examples below show. In the simplest kind of singularity, twice the coefficient is the number of directions in which the parameters change the distribution, and the remaining directions are flat ([[murfet2023deep]], Section 4). A network with a million weights can have a coefficient of about a thousand: the source reports estimates of that order for a network with 1.9 million parameters trained on MNIST ([[lau2024local]], Appendix N).

Two properties make the coefficient different from a Hessian measure. It depends on the data distribution and on the minimum that training reaches, not only on the architecture ([[lau2024local]], Section 3). And it is invariant under a smooth invertible change of parameters that leaves the loss unchanged, so the rescaling symmetry of a rectified network does not change it, while it changes the eigenvalues of the Hessian ([[The local learning coefficient is invariant under a local change of parameters]]).

## The smallest model that shows it

The smallest examples are losses in two parameters, and the source draws two of them ([[lau2024local]], Figure 2). For $R(\theta) = \theta_1^2 + \theta_2^2$ the set within a tolerance is a disc of area proportional to $\varepsilon$, so the coefficient is $1$. For $R(\theta) = \theta_1^2\theta_2^4$ the loss is flat to fourth order along the second direction; the area of the set within the tolerance grows as $\varepsilon^{1/4}$, so the coefficient is $1/4$. The second minimum is more degenerate although the two have the same number of parameters, and the difference is entirely in the shape of the loss near the minimum.

A model in which the coefficient is known in closed form is the [[Deep linear network|deep linear network]]. Its layers are linear, so the function is a product of the weight matrices, and the source uses it because its learning coefficient has recently been computed in closed form ([[lau2024local]], Section 5.1). The coefficient of a deep linear network has an exact expression in the layer sizes and the rank of the true linear map ([[lau2024local]], Appendix I), which makes it the setting in which an estimator of the coefficient can be compared with the truth. The evidence below shows the comparison.

## Formal statement

The global version of the coefficient is defined for a model, a true distribution and a prior. It is the real log canonical threshold of singular learning theory, and it is the coefficient of the logarithmic term in the Bayesian free energy.

![[Learning coefficient (definition)]]

The local version restricts the same construction to a neighbourhood of one minimum of the population loss.

![[Local learning coefficient (definition)]]

The coefficient does not depend on how the parameters are written, as long as the change is smooth and invertible and leaves the loss unchanged. This is what separates it from the sharpness of a minimum.

![[The local learning coefficient is invariant under a local change of parameters]]

To measure the coefficient in a network, the source replaces the neighbourhood by a Gaussian localization and the free energy by an expectation under a tempered posterior.

![[Local learning coefficient estimator (definition)]]

## Evidence and limits

The estimator has been checked in the family where the theoretical coefficient is known and the networks are large. On randomly generated deep linear networks from a thousand to a hundred million parameters, the estimates follow the theoretical coefficient, both at the true parameter and at a minimum reached by stochastic gradient descent ([[lau2024local]], Section 5.1).

![[The local learning coefficient estimator recovers the theoretical coefficient of deep linear networks]]

Where the truth is not known, the coefficient has been used to compare training runs of one model on one dataset. In ResNet18 trained on CIFAR-10, a higher learning rate, a smaller batch size and a larger momentum each lower the estimate, and the test accuracy is higher.

![[Stronger implicit regularization lowers the local learning coefficient of ResNet18]]

The same estimate has been used to divide a training run into stages. In a two-layer attention-only transformer trained on next-token prediction, plateaus of the estimated coefficient separate five stages, and most boundaries coincide with an interpretable change in behaviour or structure ([[hoogland2024loss]], Section 6).

![[Degeneracy plateaus divide transformer training into stages]]

- **What the coefficient is not.** No result in these papers proves a relation between the coefficient of a trained network and its test error. The theorem that the average generalization error of the Bayes predictive distribution is the learning coefficient over the sample size is about the global coefficient and the Bayesian predictor ([[murfet2023deep]], Section 5, Eq. (5.2)); the source of the local coefficient states that whether the connection with generalization holds outside the Bayesian setting is unknown ([[lau2024local]], Appendix E).
- **The estimator is an approximation.** It depends on a localization scale, a step size and a chain length; the paper reports negative estimates and divergent sampling chains when these are not tuned, and recommends selecting them for each model and each set of experiments ([[lau2024local]], Appendix H and Appendix K). The step from the localized free energy to the coefficient of the neighbourhood rests on a conjecture about the localization scale that the paper leaves open ([[lau2024local]], Appendix D).
- **The comparison for ResNet18 is relative.** No theoretical value is known for that network, so the estimates are compared between runs of the same model and dataset, not against a truth, and the sweeps vary one optimizer setting at a time ([[lau2024local]], Section 5.2).
- **A lower coefficient is not by itself an explanation of simplicity bias.** The coefficient measures the complexity of a model, not the complexity of the task: the same function can be cheap for one model and expensive for another, and the source says that a bias towards low coefficients in a model does not on its own explain the simplicity bias observed in networks ([[lau2024local]], Appendix F).
- **The stage division is an application.** It is validated on independent training runs, the paper does not claim its list of developments is exhaustive, and the general connection between the singular learning process and stagewise development in deep learning remains to be understood ([[hoogland2024loss]]).

## Relation to other ideas

The coefficient is the local quantity of [[Singular learning theory]]. Its global version, the real log canonical threshold, is the coefficient of the logarithmic term in the Bayesian free energy, and it replaces the half parameter count of the Bayesian information criterion ([[murfet2023deep]], Section 3). The local version applies the same construction at one minimum, which is what a trained network gives: a particular solution, not the whole model class. The pages on [[Bayesian deep learning]] and [[Minimum description length]] describe the two readings that meet here, the free energy of a posterior and the length of a description.

It is an alternative to [[Sharpness]] and to the [[Flat minima]] hypothesis. Both measure the geometry of a basin, but sharpness is the largest eigenvalue of the Hessian, which changes under a rescaling of the weights, and the coefficient is invariant under such a change ([[The local learning coefficient is invariant under a local change of parameters]]). The source notes that Hessian-based complexity measures have been criticized for exactly this failure ([[lau2024local]], Appendix C).

The ResNet18 result connects the coefficient to [[Implicit regularization of SGD]]: the training heuristics that are usually described as regularizing more strongly also select solutions with a lower coefficient ([[lau2024local]], Section 5.2). The stagewise result connects it to [[Abrupt transitions in training]]: a plateau in the estimated coefficient is used as the boundary between stages ([[hoogland2024loss]]).

What the coefficient does not give is a solution to the [[Generalization puzzle]]. It is a complexity measure of a solution, and the paper that defines it estimates it; it does not prove that a lower coefficient implies a lower test error for a network trained by gradient descent. Whether that implication holds is the open question that the page leaves.
