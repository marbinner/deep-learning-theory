---
type: open-problem
summary: "When does a diffusion approximation predict the distribution of times that discrete SGD takes to escape a basin with anisotropic noise?"
home: "[[Open problems]]"
prerequisites: []
status: open
review: draft
---

> [!open]
> When the mean escape time of stochastic gradient descent from a basin grows exponentially in the inverse learning rate, on what time scale and under which conditions on the objective and on an anisotropic gradient-noise covariance does the discrete escape-time distribution agree with that of its continuous-time diffusion approximation?

## The question

Consider [[Stochastic gradient descent (definition)|stochastic gradient descent]] with a small constant learning rate $\eta$ on a nonconvex objective, near a local minimum surrounded by a basin. The continuous-time diffusion approximation replaces the discrete iterates by a stochastic differential equation whose drift is the negative gradient of the objective and whose Gaussian noise covariance is the gradient noise covariance times $\eta$; [[Escape from minima under SGD]] collects the escape-time theories built on this replacement. The question asks whether the discrete and continuous first exit times from the basin have approximately the same law, in particular when the mean exit time is expected to grow exponentially as the learning rate falls and the noise covariance is anisotropic or depends on the parameters.

No source in the wiki states this as a conjecture with a single precise hypothesis. What is missing for a precise statement is a common setting: whether the objective is strongly convex or merely locally quadratic near one minimum, how far the basin extends and how the boundary is defined, whether the noise is a state-dependent or Hessian-proportional Gaussian covariance or a stable law, whether the horizon may grow exponentially in the inverse learning rate, and which distance between the two exit-time laws is required. 

## What is known

Over a fixed finite time interval, the diffusion approximation is well understood. For a constant learning rate and on the scale where the terminal time does not depend on $\eta$, the order-one and order-two stochastic modified equations approximate the laws of the SGD iterates with weak error of order $\eta$ and $\eta^2$ ([[The stochastic modified equation is a weak approximation of SGD]], [[li2017stochastic]]).

![[The stochastic modified equation is a weak approximation of SGD]]

A uniform-in-time statement holds globally under strong convexity of the expected loss. [[li2022uniform]] assumes smooth random losses with locally uniformly bounded gradients and confining growth, starts from an initial distribution supported in a bounded ball, and approximates constant-step-size SGD by a modified stochastic differential equation whose noise covariance agrees with the gradient noise covariance inside the ball and has compact support outside, with the second-order drift correction ([[Uniform-in-time diffusion approximation of SGD under strong convexity]]). The weak error is of order $\eta^2$ uniformly over all steps. The approximating equation is a modified diffusion, not the plain first-order one, and the theorem requires the expected loss to be strongly convex on the whole parameter space.

![[Uniform-in-time diffusion approximation of SGD under strong convexity]]

A local uniform-in-time statement holds around a single minimum without global strong convexity of the expected loss. [[feng2019uniform]] assumes that each random loss is locally strongly convex in a ball around a local minimum, with uniformly bounded random gradients at the minimum and a ball radius large enough to keep the iterates inside for all time; a truncated formal series expansion of the second-order diffusion expansion then approximates the distributions of the iterates with weak error of order $\eta^2$ uniformly in the number of steps. The approximation is of a truncated formal series, not of an exact diffusion process, and is proved inside the ball and for test functions supported there ([[Uniform-in-time weak approximation near a locally strongly convex minimum]]).

![[Uniform-in-time weak approximation near a locally strongly convex minimum]]

Without strong convexity, [[li2022uniform]] still proves a uniform weak error of order $\eta^2$ for general nonconvex losses, but only up to a time of order $\log(1/\eta)$ in the learning rate ([[The diffusion approximation of SGD holds up to logarithmic time without strong convexity]]). The source notes that the diffusion approximation is valid only up to the logarithmic time scale at which the continuous diffusion is expected to escape a saddle, so it cannot justify that saddle-escape guess, and that earlier large-deviation analyses near local minimizers took a uniform-in-time approximation for granted.

![[The diffusion approximation of SGD holds up to logarithmic time without strong convexity]]

What is known about the continuous diffusion itself is stronger. For a diffusion with gradient drift and a uniformly positive definite noise matrix started at a nondegenerate local minimum, the expected hitting time of the boundary of a small convex neighborhood is exponential in the inverse learning rate, and the Freidlin–Wentzell large-deviation (quasi-potential) asymptotics identify the rate ([[The expected exit time of the diffusion approximation from a local minimum is exponential in the inverse learning rate]], [[hu2017diffusion]]). The theorem is about the continuous-time diffusion process, not discrete SGD; the source's introduction warns that its result is not a proof of the $O(\eta^{-1}\log\eta^{-1})$ escaping rate discussed for saddle points, because the diffusion approximation is proved only on a fixed time interval $[0,T]$.

