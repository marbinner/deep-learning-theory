---
type: open-problem
summary: "Under which parameterizations do diffusion and flow matching yield the same predictor after a finite number of gradient updates on the same examples?"
home: "[[Open problems]]"
prerequisites: ["[[Flow matching]]", "[[Diffusion models]]"]
status: open
review: draft
---

> [!open]
> Under which parameterizations do diffusion and flow matching yield the same predictor after a finite number of gradient updates on the same examples?

**Matching diffusion and flow training** asks when two training procedures that are described as equivalent in the population or infinite-capacity limit remain the same after a finite number of gradient updates on a fixed set of examples. The papers cited below state such equivalences as equalities of expected gradients ([[lipman2022flow]], Theorem 2), of optimal predictors or denoisers ([[lipman2024flow]], Section 10.3; [[martin2026beyond]], Section 1), or of population training objectives up to timestep reweighting ([[kim2026analyzing]], Proposition 1).

## The question

No source on this page states the question as a single conjecture, so this page writes no conjecture of its own for it. The question is precise enough that a solution could be recognized if it names the following objects: an architecture and a parameterization of the diffusion or flow-matching target; a common initialization and a fixed finite sequence of training examples with a specified batch order; an optimizer and learning rate schedule; a finite number of gradient updates; and a common output in which the two trained models are compared, such as the induced [[Denoiser|denoiser]] or velocity field at a fixed time. The answer could be a theorem giving conditions under which the two procedures produce the same predictor on those examples, or a counterexample showing a setting in which they do not.

The question is whether the algebraic identities among targets and losses imply that two parameterizations also reach the same predictor after a finite number of gradient updates on finite examples ([[martin2026beyond]]; [[kim2026analyzing]]; [[jin2026understanding]]).

## What is known

The first known fact is population gradient equivalence for the conditional and marginal flow-matching objectives. Under positivity of the marginal density, the two objectives have gradients with respect to the parameters that are equal in expectation, so a conditional objective gives an unbiased gradient estimator for the marginal one ([[lipman2022flow]], Theorem 2). The statement notes explicitly that this is an equality of expectations, not an identity between finite batches.

![[The conditional flow matching loss has the same gradients as the flow matching loss]]

A second class of results relates diffusion and flow matching through their algebraic targets. The survey of [[lipman2024flow]] describes diffusion training as a special case of flow matching with Gaussian probability paths and the $x_0$-prediction parameterization (Section 10.3), and states that the different velocity and denoiser parameterizations are theoretically equivalent, while noting singularities at the noise endpoint. For the linear interpolation between source noise $X_0$ and clean data $X_1$, [[martin2026beyond]] derives the denoisers induced by $x_1$-, $v$- and $x_0$-prediction and shows that all three recover the same optimal denoiser in the infinite-capacity limit.

![[All three flow matching parameterizations recover the same optimal denoiser]]

A third result separates the prediction space from the loss space. Fixing the prediction space $u$, changing the loss space to $s$ is exactly a timestep reweighting of the squared prediction error, and all loss spaces share the same Bayes-optimal predictor; the source collects the nine weights in a table and notes that finite-capacity and optimization effects can still make the losses perform differently ([[kim2026analyzing]], Proposition 1 and Table 1). The source also proves bottleneck lower bounds that distinguish prediction spaces in a finite network (Theorem 4 and Corollary 5).

![[Changing the loss space reweights timesteps without changing the Bayes-optimal predictor]]

The finite-architecture side is developed for an explicit input bottleneck by [[kang2026noise]]. When the noisy observation $Y_t = X_1 + \sigma_t\varepsilon$ reaches the network only through a deterministic linear encoder of rank $r<d$, even an unrestricted decoder cannot recover the discarded Gaussian directions. The source proves a noise-recovery risk of at least $d-r$ and an induced clean-image denoising error of at least $\sigma_t^2(d-r)$ at every noise level for noise prediction (with optimal risk $\sigma_t^2(d-r)+O(1)$ as $\sigma_t\to\infty$), while direct image prediction retains a bounded optimal risk under the same bottleneck (Theorem 1 and Corollary 2). Output preconditioning can attenuate or cancel the discarded-noise term (Theorem 3 and Corollary 4), and the source's JiT experiments on ImageNet-256 show that prediction parameterization and preconditioning change measured denoising loss and FID.

