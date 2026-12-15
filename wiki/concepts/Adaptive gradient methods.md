---
type: concept
summary: "Adam and its relatives: per-coordinate step sizes, sign-descent behaviour, and why they dominate for transformers."
home: "[[Optimization]]"
prerequisites: ["[[Gradient descent]]", "[[Stochastic gradient descent]]", "[[Momentum]]"]
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> Adaptive optimizers scale the step of each coordinate by the running average of its gradient and of its square, which makes the update behave like sign descent times a variance-adaptation factor: expected to help on a stochastic quadratic problem that is noisy, ill-conditioned and diagonally dominant, and, in a simplified imbalanced setting, immune to a class frequency that slows gradient flow, provably non-convergent on a constructed three-step cyclic problem unless the hyperparameters are chosen carefully, and still unexplained in the regime where they matter most, transformer pre-training.

**Adaptive gradient methods** are optimizers that set the step of every coordinate by a running average of that coordinate's past gradients, instead of taking one step for the whole vector. [[kingma2015adam]]'s [[Adam]] is the standard one: it divides a bias-corrected running average of the gradient by the square root of a bias-corrected running average of its square (with a small constant in the denominator), and it is used to train transformers, ResNets and linear models, where [[Stochastic gradient descent|SGD with momentum]] often needs careful tuning. The theory is split in two. On the one hand the update can be written as an algebraic factorization, sign descent times a variance factor, and both of its pieces have been analysed: Adam provably converges for a fixed objective with a large second-moment decay rate, and there are constructed problems on which it does not converge to the optimum. On the other hand the empirical advantage over SGD on transformers has no complete account: the open problem [[Why adaptive methods beat SGD on transformers]] records what is known and what would be needed. This page states what the sources prove, where each result holds, and where the theory stops.

No figure of this wiki computes an update direction or plots the sign of a gradient along training, so the page shows none.

## Intuition

An adaptive method asks, in each coordinate, how big has the gradient been, and takes a step whose size depends on that answer. The extreme is [[Sign descent (definition)|sign descent]], which discards the magnitude entirely and moves every coordinate by one unit of its sign; [[Adam]] is sign descent times a factor that shrinks coordinates whose gradients are noisy relative to their mean, and the source of the factorization is [[balles2018dissecting]]. The factor has an interpretation: it closely approximates the optimal factor $2\rho_i-1=\operatorname{erf}[(\sqrt{2}\varepsilon_i)^{-1}]$ for the sign of a Gaussian stochastic gradient, so Adam is an approximate realization of variance-adapted sign descent, with the caveat that it applies the factor to the sign of the averaged gradient rather than to the sign of a single stochastic gradient.

The same quantity has two readings. A coordinate whose gradient is large and consistent keeps a step close to the learning rate; a coordinate whose gradient is small and noisy is scaled up or down by the ratio of the two running averages. Under class imbalance, a gradient step is proportional to the frequency of the class that produced it, so rare classes are learned slowly; a sign step is blind to the frequency, which is the mechanism [[kunstner2024heavytailed]] measure across class frequencies. What the factorization does not say is which reading is the useful one: [[balles2018dissecting]] show that the sign is what drives the advantage and also what drives the generalization failures of their examples, while the variance adaptation helps in their experiments without dominating them. Convergence of the method as a whole is proved elsewhere, under conditions on the objective and on the gradients: [[defossez2020simple]] and [[zhang2022adamconverge]].

## The smallest model that shows it

The smallest setting in which the two directions can be compared in closed form is the stochastic quadratic problem of [[balles2018dissecting]]: a quadratic loss with a positive definite Hessian $Q$ and Gaussian stochastic gradients whose covariance is $\nu^2 Q Q$. For any update direction, the expected decrease of one optimally sized step is $(\nabla\mathcal{L}^\top \mathbb{E}[z])^2 / (2\,\mathbb{E}[z^\top Q z])$, and both the gradient and the sign can be computed on it. The gradient's expression contains the term $\nu^2 \sum_i \lambda_i^3$, in which the noise interacts with the eigenspectrum of $Q$; the sign's has a milder dependence on the eigenvalues, with no such interaction, and the noise enters only through the element-wise success probabilities $\rho_i$. From the structure of the two expressions the source concludes that the sign can be expected to be beneficial on noisy, ill-conditioned problems with diagonally dominant Hessians, and says it is unclear to what extent those properties hold for real problems; it verifies the comparison on 100-dimensional instances. The result is local — one step at a point — and the source draws no general conclusion from it; the same page records where the sign fails: in the generalization examples of Wilson et al. (2017), the iterates of the adaptive methods and of sign descent are proportional to $\mathrm{sign}(X^\top y)$ and converge to solutions that generalize arbitrarily badly on some instances of the problem class, while the construction does not apply to m-SVAG, whose first step is a gradient step — the source draws no conclusion about m-SVAG's generalization from this.

