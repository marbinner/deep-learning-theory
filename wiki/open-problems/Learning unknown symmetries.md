---
type: open-problem
summary: "When can a network discover a symmetry from examples with the same sample complexity as a network built to respect it?"
home: "[[Open problems]]"
prerequisites: ["[[Sample complexity of invariance]]", "[[Equivariant networks]]"]
status: open
review: draft
---

> [!open]
> When a data distribution and target are invariant under an unknown group of transformations, when can a network trained on examples discover that symmetry with the same sample complexity, as a function of the input dimension and the number of orbit directions, as a network whose architecture is built to respect it?

## The question

The question asks for a comparison of two learners on the same task: one that is told the symmetry and has it built into its architecture or hypothesis class, and one that receives only labelled examples and must recover the invariant target, or the symmetry itself, from them. The benchmark for the comparison is the sample complexity of the symmetry-aware learner. The exact-symmetry results collected in [[Sample complexity of invariance]] show what that benchmark can be: for kernel ridge regression of an invariant target, a known symmetry multiplies the effective sample size by the group order and lowers the exponent of the rate to that of the quotient space, with a matching minimax lower bound. The question here is whether a learner that is not given the symmetry can discover it from data at the same rate.

No paper states this question as a conjecture, so the page states none; the closest statements are the open problems and empirical findings of the papers below. Two things are missing for a precise conjecture. First, one has to fix the unknown symmetry and the data distribution on which the comparison is made: a cyclic orbit of directions with a multi-index teacher ([[waber2026symmetry]]), a cyclic symmetry of images with one pose held out ([[perin2024neural]]), a three-dimensional rotational symmetry of molecules ([[shen2025training]]), an unknown subgroup of a finite reference group ([[soleymani2026efficient]]), or an unknown closed subgroup of a Lie group acting on a nonparametric regression problem ([[christie2024symmetry]]). These settings have different targets, different architectures and different notions of success. Second, one has to fix the resource being compared: the theorems below compare different training algorithms and sometimes only online stochastic gradient descent on spherical weights, while the empirical results measure the decay of an error during training rather than the number of samples needed by an equivariant model. What is missing is therefore not one theorem but a common statement in which the symmetry-aware and the symmetry-agnostic learners are compared under the same data distribution, the same target class and the same model budget.

The question is distinct from [[Approximate equivariance and sample size]]: there the symmetry is part of the task but is not enforced exactly, and the issue is the bias introduced by enforcing an imperfect symmetry. Here the data and target are assumed symmetric, and the issue is whether training can find the symmetry without being designed for it.

## What is known

The known results come in three layers. At one end, exact invariance with a known group has a sharp sample-complexity theory for kernel ridge regression, which is the baseline. At the other end, symmetry discovery among a finite family of subgroups has polynomial-time statistical guarantees for spectral estimators, and a two-step local estimator adapts to an unknown maximal Lie symmetry in nonparametric regression. Between them are two studies of trained networks: an empirical and neural-kernel study of a held-out pose in rotated images, and a training-dynamics study of equivariance error in molecular models, together with a model-specific sample-complexity separation for online spherical stochastic gradient descent on a cyclic multi-index teacher.

### The exact-symmetry benchmark

When the symmetry is known and built into the kernel, kernel ridge regression of an invariant target obtains the rate of the quotient space; the first result is the exact gain and the second shows the same conclusion on the sphere through the kernel spectrum.

![[Invariance multiplies the effective sample size of kernel ridge regression]]

![[An invariant kernel acts on more samples than its training set]]

These statements assume the group is known and the hypothesis class is exactly invariant. They supply the benchmark against which a symmetry-discovering learner would have to be measured.

### Symmetry-aware and symmetry-agnostic online SGD

