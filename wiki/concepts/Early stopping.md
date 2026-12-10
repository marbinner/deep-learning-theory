---
type: concept
summary: "Stopping an iterative training algorithm before convergence as a regularizer, and the bounds that this gives."
home: "[[Generalization]]"
prerequisites: ["[[Gradient flow (definition)]]", "[[Ridge estimator]]", "[[Bias-variance decomposition]]"]
frameworks: ["[[Kernel methods]]"]
models: ["[[Linear regression]]"]
explains: []
status: partial
review: draft
---

> [!claim]
> Training for a finite time instead of to convergence is a regularizer: in least squares the early-stopped gradient flow iterate is exactly the solution of a penalized problem, and its estimation risk is at most 1.69 times that of ridge regression at the matched penalty.

**Early stopping** is the choice to stop an iterative training algorithm at a finite time and keep the iterate, rather than run it to convergence. The number of steps then becomes a tuning parameter: fewer steps keep the estimate near its initialization, more steps let it fit the training sample, noise included. It has lower computational complexity than a penalized fit ([[raskutti2014earlystop]], Section 1), and it was used in neural networks and in boosting before it was analysed ([[raskutti2014earlystop]], Section 1; [[ali2019continuous]], Section 1). It belongs to the `algorithm` part of a setup, beside the learning rate and the batch size, and it is a standard example of implicit regularization: no penalty is added to the objective, yet a finite training time has the effect that one would ask a penalty for.

## Intuition

The usual reading is a bias-variance trade-off along the path of training. Each step reduces bias, because the iterate fits more of the target, and increases variance, because it also fits the label noise; the test error therefore falls while the target is being learned and rises once the noise is being fitted, and the time at which it is smallest is the right time to stop ([[raskutti2014earlystop]], Section 1; Sections 2.3 and 3.3). Raskutti, Wainwright and Yu note that this argument was made long before there was theory behind it; their paper turns it into bounds, and it is what the simulations in the same paper show.

In a least squares problem the reading is exact. Look at the training problem in the eigenbasis of the sample covariance $X^\top X/n$. Each direction has an eigenvalue $\kappa$, and after a time $t$ of gradient flow the coefficient along that direction is the least squares coefficient multiplied by $1 - \mathrm{e}^{-t\kappa}$, as the next section states. A direction with a large eigenvalue is fitted almost completely within a short time; a direction with a small eigenvalue stays near zero for a long time. The directions with small eigenvalues are the ones in which the training sample says little, and in which an unregularized fit would mostly reproduce the label noise. Stopping at a finite time keeps those directions small while the well-determined directions are already fitted, and that is the sense in which the finite time regularizes.

## The smallest model that shows it

The smallest model in which the effect is computed rather than sketched is linear regression on a fixed design, trained by gradient flow from zero. Its whole path is known in closed form.

![[Gradient flow on least squares has a closed-form solution at every time]]

Read the formula in the eigenbasis of the sample covariance $X^\top X/n$: the estimate at time $t$ is the least squares fit with the coefficient along each direction shrunk by the factor $1 - \mathrm{e}^{-t\kappa}$. As $t \to \infty$ the factor tends to one and the estimate tends to the minimum-norm least squares fit; at $t = 0$ it is the initialization, zero. The whole path between the two is what early stopping chooses from, and the choice of $t$ is the choice of how far along the path to go.

The iterate is also, at every time, the solution of an explicitly penalized problem.

![[Gradient flow stopped at time t solves a quadratically penalized least squares problem]]

So early stopping is not a metaphor for a penalty: at each time it is exactly a quadratic penalty, and only the shape of the penalty differs from ridge. A ridge penalty charges $\lambda \lVert \theta \rVert^2$, the same price in every direction. The early-stopping penalty charges $\kappa/(\mathrm{e}^{t\kappa} - 1)$ in the direction with eigenvalue $\kappa$: for a direction with $\kappa$ small compared with $1/t$ this is about $1/t$, the ridge penalty at $\lambda = 1/t$, and it falls as $\kappa$ grows, so the directions that the sample determines well are barely penalized ([[ali2019continuous]], Remark 1 and Section 3.1). What is constant across directions for ridge is therefore a function of the direction here, and the directions that are shrunk most are the ones with the least signal.

The comparison with ridge can be made quantitative, and it is the finite-sample content of the idea.

![[The estimation risk of early-stopped gradient flow is at most a constant factor over ridge regression]]

The statement says that, with the penalty of ridge calibrated as the inverse of the training time, the estimation risk of the early-stopped estimator is at most $1.6862$ times the risk of the ridge estimator, for every training time, every design matrix and every true coefficient vector. The constant is a worst case over the two shrinkage maps, obtained from two scalar inequalities ([[ali2019continuous]], Lemma 7), and the proof compares the two risk expressions one eigenvector at a time. The same comparison holds for the risk averaged over any prior and for the in-sample prediction risk, and the paper proves an average version for the out-of-sample prediction risk as well (its Theorem 2).

## Formal statement

The general form of the guarantee is in a reproducing kernel Hilbert space, where the function class is fixed and can be infinite-dimensional, and where the stopping rule is computed from the data rather than fixed in advance.

![[Early stopping with a data-dependent stopping rule attains the minimax rate for kernels with polynomial eigendecay]]

