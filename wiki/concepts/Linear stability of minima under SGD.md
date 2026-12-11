---
type: concept
summary: Which minima the linearized dynamics of stochastic gradient descent stays near, set by its learning rate, its batch size and the curvature at the minimum.
home: "[[Optimization]]"
prerequisites: ["[[Gradient descent]]", "[[Stochastic gradient descent]]", "[[Sharpness]]"]
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> At an interpolating minimum, the linearized dynamics of stochastic gradient descent is bounded in mean square exactly when its learning rate is at most a threshold set by the per-sample curvatures and the batch size; the threshold never exceeds the full-batch value two over the sharpness, and it can fall below it when the per-sample curvatures differ.

**Linear stability** asks which minima an optimizer can remain near, as opposed to which minima a run reaches. Near a minimum the training objective is close to a quadratic, and one step of the optimizer becomes a linear map applied to the deviation from the minimum; the minimum is linearly stable if that map does not amplify the deviation, or, for a stochastic method, if it does not amplify the deviation's second moment. The question matters because the learning rate and the batch size of a run, which are chosen before training, decide which curvatures the dynamics tolerates: a minimum that is stable at one step size is unstable at a larger one, and the same minimum can be stable at one batch size and unstable at a smaller one. The answer is classical for [[Gradient descent (definition)|gradient descent]], where a quadratic minimum with a positive definite Hessian is stable exactly when the step size times the largest eigenvalue is below two, the threshold of the [[Edge of stability]]. For [[Stochastic gradient descent (definition)|stochastic gradient descent]] the curvature at each step is that of a random batch, and [[mulayoff2024exact]] derive the exact threshold at an interpolating minimum; [[ma2021linear]] define stability at every moment order and bound the moments of the per-example gradients at a stable minimum.

The page is about a local property of a minimum, not about the trajectory that reaches it. The threshold is exact in the restricted class of interpolating minima, and the general case of a minimum that only the average loss has is open.

## Intuition

Write $u_t$ for the deviation of the parameters from a minimum $\theta^\star$ at step $t$, and linearize one step around the minimum. The per-example Hessians $H_i$ are the curvatures of the losses on the individual training examples, and the step averages them over the batch:

$$u_{t+1} = \left( I - \frac{\eta}{B} \sum_{i \in \mathcal{I}_t} H_i \right) u_t .$$

With the whole training sample as the batch, the matrix $I - \eta H$ is the same at every step, and in the eigenbasis of the Hessian $H$ the coordinates decouple: the coordinate along an eigenvector with eigenvalue $\lambda$ is multiplied by $1-\eta\lambda$ at every step. It decays if and only if $\lvert 1-\eta\lambda \rvert < 1$, that is $\eta\lambda < 2$. The largest eigenvalue is the [[Sharpness (definition)|sharpness]], so the full-batch threshold is $2/\lambda_{\max}(H)$, the value that [[Gradient descent diverges on a quadratic above the stability threshold]] states for a quadratic and that [[Edge of stability]] is about.

With a mini-batch the multiplier is random at every step, drawn from the per-sample Hessians. Its mean is $I - \eta H$, so the mean of the deviation decays under the same condition as full-batch gradient descent and with the same threshold. The second moment is different. The multiplier at one step enters twice, and the second moment grows unless the average of the squared multiplier is at most one. When the per-sample Hessians differ, that average is larger than the square of the mean, so a step size that is stable for the mean can be unstable for the second moment: the iterates are pulled back on average but kicked away with a variance. This is why linear stability in the mean square sense is the stricter and the relevant notion for a stochastic method, and why the exact threshold can be below $2/\lambda_{\max}(H)$ unless the per-sample Hessians are all equal.

Two features of the threshold follow from the linearization. The first is that the threshold depends on the whole matrix of second moments of the per-sample Hessians, not on the sharpness alone: what matters is how much the curvature varies across examples, and in which directions. The second is the null space of $H$. At an interpolating minimum every per-sample gradient vanishes, so a displacement in a direction of zero curvature is not pushed back by any example, and the component of $u_t$ there stays at its initial value at every step. The statement about stability is therefore about the directions in which the Hessian has positive curvature.

## The smallest model that shows it

Take two training examples in one parameter, with per-example Hessians $H_1 = 1$ and $H_2 = 3$, and a batch of one example drawn uniformly at each step. The Hessian at the minimum is $H = 2$, the weight of the per-sample Hessians is $\rho = (n-B)/(B(n-1)) = 1$, and the matrices of the threshold are $C = 2$ and $D = (1+9)/2 = 5$. The mean square stability threshold is $2C/D = 4/5$.