The sharpest sample-complexity separation between a symmetry-aware and a symmetry-agnostic learner is proved for a cyclic multi-index teacher with Gaussian inputs and spherical online SGD by [[waber2026symmetry]]. The symmetry-aware procedures are a tied student, which shares one weight across the orbit, and an untied student trained on samples averaged over the whole cyclic group; the symmetry-agnostic procedure is the untied student without augmentation. For polynomial links with information exponent at least three, weight tying and full-group augmentation save a factor equal to the number of orbit directions, up to logarithmic factors, in the samples needed for weak recovery of one direction. For the pure quadratic link, the same factor, up to logarithmic factors, separates weak recovery of the teacher subspace.

![[Symmetry-tied and augmented online SGD recover a cyclic multi-index teacher with r times fewer samples]]

![[Symmetry-tied and augmented online SGD recover a quadratic cyclic multi-index subspace with r times fewer samples]]

The proofs show how the saving arises in this model: the untied population objective is additive across units, so each unit sees a drift smaller by the number of orbit directions while its stochastic fluctuations are smaller only by the square root of that number. Group augmentation averages each gradient over the orbit and leaves the population objective unchanged, so one unit of the augmented procedure behaves like the tied student up to lower-order terms. The matching lower bounds are non-escape bounds for the specified spherical SGD updates and step sizes, not bounds against all algorithms ([[waber2026symmetry]], Section 4).

### Neural kernels and trained networks on rotated images

[[perin2024neural]] studies a different side of the problem: whether standard classifiers extrapolate a cyclic symmetry from the classes and poses they see during training to a class whose upright pose is held out. The paper trains an MLP, a ConvNet and a ViT-S on partially observed rotated MNIST, and finds that out-of-distribution accuracy on the held-out pose is considerably lower than in-distribution accuracy for all three architectures, that training longer does not remove the gap, and that increasing the number of sampled rotation angles improves it. A neural-kernel analysis of the lazy regime explains the failure through a spectral error of kernel regression on a missing point of two interleaved classes.

![[Standard classifiers fail to extrapolate a held-out pose of rotated MNIST]]

![[Kernel regression on a missing point of two interleaved classes has spectral error]]

The spectral proposition is exact for a circulant Gram matrix on two interleaved classes. Its application to the rotated-MNIST digit orbits requires circularizing the empirical Gram matrix and symmetrizing the error, which the paper describes as an approximation not justified a priori ([[perin2024neural]], Section 4.4). The empirical failure is measured for finite-width networks on one task and is not a sample-complexity separation against an equivariant architecture.

### Loss decomposition and the speed of learning equivariance

[[shen2025training]] separates the training loss of a randomly augmented model into two parts: the error of the twirled prediction and the error measuring how far the twisted predictions are from being equivariant. Proposition 1 gives the decomposition exactly for mean-squared error under a group-invariant distribution and loss.

![[The MSE loss of a randomly augmented model splits into twirled-prediction error and equivariance error]]

The equivariance part is non-negative and vanishes exactly for equivariant models; for a general convex loss the source defines it as the difference between the total loss and the loss of the twirled prediction. The empirical study applies the decomposition to three molecular tasks with symmetry-agnostic architectures trained by their standard recipes, with rotation augmentation for Proteína and VoxMol and none for EScAIP: force-field prediction with EScAIP, conditional flow matching with Proteína and denoising voxelized atomic densities with VoxMol. In all three, the share of held-out loss from equivariance error falls to at most two percent within one to ten thousand training steps, and the paper attributes this to a better-conditioned loss landscape for the equivariance error.

![[Symmetry-agnostic molecular models learn 3D-rotational equivariance within ten thousand steps]]

The empirical result measures the share of loss attributable to equivariance error during training, not the number of examples needed to match an equivariant model. The paper reports exceptions at the smallest training sets of 500 and 5k examples for EScAIP, and it notes that equivariant models can still achieve higher test loss per GPU-hour because of their efficiency gap ([[shen2025training]], Sections 3.1 and 6).

### Discovering an unknown subgroup and adapting to a maximal symmetry