> [!notation]
> - $Q$ — the Hessian of the quadratic loss, positive definite; $\lambda_i$ its eigenvalues, as the source writes them.
> - $\nu^2$ — the scale of the stochastic gradient noise: the covariance of the sampled gradient is $\nu^2 Q Q$.
> - $\rho_i$ — the element-wise success probabilities of the sign direction in the source's bound (14): the $i$-th coordinate of the sign step matches the gradient's sign with probability $\rho_i$.
> - $\mathrm{sign}$ — the sign of a vector, taken entrywise: $+1$, $-1$ or $0$ in each coordinate.

## Formal statement

The statements below are the ones the page shows. Each names its source and where in the source it is found; the conditions each holds under are in its note.

Adam's update factorizes into a sign and a variance-adaptation factor:

![[Adam updates each coordinate by the sign of its averaged gradient times a variance-adaptation factor]]

The factorization is an identity; the source shows the factor is close to the one that minimizes the expected distance to the true update direction. On the stochastic quadratic problem above, the same source computes the expected decrease of one optimally sized step under both directions:

![[On a stochastic quadratic problem the sign direction is expected to be beneficial when the problem is noisy, ill-conditioned and diagonally dominant]]

The reading the source draws from the two expressions is heuristic — one step at a point, in a model problem — but it is the formal version of the intuition above, and it is the one the wiki states.

The convergence side is a story of three results, and the order in which they were proved is itself a result. [[defossez2020simple]] prove convergence of Adam and Adagrad under a strong set of conditions — smooth objective, almost sure sup-norm bound on the stochastic gradients, step sizes that do not decay with the step index (for Adagrad $\alpha_n=\alpha$; for Adam $\alpha_n=\alpha\sqrt{(1-\beta_2^n)/(1-\beta_2)}$, multiplied by $1-\beta_1$ with momentum):

![[Adam and Adagrad converge to a critical point at a rate that decays like the inverse square root of the number of steps up to a logarithm]]

[[reddi2018convergence]] show that the conditions are not cosmetic: on a three-step cyclic problem with linear losses, Adam does not converge to the optimum for $\beta_1 = 0$ and $\beta_2 = 1/(1 + C^2)$ with $C > 2$, and the cause is the exponential moving average of the squared gradient, which lets the effective learning rate grow. Their [[AMSGrad]] keeps the running maximum of the average and fixes the convergence proof.

![[Adam on a simple convex problem converges to a point that is not the minimizer]]

[[zhang2022adamconverge]] resolve the tension: the counterexamples of the previous paper change the number of terms of the finite-sum objective with the hyperparameters, while practice fixes the objective first. With the objective fixed, vanilla Adam converges to a neighbourhood of the critical points at a rate that decays like the logarithm of the number of steps over its square root, provided the second-moment decay rate is above a threshold that depends on the sample size; and the paper proves that when the objective (the finite-sum function class) is allowed to change with the hyperparameters, divergence returns, recovering the counterexample.

![[Vanilla Adam converges when the second-moment decay rate is large and the first-moment decay rate stays below its square root]]

What is proved on the advantage is the imbalance result of [[kunstner2024heavytailed]], in its stripped-down continuous-time setting: gradient flow decreases the loss of a class at a rate proportional to the inverse of its frequency, while sign descent decreases it exponentially fast whatever the frequency — a separation the source's experiments show across class frequencies on transformers, ResNets, ViTs and linear models, and read as a key factor in Adam's advantage on language models, which the paper says it does not claim is the only reason for the gap.

![[Under heavy-tailed class imbalance gradient descent is slow on the low-frequency classes while sign descent is not]]

## Evidence and limits