The full batch has the threshold $2/\lambda_{\max}(H) = 1$, so the single-example batch is stable on a strictly smaller interval of step sizes, as the monotonicity in the batch size says. At a step size of $0.9$, between the two thresholds, the mean of the deviation is multiplied by $(0.1 - 1.7)/2 = -0.8$ at every step and decays, but the second moment is multiplied by $(0.1^2 + 1.7^2)/2 = 1.45$ and grows. At the threshold $0.8$ the second moment is multiplied by exactly $(0.2^2 + 1.4^2)/2 = 1$: the instability begins there. The example is the theorem below evaluated at these numbers, not a separate finding.

This is the smallest case in which the batch size matters. If both examples had the same Hessian, $D$ would equal $H^2$ for every batch size, the multiplier would be the same for every batch, and the threshold would be the full-batch one: a batch of one example carries noise only through the differences between the examples.

## Formal statement

The property that the results are about is stability of the linearized dynamics at a moment order.

![[Linear stability of a minimum under stochastic gradient descent]]

The class of minima for which the exact threshold is known is the one in which every example is at its own minimum.

![[Interpolating minimum (definition)]]

The quantity that the exact result determines is the largest step size at which the second moment stays bounded.

![[Mean square stability threshold of stochastic gradient descent]]

The exact statement is the following.

![[Mean square stability of SGD at an interpolating minimum]]

The theorem says three things. The deviation in the null space of the Hessian does not move. The squared deviation in the other directions is bounded from above for all time exactly when the step size is at most $\eta^\star_{\mathrm{var}}$, and it converges to zero when the step size is strictly below it. The threshold is two over the largest eigenvalue of $C^{+}D$, a generalized sharpness: the sharpness $\lambda_{\max}(H)$ is the value that the same expression takes when the per-sample Hessians are all equal to $H$. For a full batch the threshold is $2/\lambda_{\max}(H)$; for one example it is the smallest of the family.

The batch size enters through the weight $\rho = (n-B)/(B(n-1))$, which is one for a batch of one example, zero for the full batch, and about $1/B$ when the sample is much larger than the batch. The threshold decreases as that weight grows, and the next result states this in terms of the batch size.

![[The SGD stability threshold is non-decreasing in the batch size]]

A smaller batch can therefore only shrink the interval of step sizes at which a minimum is stable, and the full batch has the largest interval. The paper also shows that the threshold of a mini-batch equals that of a process that takes a full-batch step with probability $1-\rho$ and a single-example step with probability $\rho$, which is about one over the batch size, so the threshold is close to the full-batch one already at moderate batch sizes ([[mulayoff2024exact]], Proposition 7). A bound on the batch size at which the two thresholds are within a factor of one another follows (Proposition 8).

The exact threshold needs the largest eigenvalue of a matrix whose dimension is the square of the number of parameters. Two necessary conditions are computable from the Hessian, the per-example Hessians and the batch size alone.

![[A necessary condition for mean square stability of stochastic gradient descent]]

The first bound has a direct reading. At a minimum that is stable at step size $\eta$, the sharpness plus the variance of the per-sample curvature along the top Hessian direction, divided by the sharpness, is at most $2/\eta$. When the per-sample Hessians agree along that direction the variance is zero and the condition is the full-batch one, $\lambda_{\max}(H) \le 2/\eta$; when they disagree, the condition is stricter. Both inequalities bound the threshold from above, so they are necessary for stability and not sufficient.

A different necessary condition bounds the per-example gradients themselves, at every moment order.

![[Per-example gradient moments at a linearly stable minimum]]

For $k=1$ the bound is independent of the batch size, and it says that the average squared norm of the gradient of the model output on each example, at a stable interpolating minimum of the squared loss, is at most $2p/\eta$. The source calls that average the flatness of the minimum, which is the trace of the Hessian in its convention for the squared loss, so a stable minimum has bounded flatness as well as bounded sharpness. Higher orders bound the higher moments, which is what [[ma2021linear]] calls the non-uniformity of the minimum at $k=2$.

## Evidence and limits

The results above are theorems about the linearized dynamics. They say what happens to a small deviation from a minimum under the exact update linearized at that minimum; they do not say that the nonlinear run converges to it, and the source is explicit that the nonlinear iterates can leave a linearly unstable minimum for another point where the generalized sharpness is lower. Whether stochastic gradient descent has the self-stabilizing mechanism that has been shown for gradient descent is left open by [[mulayoff2024exact]].