The running sum of the learning rates, $E_t$, takes the part that the inverse penalty plays for kernel ridge regression: the rule takes the first time at which the local empirical Rademacher complexity of the kernel at scale $1/\sqrt{E_t}$ exceeds $(2 \mathrm{e} \sigma E_t)^{-1}$ and stops one step before it, so the stopping time follows a bias-variance criterion that needs the empirical eigenvalues of the kernel matrix and an estimate of the noise variance, and no hold-out or cross-validation data. Under polynomial eigendecay the expected squared $L^2$ error at that time is a universal constant times $(\sigma^2/n)^{2\nu/(2\nu+1)}$, which is the minimax rate for the class; for the first-order Sobolev kernel, $\nu = 1$ and the rate is $(\sigma^2/n)^{2/3}$ ([[raskutti2014earlystop]], Section 3.2). Kernel ridge regression with its penalty chosen by the same criterion satisfies the same type of bound, with the inverse penalty in place of $E_t$ (its Proposition 1), which is the paper's explanation of why the two solution paths look alike.

## Evidence and limits

The results above are theorems, under the conditions their notes list. That is not yet a theory of early stopping in a deep network: nothing above is about a network that moves its features, and the two results on networks that this page shows are weaker in kind.

In a deep linear network the shape of the test error along the path is derived rather than assumed.

![[Test error in a deep linear network falls and then rises as the modes of the data are learned]]

The derivation is a limit in the sizes of the network and of the data, with whitened inputs and a training-aligned initialization, and it is a heuristic result: the test error falls while the modes that carry the signal are learned and rises once the learning wave reaches the directions that carry only noise, so that a minimum at an intermediate time is what the formula gives ([[lampinen2019analytic]], Sections 3.3 and 3.4). The source reports that nonlinear networks reproduce the pattern qualitatively (its Section 3.4), but the derivation is not a theorem about a nonlinear network: a deep linear network is still a linear model in its parameters.

On a real network the curve is measured rather than derived.

![[The test error has a cusp at the jamming transition that early stopping erases]]

On MNIST, with a fully connected network trained by gradient descent on a fixed training set while the number of parameters is varied, the test error rises to a cusp when the number of parameters crosses the jamming transition, and early stopping erases the cusp ([[spigler2020jamming]], Section 4). That is an empirical finding at the sizes, the loss and the optimizer of the experiment.

The limits of the theory are these.

- **Gradient flow, or a particular discrete update.** The finite-sample statements are about gradient flow, the continuous-time limit of gradient descent. The source bounds the distance between the two paths in terms of the step size and the time, and says that its results can be transferred with that bound, but it does not carry the transfer out ([[ali2019continuous]], Lemma 2 and Section 2.3). The kernel statement is for a gradient descent in a transformed coordinate system with a bounded, non-increasing step-size sequence.
- **A worst-case constant, not the observed ratio.** The factor $1.6862$ holds for every design and every true coefficient vector; in the paper's numerical examples the largest ratio over the path is $1.2164$ in the isotropic Gaussian setting ([[ali2019continuous]], Section 7). The paper also shows that no reparameterization of the ridge penalty makes the two shrinkage maps equal (its Section 3.1), so the two estimators are different and the bound compares them rather than identifying them.
- **The penalty is a matrix.** Early stopping is not ridge regression at any one penalty: the penalty it applies is a matrix that acts differently on each direction of the sample covariance. It acts like a ridge penalty of $1/t$ on the directions with small eigenvalues, and is weaker than any fixed ridge penalty on the directions with large ones.
- **What the stopping rule needs.** The rule of the kernel statement uses the reproducing kernel Hilbert space that the target is assumed to lie in, its empirical eigenvalues, and an estimate of the noise variance. The paper says that it is unclear how robust the rule would be to misspecification of the kernel, since the hold-out and SURE rules it compares against are not tied to the kernel ([[raskutti2014earlystop]], Section 3.3).
- **What is not covered.** There is no bound here for stochastic gradient descent on a network that learns its features, and no stopping rule that is proved optimal for such a network. The deep linear network gives a derivation in a solvable model, and MNIST gives a measurement; neither is a theorem about a general network.

## Relation to other ideas

- **[[Ridge estimator|Ridge]] regularization** is the explicit regularizer that early stopping most resembles, and the finite-sample result on this page makes the resemblance quantitative: the risk of the stopped path is within a constant factor of the ridge risk at the matched penalty. What ridge does by adding a penalty to the objective, early stopping does by cutting the path short.
- **[[Implicit bias of gradient descent]]** is the general phenomenon: among the many fits that a training sample admits, the algorithm selects particular ones without being told to. The source frames early stopping as an instance of it ([[ali2019continuous]], Section 1). The limit of the path from zero is the [[Minimum-norm interpolation|minimum-norm interpolant]]; early stopping chooses an intermediate point of that path, so the time sets how far the implicit bias of the full run is allowed to act.
- **[[Effective ridge regularization]]** is a second way in which a penalty arises without one being written: there the directions of the data that are not learned act as an extra ridge penalty on the ones that are. Early stopping produces a penalty of a different origin, the finite time, and of a different shape, but the two mechanisms both make an unpenalized estimator behave like a penalized one.
- **[[Double descent]]** is the phenomenon the curves above resemble on a different axis ([[nakkiran2021deep]], Sections 5 and 6). Against model size, the test error of an unregularized fit peaks where the model begins to fit the noise; against training time, the statements on this page show the test error falling and then rising, in the deep linear network by derivation and on MNIST by measurement, and early stopping removes the MNIST cusp at the transition. No statement here identifies the axis of training time with the axis of model size.
- **[[Infinite training time]]** is the alternative that early stopping gives up. The results of the wiki stated under that condition describe the converged estimator and say nothing about a finite time; early stopping is a statement about the finite time itself.
- **What is open.** A stopping rule with a guarantee for stochastic gradient descent on a network that learns its features; the robustness of the kernel rule to a misspecified kernel; the extent to which the $1.6862$ bound is necessary, where the source shows only that no universal constant below one can hold ([[ali2019continuous]], Remark 7); and whether the relative bound extends to the out-of-sample prediction risk at a fixed coefficient vector, which the source says its proof does not reach ([[ali2019continuous]], Remark 8).