The advantage of adaptive methods on transformers is documented by their success, but [[xiong2020layer]] show that the standard Post-LN recipe needs learning-rate warmup with Adam and with SGD alike: a Post-LN transformer trained without warmup reaches 8.45 BLEU on IWSLT 2014 German-English against around 34 with it, and their mean-field analysis attributes the need to the large expected gradients near the output layer at initialization, which a large learning rate makes unstable; a Pre-LN transformer trained without warmup reaches comparable results. On the other side, [[altintas2023disentangling]] measure that Adam breaks the linear mode connectivity that SGD with momentum keeps between two runs from the same initialization: for a four-layer linear network the test error barrier is 47.74 percentage points for Adam at its high learning rate and 0.07 for Adam at its medium learning rate, against 0.06 and 0.02 for SGD with momentum at its high and medium learning rates, and the paper attributes the general difference to Adam's adaptivity. What that means for generalization is open: the sign aspect is what [[balles2018dissecting]] isolate as the part that generalizes badly in their examples, and the wiki's planned page [[Optimizer-dependent implicit bias]] collects what is known on both sides.

The regularizers are a separate result of their own paper, not a consequence of the convergence theorems above: [[loshchilov2019decoupled]] prove that L2 regularization and weight decay are equivalent for standard SGD when the L2 coefficient is rescaled by the learning rate, but not for an adaptive optimizer whose preconditioner is not a multiple of the identity, because the gradient of the L2 penalty is scaled by the preconditioner along with the gradient of the loss; their [[AdamW]] decouples the decay step from the loss-based update, which the paper reports has been adopted by many researchers and implemented in TensorFlow and PyTorch.

![[L2 regularization and weight decay are not equivalent for Adam]]

What the run settles at under the decoupled decay is a separate story, proved in [[wang2026residence]]: with the decay small and fixed, the full state of [[AdamW]] — position and both moment estimates — resides near an equilibrium of its state field that the decay has shifted away from a critical point of the loss, and on a two-well objective the escape from a well takes a mean accumulated time exponential in the inverse step size. The statements are on [[Convergence of Adam]], together with the conditions they hold under.

And the hyperparameters: the convergence results of [[defossez2020simple]] and [[zhang2022adamconverge]] both name step sizes and decay rates that differ from the defaults, and [[defossez2020simple]] state plainly that with the default parameters Adam does not converge — a statement the paper sets beside the method's practical success, suggesting that it moves away from the initialization faster than Adagrad, which might explain that success; the paper calls its almost-sure gradient bound a strong assumption. The counterexample of [[reddi2018convergence]] is worst-case by construction, and the threshold [[zhang2022adamconverge]] measures on MNIST and CIFAR-10 is much weaker than the one its bound proves.

The stochastic quadratic problem fixes the noise and the curvature by hand; the imbalance setting is, as its source calls it, oversimplified and biased towards sign descent, and its theorem is about gradient flow and continuous-time sign descent, not about Adam with momentum and bias correction. The open problem [[Why adaptive methods beat SGD on transformers]] is the place where the gap is recorded.

## Relation to other ideas

Adaptive methods sit on three sides of this wiki. Against [[Momentum]], which averages the gradient over time to damp oscillations, the adaptive methods average the squared gradient over time to damp coordinates; Adam is the combination of the two, and the convergence results of [[defossez2020simple]] prove the momentum dependence $(1-\beta_1)^{-1}$ explicitly. Against [[Learning rate schedules and warmup]], the adaptive methods replace the schedule by a coordinate-wise one; the warmup result above shows the two interact, since the paper that measures it attributes the need for warmup to the large expected gradients near the output layer of a Post-LN transformer at initialization, and cites the earlier claim that warmup reduces the variance of the adaptive learning rate in Adam, made in [[liu2020variance]], which proposes [[RAdam]], an Adam whose rectified step needs no warmup. Against [[Weight decay]], the decoupling result says the adaptive scaling of the update is what makes the norm penalty and the decay different objects, and [[AdamW]] is the practical answer.

The sign aspect connects to the geometry of the update: sign descent is the steepest descent step in the limit norm, and the planned page [[Second-order and natural gradient methods]] is the other approximation of curvature that the literature takes. The generalization side connects to [[Optimizer-dependent implicit bias]] and to the generalization failures of the sign that [[balles2018dissecting]] isolate. The noise side connects to [[Heavy-tailed gradient noise]], which measures the tails of the gradient noise that the variance-adaptation factor of Adam is built from; the imbalance side connects to [[kunstner2024heavytailed]], whose experiments the page records. What remains open is collected in [[Why adaptive methods beat SGD on transformers]].