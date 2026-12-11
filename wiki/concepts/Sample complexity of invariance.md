---
type: concept
summary: "How much data a built-in symmetry saves."
home: "[[Architectures]]"
prerequisites: ["[[Kernel ridge regression (definition)]]"]
frameworks: []
models: ["[[Kernel ridge regression]]"]
explains: []
status: partial
review: draft
---

> [!claim]
> A symmetry built into the hypothesis class shrinks the input space to the quotient by the group: for kernel ridge regression of an invariant target, the excess risk can obey the rate of the quotient space, the effective sample size can be multiplied by the group size, and this gain is minimax optimal up to multiplicative constants depending on $\kappa$.

**Sample complexity of invariance** measures how much data a built-in symmetry saves: when the target function does not change under the transformations of a group and the estimator knows the group, how many samples does the problem effectively need? The answer is exact for kernel regression on compact manifolds: a finite group that acts efficiently multiplies the effective sample size by its order — a sample then conveys the information of $|G|$ data points — in general the factor is the product $\frac{\omega_{\dim(\mathcal{M})}/(2\pi)^{\dim(\mathcal{M})}}{\omega_d/(2\pi)^d}\cdot\frac{\mathrm{vol}(\mathcal{M})}{\mathrm{vol}(\mathcal{M}/G)}$ of equation (7) of the source, and a positive-dimensional group also lowers the dimension of the input space, the exponent of the rate. The subject sits between statistics and deep learning: the clean theorems are about kernel ridge regression, and the source [[tahmasebi2023exact]] suggests its kernel results "should be understood as relevant to a range of models", because neural networks in certain regimes behave like kernels.

## Intuition

A $G$-invariant function is a function on the quotient space: [[tahmasebi2023exact]] shows that a smooth $G$-invariant function on $\mathcal{M}$ corresponds to a smooth function on $\mathcal{M}/G$ (Section 4.1). A target with a built-in symmetry therefore has the complexity of a function on the smaller space, and an estimator whose hypothesis class contains only invariant functions spends its samples on that smaller space. Two effects follow, both proved for kernel ridge regression below: the number of samples is multiplied by the group size, because each invariant observation carries the information of every point of its orbit, and the dimension in the exponent of the rate falls to the dimension of the quotient.

The gain is not free of cost. The theorems assume exact invariance; [[bietti2021sample]] extends the analysis to targets stable under small deformations (Section 5), and a target that is invariant only in distribution is a different problem, treated in [[Approximate invariance in Wasserstein distance]].

## The smallest model that shows it

Kernel ridge regression of a $G$-invariant target on the sphere is the setting where the gain is computed in closed form. Decompose the kernel into spherical harmonics of degree $k$: by Lemma 2 of [[bietti2021sample]], the invariant kernel and the plain kernel have the same eigenvalues $\mu_k$, with multiplicity $N(d,k)$ for the plain kernel and $\overline{N}(d,k) = \gamma_d(k) N(d,k)$ for the invariant one, the number of harmonics that survive the projection $S_G$. For every non-identity permutation, the harmonic fractions decay ([[The fraction of invariant harmonics tends to the inverse group size]]), so the effective dimension of the invariant kernel falls by the factor $\nu_d(\ell_n)$, and the excess risk is that of a problem with $n/\nu_d(\ell_n)$ samples. For a cyclic group of translations the gain is $d$; for a block-cyclic group with blocks of size $s$ in $d = sr$ points it is $s^r$, which can be exponential in the dimension for small $s$; for the full symmetric group it is up to $d!$ — but the approach to the asymptotic gain is slow, so the visible saving at a finite sample size depends on how the harmonics decay.

## Formal statement

The first result is the exact rate of kernel ridge regression with an invariant target: the gain of the symmetry is twofold — the effective sample size is multiplied by the group size, and the dimension in the exponent falls to that of the quotient.

> [!notation]
> - $\mu_k$ — the eigenvalue of the integral operator of a dot-product kernel on the sphere at degree $k$; the same for the invariant and the plain kernel.
> - $\Phi_2$ — the set of near-identity permutations of the discrete cube of Proposition 14 of [[bietti2021sample]], the model of small deformations.

![[Invariance multiplies the effective sample size of kernel ridge regression]]

The gain cannot be improved: the same excess risk is achieved by a matching minimax lower bound, up to constants depending on $\kappa$.

![[The sample complexity gain of invariance is minimax optimal]]

The sphere gives the same conclusion by a different route: the invariant kernel has the same eigenvalues as the plain one but fewer harmonics, and its excess risk is that of a problem with $n/\nu_d(\ell_n)$ samples.

![[An invariant kernel acts on more samples than its training set]]

What the harmonic fractions converge to decides the asymptotic size of the gain.

![[The fraction of invariant harmonics tends to the inverse group size]]

## Evidence and limits

The evidence is two proved sources and one numerical study. [[tahmasebi2023exact]] proves the exact rate and its minimax optimality on a compact manifold for a compact Lie group; its examples read the gain off the kernel results for sets ($n\times m!$ effective samples), graphs ($n\times m!$), point clouds ($n\times m!$ samples and a dimension reduction from $3m$ to $3m-6$), images ($n\times m^2$ from pixel shifts), sign flips ($n\times 2^m$) and changes of basis (a dimension reduction by $\dim(G)$). [[bietti2021sample]] proves the sphere result and extends it to targets only stable under small deformations: the set $\Phi_2$ of near-identity permutations of the discrete cube, of size at least $1.714^d$, gives a gain exponential in the dimension when $\eta<0.07$ (the bound of Proposition 14 is stated for $\eta<1/4$). Section 6 of the same paper compares KRR with invariant and plain kernels on synthetic data with 5,000 training samples on the sphere: the permutation-invariant kernel leads to the largest gain among the invariant kernels, and the improvement happens later for blocks of size $s=2$ than for $s=6$, which the paper says is consistent with its decay rates, due to the larger number of cycles.

The limits are the ones of a kernel analysis. The target is exactly invariant and the hypothesis class contains only invariant functions; the bound is for kernel ridge regression, not for a trained network; the inputs are uniform on the manifold or the sphere; the gain is asymptotic in $n$ with a fixed group, and the rate keeps a curse of dimensionality in the quotient dimension. A target that is invariant only approximately, or a network whose symmetry is learned rather than built in, lies outside what these theorems say.

No figure illustrates the statements above: none of the figures of `dlt figures` plots a sample-complexity gain of invariance, and a figure showing what no cited statement says would be original research.

## Relation to other ideas

- [[Equivariant networks]] build the symmetry into the layers; the theorems above quantify what that building-in buys in data. [[bietti2021sample]] asks, as an open question of its discussion, whether one can adapt to general symmetries present in the target, instead of encoding them in the model with an appropriately designed kernel.
- [[Data augmentation theory]] imposes a symmetry on the training data instead of on the hypothesis class; [[tahmasebi2023exact]] notes that the connection between group invariances and data augmentation is addressed in its references [13, 39], which it does not analyze.
- [[Group-invariant target]] is the condition under which every statement above holds; [[Source condition on the target]] is the smoothness condition on the target that sets the exponent of the rate.
- [[Inputs uniform on a compact manifold]] and [[Inputs uniform on the unit sphere]] name the input distributions the theorems use.
- [[Exact invariance in distribution]] and [[Approximate invariance in Wasserstein distance]] describe the weaker conditions under which augmentation, rather than a built-in symmetry, recovers part of the gain.