Two statistical settings give positive answers when the symmetry is unknown but belongs to a stated family. [[soleymani2026efficient]] assumes a known finite reference group and an unknown subgroup of bounded index, with the target drawn isotropically from the subgroup-invariant subspace. A randomized spectral-averaging procedure samples group elements, tests each by whether imposing its invariance reduces held-out error, and returns an exactly invariant estimator together with a generating set for the subgroup. In finite dimension the procedure runs in polynomial time and attains the minimax-optimal rate over invariant functions; in Sobolev spaces it attains the no-invariance Sobolev rate, and the source leaves the sharper invariant rate open.

![[Exact symmetry discovery for an unknown bounded-index subgroup has minimax-optimal risk in polynomial time]]

[[christie2024symmetry]] works instead with nonparametric regression on a compact space and a locally compact Lie group. A two-step estimator minimizes empirical squared error over a finite cover of closed connected subgroups on an independent sample, then symmetrizes a local base estimator over the selected subgroup. Under the source's Lipschitz-action and locality conditions, and for Hölder targets, the resulting estimator attains for each target the rate of its known maximal invariant subgroup, up to a constant depending on the subgroup class.

![[The Best Symmetric Estimator adapts to an unknown maximal symmetry at the known-symmetry rate]]

This adaptation result does not imply that the exact maximal subgroup can be recovered uniformly: two arbitrarily close Hölder targets with different maximal rotation subgroups cannot be distinguished with vanishing uniform Hausdorff error even with growing samples.

![[The maximal invariant subgroup cannot be estimated uniformly at a vanishing Hausdorff rate]]

Both discovery results concern estimators that are not neural networks trained by gradient descent. The first is limited to finite reference groups, bounded-index subgroups and targets drawn isotropically from the invariant subspace; the second uses a local nonparametric base estimator satisfying stated locality and optimality conditions and excludes non-connected subgroups and local symmetries from its search ([[soleymani2026efficient]], Sections 4.2–4.3; [[christie2024symmetry]], Sections 6.1–6.2).

## What a solution would have to show

A solution would fix a data distribution and target invariant under a group that is not known to the learner, fix a model class and a training procedure for the symmetry-agnostic learner, and compare it with a symmetry-aware learner that knows the group and has the same model budget. The comparison would have to be in sample complexity to a stated accuracy, or to weak recovery of the target or of the group, under the same assumptions on initialization, optimization and data.

In the positive direction, a theorem would show that the symmetry-agnostic trained network reaches the same rate as the symmetry-aware network, as a function of the input dimension and the number of orbit directions or group elements, up to constants or logarithmic factors. Each of the results above falls short of this in a specific place. The separation of [[waber2026symmetry]] compares two one-hidden-layer students trained by online spherical SGD on a cyclic multi-index teacher and proves only weak recovery; its lower bounds are non-escape bounds for those updates and learning rates, not for arbitrary algorithms, and the paper conjectures that the same separation persists when the number of orbit directions grows at least like the square root of the dimension and remains much smaller than the dimension, where a different proof mechanism is needed, while strong recovery, vanishing prediction error, general information-exponent-two links, squared loss and using only a subset of the group transformations remain open. The kernel theory of [[perin2024neural]] is in the lazy neural tangent kernel regime and does not bound a feature-learning network; the empirical failure of standard classifiers on rotated MNIST is not a sample-complexity theorem and does not compare with an equivariant model. The decomposition of [[shen2025training]] is a loss identity, and its empirical finding measures the speed at which equivariance error falls on three molecular tasks, not the sample complexity of a symmetry-agnostic model against an equivariant one. The discovery results of [[soleymani2026efficient]] and [[christie2024symmetry]] establish rates for spectral averaging and local regression estimators under exact invariances, not for gradient-trained networks.

In the negative direction, a solution would give a task and a model class on which no symmetry-agnostic learner can match the symmetry-aware rate, or show that the rate depends on the number of orbit directions in a way that no augmentation or weight tying can remove. The non-escape bounds of [[waber2026symmetry]] give such a statement in one model under restricted algorithms. A stronger negative result would separate all optimizers or a natural class of architectures, and would need to specify what counts as the symmetry-aware benchmark when the group itself is unknown. Nor do the two impossibility and scope limits above close this direction: [[christie2024symmetry]] shows that exact recovery of the maximal subgroup is impossible uniformly, while adaptation of the regression rate remains possible; [[soleymani2026efficient]] leaves open the optimal computational–statistical trade-off in Sobolev spaces and the case of infinite reference groups.