![[The expected exit time of the diffusion approximation from a local minimum is exponential in the inverse learning rate]]

There is also a direct comparison of discrete and continuous first exit times, but only over a fixed finite horizon. For stochastic gradient descent with isotropic Gaussian noise plus stable Lévy noise with independent identically distributed components, under Hölder and dissipative conditions on the objective and an explicit step-size bound, [[nguyen2019first]] bounds the difference between the probabilities that the discrete and continuous processes have not exited a neighborhood of a local minimum by a fixed time. The bound depends on the horizon through the step-size condition and an error term, and it requires a positive Brownian component ([[First exit times of discretized noisy gradient descent match the continuous-time limit for small step sizes]]). As the horizon grows, the step-size condition becomes stricter, so the theorem does not directly cover exponentially long escape times.

![[First exit times of discretized noisy gradient descent match the continuous-time limit for small step sizes]]

The escape-time theories most often used to interpret SGD rely on the continuous approximation. The Kramers calculation of [[xie2021diffusion]] gives a mean escape time exponential in the barrier and in the batch-size-to-learning-rate ratio under a quadratic approximation near critical points, quasi-equilibrium, a small-noise limit, and Gaussian noise whose covariance is proportional to the Hessian; it is heuristic and not a proof of the discrete exit-time law ([[The mean time to escape a valley under SGD grows exponentially with the barrier and the batch-size-to-learning-rate ratio]]).

![[The mean time to escape a valley under SGD grows exponentially with the barrier and the batch-size-to-learning-rate ratio]]

For anisotropic noise, the local short-time comparison of [[zhu2019anisotropic]] shows that noise aligned with an ill-conditioned Hessian raises the expected loss faster than isotropic noise of the same trace, but this concerns the initial growth of the loss and not the distribution of exit times ([[Anisotropic noise aligned with an ill-conditioned Hessian escapes faster than isotropic noise]]). For the mean-square loss, [[mori2022power]] uses a multiplicative-noise change of time to obtain a power-law escape rate in the ratio of loss values, under the quasi-stationary, most-probable-escape-path, Hessian-outlier and low-dimensional-subspace approximations ([[The escape rate from a local minimum under SGD is a power law in the loss ratio between the minimum and the saddle]]). For stable Lévy noise, [[simsekli2019tail]] recalls a one-dimensional metastability theorem for the continuous-time process, where the time to move between valleys scales as a power of the inverse noise level, and names the discrete iteration as an open problem ([[Under heavy-tailed gradient noise the time to move between valleys scales as a power of the inverse noise level]]).

![[Anisotropic noise aligned with an ill-conditioned Hessian escapes faster than isotropic noise]]

![[The escape rate from a local minimum under SGD is a power law in the loss ratio between the minimum and the saddle]]

![[Under heavy-tailed gradient noise the time to move between valleys scales as a power of the inverse noise level]]

Escape times of discrete SGD can be measured. In a small linear network with an L2 penalty the logarithm of the escape time is linear in the inverse learning rate over a tenfold range, at one batch size ([[The escape of a deep linear network from a state of lower rank takes exponentially longer as the learning rate falls]]). This is the form that the Kramers calculation gives. The source does not simulate the diffusion beside it, so it does not test the approximation.

For a coarser approximation, gradient flow without any noise term, there is now a proof that a limit taken at a fixed time misleads over long times. [[zhao2026rare]] trains two ReLU units on one task and then on another. For every fixed duration of the first task, SGD with small enough steps learns the second task as gradient flow does. If the duration is at least a certain multiple of $\log(1/\eta)$, and not exponentially long, SGD fails for a time that is exponential in $1/\eta$, and gradient flow still succeeds.

![[After long pretraining SGD fails for exponentially long on a task that gradient flow learns]]

The scale $\log(1/\eta)$ is also the one up to which the diffusion approximation is proved without convexity. The cause here is specific. The gradient that leads out of the plateau comes from inputs that become too rare for SGD ever to draw one. The proof follows the discrete recursion itself, and the source does not say whether a diffusion with the right covariance would escape. That comparison is a small, concrete case of the question on this page, since a Gaussian noise term replaces the effect of a rare input by frequent small kicks.