![[A linear input bottleneck imposes a denoising floor on noise prediction but not image prediction]]

A still more restricted model quantifies how the optimal prediction parameter changes with data geometry. [[jin2026understanding]] analyzes a single-layer linear diffusion model on whitened $d$-dimensional data embedded in $\mathbb{R}^D$, parameterizes the target as $u=kx-(1-k)n$, and proves that with the linear schedule, uniform time sampling and unit loss scaling the optimal population loss is minimized at $k^\star = D/(D+d)$ (Theorem 3.2). The source also shows that different prediction targets are related by a timestep-dependent error scaling $\kappa$ that acts as a loss weighting (Eq. (3) and Appendix A), and that time conditioning and loss choices shift the optimum in its controlled experiments.

![[The optimal generalized prediction target in a linear diffusion model is D over D plus d]]

The experiments reported in these sources evaluate training procedures on finite datasets and models. In [[kang2026noise]], under a $768\to128\to768$ bottleneck patch embedding on ImageNet-256, JiT noise prediction reaches FID $412.11$, image prediction $9.13$, velocity prediction $177.20$ and exact preconditioning $9.15$; the measured denoising losses approach the predicted bottleneck floor. In [[kim2026analyzing]], the nine prediction-loss combinations are evaluated on U-Net and JiT across CIFAR-10, Imagenette and ImageNet-256, and the loss-space ordering and compression effects depend on the architecture and regime. In [[jin2026understanding]], the learned $k$ tracks the closed-form $D/(D+d)$ within $0.027$ across the dimension sweep under the exact linear-model assumptions, and moves when time conditioning or loss weighting changes. Whether two parameterizations produce the same predictor after the same finite number of gradient updates is the question of this page.

## What a solution would have to show

A solution would have to state a finite-step result at the level of parameters or induced predictors, not only population objectives. Concretely, with the same initial parameters, the same finite examples in the same order and minibatches, and the same optimizer and step count, one would need either an equality of the induced denoisers or velocity fields, or a counterexample in which they differ.

The flow-matching and loss-space equivalences are deterministic statements about expectations or exact minimizers ([[lipman2022flow]]; [[martin2026beyond]]; [[kim2026analyzing]]). The bottleneck result bounds the risk of the best decoder under a rank-$r$ linear encoder ([[kang2026noise]], Theorem 1 and Corollary 2), and the generalized-target result gives the population optimum of a single linear layer ([[jin2026understanding]], Theorem 3.2). A solution would therefore need to control the difference between the two update directions, or exhibit a setting where algebraic conversion changes the trajectory, such as a nonlinear parameterization in which the parametrized loss gradients are not related by the same algebra that relates the targets.

## Approaches tried

**Population and algebraic unification.** [[lipman2022flow]], [[lipman2024flow]], [[martin2026beyond]] and [[kim2026analyzing]] show that diffusion and flow matching share the same conditional objectives and optimal denoisers under Gaussian or linear-interpolation paths, up to prediction and loss parameterization. They establish the starting point for any finite-step comparison but stop at population expectations, infinite capacity or exact minimizers.

**Learning dynamics of a linear model.** [[jin2026understanding]] computes the equilibrium and optimal loss of a single-layer linear denoiser on low-dimensional data and derives the optimal generalized prediction target $k^\star = D/(D+d)$. This goes beyond static algebra to the optimum of a learning problem, but the model is linear and the result is an equilibrium of the population objective rather than a finite number of gradient updates on finitely many examples.

**Architectural obstruction.** [[kang2026noise]] and [[kim2026analyzing]] prove lower bounds when an architectural bottleneck discards input directions, showing that noise and image prediction need not be equally representable even when their population-optimal denoisers agree.

**Empirical comparison of training procedures.** [[kang2026noise]], [[kim2026analyzing]], [[martin2026beyond]] and [[jin2026understanding]] report differences in loss, FID or learned target parameter across parameterizations and architectures. Those sources report their experiments on the datasets, models and budgets described in their sections. In [[kim2026analyzing]], the loss-space ordering is stated as heuristic (Proposition 2 and Section 4.1), and the JiT and U-Net comparisons are empirical (Section 5); [[kang2026noise]] and [[jin2026understanding]] likewise report empirical comparisons of denoising loss, FID or learned target parameter.