What is left out of every result is also part of the target statement. The model-specific theorems fix Gaussian inputs, a cyclic teacher and a link with a given information exponent; the empirical and kernel results concern rotations of images or molecules and finite-width or lazy networks; and the statistical discovery results choose their estimator by held-out error or by a cover of the subgroup space. A solution about a trained network would have to explain which of these choices corresponds to gradient training, and whether the sample complexity of discovering the symmetry can be bounded without a separate assumption that the target exposes the symmetry isotropically or by a separation condition.

## Approaches tried

**Weight tying and full-group augmentation.** [[waber2026symmetry]] compares a tied convolutional student, an untied student trained on group-averaged samples and an untied student without augmentation, all trained by online spherical SGD on a cyclic multi-index teacher. It proves a separation of the sample complexities by a factor equal to the number of orbit directions, up to logarithmic factors, for polynomial links of information exponent at least three and for the pure quadratic link. The approach stops at weak recovery of a direction or subspace, a one-hidden-layer student, Gaussian inputs, correlation loss, prescribed step sizes and lower bounds for the specified SGD procedures, not all algorithms.

**Neural-kernel theory and rotated images.** [[perin2024neural]] explains the failure of MLP, ConvNet and ViT-S classifiers to extrapolate a held-out pose of rotated MNIST with an infinite-width neural tangent kernel analysis. Proposition 4 gives the spectral error of kernel regression on a missing point of two interleaved classes as the inverse largest-frequency eigenvalue divided by the average inverse eigenvalue, and the paper identifies when the Gram matrix is circulant through stationary kernels on interleaved orbits. The approach stops at the lazy regime and a two-class circulant calculation; its use for the digit orbits is an approximation, and the finite-width failure is empirical rather than a sample-complexity bound.

**Loss decomposition and training dynamics.** [[shen2025training]] splits the training loss under random data augmentation into twirled-prediction error and equivariance error, and measures the latter on three molecular tasks with non-equivariant architectures trained by their standard recipes; Proteína and VoxMol use rotation augmentation while EScAIP does not, and the source notes that the decomposition may not apply to the training loss of a model trained without augmentation but remains valid on held-out loss. It finds that the equivariance error falls to a small share of held-out loss within a few thousand steps and links this to a smoother loss landscape. The approach stops at an empirical measure of the share of loss during training on specific tasks and architectures; it does not compare sample complexity with equivariant models, and it notes that non-equivariant models can still be cheaper per unit of test loss.

**Randomized spectral averaging for subgroup discovery.** [[soleymani2026efficient]] treats a known finite reference group with an unknown bounded-index subgroup and isotropically drawn invariant target. It samples group elements, tests each by a held-out comparison of constrained and unconstrained spectral estimators, and returns a generating set and an exactly invariant estimator in polynomial time, with minimax-optimal finite-dimensional risk. The approach stops at finite groups, bounded index and an isotropy assumption for identifiability; it uses spectral averaging rather than neural training, and does not attain the sharper invariant rate in Sobolev regression.

**Two-step estimation of a maximal Lie symmetry.** [[christie2024symmetry]] estimates the maximal invariant subgroup of a locally compact Lie group by minimizing empirical error over a finite cover of closed connected subgroups on an independent sample, then symmetrizes a local polynomial or local constant base estimator over the selected subgroup. Under Lipschitz-action, measure and locality conditions it attains the known-symmetry rate for each Hölder target, and a separate example shows that the exact maximal subgroup cannot be estimated uniformly at a vanishing Hausdorff rate. The approach stops at nonparametric regression with a local estimator; it is not a network result, and it leaves out non-connected subgroups, local symmetries and the finite-sample cost of splitting the data.