## What a solution would have to show

A solution to the question in the Gaussian setting would compare the discrete first exit time from a basin with the continuous-time first exit time at a horizon growing exponentially in the inverse learning rate, and allow a state-dependent, anisotropic noise covariance. It would have to avoid the two limitations that separate the known results: the weak-error bounds of [[li2022uniform]] and [[feng2019uniform]] are of order $\eta^2$ but either require strong convexity or hold only inside a ball on which every random loss is strongly convex and for test functions supported inside; and the direct exit-time bound of [[nguyen2019first]] requires a scalar Gaussian coefficient and stable Lévy noise with independent identically distributed components, and a step-size condition that gets stricter with the horizon.

Equivalently, a proof could establish a uniform-in-time weak comparison over the exponentially long horizon for test functions that detect crossing the basin boundary, or could directly compare the hitting times through a coupling or large-deviation argument for the discrete and continuous paths. Such a proof would need to control the accumulated discretization error over the exponentially many steps without paying a linear factor in the number of steps, and to handle the anisotropic covariance near the minimum and near the saddle, where the noise matrix may become degenerate or vary with the parameters. It would also need to say whether the conclusions of the heuristic Kramers theory of [[xie2021diffusion]] survive the discrete-to-continuous passage.

An answer could also be negative: a theorem showing that for some explicit objective and anisotropic covariance the discrete exit-time distribution is not asymptotic to the continuous one at the escape scale, for example because discretization bias accumulates or because heavy-tailed jumps bypass the diffusion. An experiment would measure the exit-time distribution of discrete SGD at several step sizes and horizons, with noise covariance aligned with the Hessian or anisotropic in a controlled way, and compare it with the continuous diffusion prediction.

## Approaches tried

- **Finite-time weak expansion.** [[li2017stochastic]] proves that the first- and second-order stochastic modified equations are weak approximations of SGD over any fixed time interval, using moment matching for one step and weak convergence of discretizations. The constant depends on the terminal time, and the result says nothing about horizons growing as the learning rate falls. [[hu2017diffusion]] extends the weak analysis of nonconvex SGD to fixed time intervals and separately analyses the continuous diffusion's exit times.

- **Uniform-in-time backward error analysis.** [[li2022uniform]] obtains exponential decay in time of the derivatives of the solution of the backward Kolmogorov equation under strong convexity of the expected loss, which makes the error uniform in the number of steps for a modified diffusion; for a general nonconvex loss the same method gives only a logarithmic horizon. [[feng2019uniform]] replaces global strong convexity by local strong convexity of each random loss in a ball, keeps the iterates inside that ball by a gradient bound at the minimum, and expands the backward Kolmogorov solution as a truncated formal series.

- **Large deviations and Kramers theory for the continuous diffusion.** [[hu2017diffusion]] applies large-deviation asymptotics for randomly perturbed dynamical systems to the diffusion near a nondegenerate local minimum and proves the exponential mean exit time, but not for discrete SGD. [[xie2021diffusion]] performs a Kramers calculation for anisotropic Hessian-proportional Gaussian noise and checks its scaling in experiments, without a rigorous derivation from discrete SGD at the escape scale.

- **Anisotropic local indicators and heavy-tailed time changes.** [[zhu2019anisotropic]] compares the short-time escaping efficiency of anisotropic and isotropic Gaussian covariance and proves an order-of-magnitude inequality under alignment with the top Hessian eigenvector. [[mori2022power]] converts multiplicative Gaussian noise for the mean-square loss into an additive-noise diffusion on the logarithm of the loss to obtain a power-law rate. [[simsekli2019tail]] invokes continuous-time Lévy metastability in one dimension and records the discrete process as open.

- **Bounding rare events along the exact recursion.** [[zhao2026rare]] avoids the diffusion altogether. It bounds the total probability that SGD ever draws an input on which the two units differ, while weight decay makes such inputs rarer at each step. The bound holds up to times exponential in $1/\eta$, for one network with two units.

- **Direct first-exit comparison.** [[nguyen2019first]] bounds the difference between discrete and continuous non-exit probabilities at a fixed finite horizon, for isotropic Gaussian noise and stable Lévy noise with independent identically distributed components, using a Girsanov change of measure, a weak reflection principle between grid points, and an explicit step-size condition that depends on the horizon. The bound shows that the two processes are close for sufficiently small step sizes at that horizon, but the dependence of the step-size bound on the horizon prevents taking the horizon to be exponential in the inverse step size.