The exact threshold is stated for interpolating minima, and the source extends it to the broader class of regular minima, at which the per-sample Hessians are positive semidefinite but the per-sample gradients need not vanish. There the iterates perform a random walk in the null space of the Hessian, and the threshold is a statement about the orthogonal complement only. For a minimum that is not regular, the paper gives no threshold.

The mean square notion is one of several. [[mulayoff2024exact]] contrasts it with stability in probability, which is weaker and under which the set of stable step sizes need not be an interval; the paper says that the extensive experiments it cites did not find the larger step sizes that stability in probability would allow. The threshold of this page is therefore a threshold for the second moment, not the boundary beyond which every run diverges.

The derivations rest on the exact second-moment recursion at an interpolating minimum, which [[mulayoff2024exact]] attributes to [[ma2021linear]]. The definition of stability at every moment order and the moment bound are those of [[ma2021linear]]; that paper also uses the bound to control the gradient of the model function with respect to its input, and through it a Sobolev seminorm, which is outside the subject of this page.

The source tests the prediction on single-hidden-layer ReLU networks trained on a subset of MNIST with a quadratic loss, from one initialization and with a learning-rate warm-up, and reports the sharpness of the minima that the runs reach.

![[SGD reaches the edge of its mean square stability region on MNIST]]

Two limits apply to that test. The generalized sharpness itself is not computed; the paper computes lower bounds on it instead, and reads the stability of the runs from the bound that the experiment optimizes. And the test is one architecture, one dataset and a quadratic loss, at a single initialization, so it is an observation about that setting.

No figure of this wiki plots the linear stability of stochastic gradient descent at a minimum: the figures on stability show full-batch gradient descent, whose sharpness rises to $2/\eta$ along a trajectory, and a simulation of that process would not be the comparison of minima at fixed curvature that the statements here are about. The page therefore shows no figure.

## Relation to other ideas

The threshold is the stochastic counterpart of the one that [[Gradient descent diverges on a quadratic above the stability threshold]] states: for a quadratic, a full-batch step diverges along an eigendirection when the eigenvalue is above $2/\eta$, and the theorem of this page reduces to the same value at $B=n$. [[Edge of stability]] is the regime in which a full-batch run reaches that value along its trajectory and stays there, and [[Self-stabilization]] is the mechanism that keeps it there. The page's subject is the stability of a fixed minimum, so its threshold is the full-batch value $2/\lambda_{\max}(H)$, while the catapult setting of [[Learning rate above the initial stability threshold]] instead puts the learning rate above $2/\lambda_0$, the threshold set by the curvature at initialization, which is a different quantity.

> [!notation]
> - $\lambda_0$ — the top eigenvalue of the neural tangent kernel at initialization: the curvature at initialization in the catapult model.

[[ma2021linear]] says that the linear stability theory can explain the fast escape of stochastic gradient descent from sharp minima, and [[mulayoff2024exact]] reads its monotonicity in the batch size as consistent with smaller batches reaching minima of lower sharpness. A stable minimum must have a generalized sharpness at most $2/\eta$, and because the threshold is non-decreasing in the batch size, a smaller batch lowers it. [[Flat minima]] is the hypothesis that such minima generalize better, which is a separate question and is contested; the stability threshold says which minima the linearized dynamics can remain near, not which of them generalize.

The covariance of the iterates in the orthogonal complement of the null space is the other side of the threshold. Below it the covariance of that component has a limit, and [[mulayoff2024exact]] gives that limit at a regular minimum in closed form (Theorem 12). A quadratic loss with Gaussian gradient noise has a Gaussian stationary distribution, whose covariance solves a Lyapunov equation, as [[Constant-step-size SGD has a Gaussian stationary distribution]] derives under a small step size and the stochastic differential equation approximation, and [[SGD as a Bayesian sampler]] reads that law as a Gibbs distribution at a temperature set by the optimizer when the noise covariance is isotropic.

The moment bound of [[ma2021linear]] says that a linearly stable minimum of the squared loss has bounded per-example gradient moments at every order, and not only bounded curvature. [[Implicit regularization of SGD]] is the account of which minima the noise of the algorithm favours; the stability results on this page say which minima the linearized dynamics can remain near, and the two are separate questions.

What remains open is the general case. The exact threshold is known at interpolating and regular minima, and for a minimum that is only a minimum of the average loss the source gives no threshold. The mechanism that would stabilize a stochastic run above its threshold, by analogy with the [[Edge of stability]], is stated as an open question.