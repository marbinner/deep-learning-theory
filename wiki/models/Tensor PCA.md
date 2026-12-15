---
type: model
summary: "Recovering a planted rank-one tensor from Gaussian noise, a model in which the gap between what is statistically possible and what a polynomial-time algorithm achieves is two thresholds of one parameter."
home: "[[Model systems]]"
prerequisites: ["[[Random matrix theory]]"]
frameworks: ["[[Computational-statistical gaps]]"]
explains: []
review: draft
---

> [!claim]
> In the spiked tensor model an observed tensor is a planted rank-one signal plus Gaussian noise; for tensors of order three and above the planted vector can be estimated from a signal-to-noise ratio that stays constant as the dimension grows if computation is free, while tensor unfolding, the polynomial-time analogue of PCA, needs a ratio that grows as a power of the dimension.

The **spiked tensor model** is the tensor analogue of the spiked covariance model: a unit vector $v^\star$ is unknown, its $k$-th tensor power is scaled by a signal-to-noise ratio and added to a Gaussian noise tensor, and the task is to recover the vector from the observed tensor. For matrices the same problem is matrix PCA, whose threshold is a constant of the same kind ([[montanari2014statistical]], Section 2). For tensors of order three and above the source of the model shows that the information-theoretic threshold is still a constant, and that tensor unfolding, the natural polynomial-time analogue of PCA, needs a ratio that grows with the dimension ([[montanari2014statistical]], Section 1). The source presents it as the simplest model in which the tradeoff between computational resources and statistical power arises ([[montanari2014statistical]], Section 1), and it is the setting in which that tradeoff is two numbers rather than two asymptotic rates.

## Definition

![[Spiked tensor model]]

The observations are the $d^k$ entries of the tensor, so the model has no sample size in the sense of the rest of the wiki: the limit that the results take is the dimension $d \to \infty$ at a fixed order $k$. The parameter $\beta$ is a global signal-to-noise ratio, normalized so that the noise in the projection of the tensor on a unit vector is of order $\sqrt{k/d}$; it is not the ratio of two entries of the tensor. For $k$ even the planted vector is determined only up to a sign, and the quantity that the results bound is the [[Spike recovery loss]], the squared distance to the planted vector or to its negative.

For $k = 2$ the noise operator norm is the largest eigenvalue of a Gaussian matrix, which concentrates around $2$ ([[montanari2014statistical]], Section 2), and the source presents the model as analogous to the spiked covariance model used to study matrix PCA in high dimensions (Section 1). For $k \ge 3$ the operator norm of the noise tensor is a constant $\mu_k$ of order $\sqrt{k\log k}$, whose value is computed from the analysis of the stationary points of a random function on the sphere ([[montanari2014statistical]], Lemma 2.1, using Auffinger, Ben Arous and Cerny).

## Why theory uses it

**It separates the two thresholds into two numbers.** In a supervised problem a computational-statistical gap compares two sample sizes ([[Computational-statistical gaps]]). Here there is no sample size to compare: the model is a single tensor, and what separates the statistical from the algorithmic regime is the signal-to-noise ratio. The gap is then one inequality between two values of one parameter, with no asymptotic proportion to choose.

**Both thresholds can be computed.** The statistical threshold lies between $\sqrt{k/10}$ and $\mu_k$, where $\mu_k$ is the limiting operator norm of the noise tensor: for every $d\ge 4$, every estimator has expected loss at least $1/32$ when $\beta\le\sqrt{k/10}$, and for $d$ large enough the maximum likelihood estimator attains loss at most $2(\mu_k+s)/\beta$ for every $s>0$ with probability at least $1-2\mathrm{e}^{-d s^2/(16k)}$ when $\beta\ge\mu_k$ ([[montanari2014statistical]], Theorems 1 and 2 and Lemma 2.1). The paper does not prove that the statistical threshold equals the operator norm of the noise tensor. The algorithmic threshold of unfolding is the operator norm of the matricized noise, which is known from random matrix theory ([[montanari2014statistical]], Lemma 3.1). Both are computed, not fitted, and the constants are explicit up to the constant in the loss bound.

> [!notation]
> - $s$ — a positive margin in the loss bound of the maximum likelihood estimator, arbitrary and fixed; the bound is $2(\mu_k+s)/\beta$.

**It keeps only the planted signal and the noise.** Many estimation problems amount to finding a rank-one tensor in noise, and the source names topic modelling, video processing, collaborative filtering with temporal or context information, community detection, spectral hypergraph theory and hypergraph matching as the applications that motivate it ([[montanari2014statistical]], Section 1). The model keeps only the rank-one signal and the noise, so that whatever difficulty it has is not put there by the structure of a particular application.

**It relates the landscape to the failure of local algorithms.** The source recalls the statistical-physics prediction that the random cost function has exponentially many local maxima on the sphere, at values below the operator norm, and guesses that these local maxima keep a local method from converging to a good estimate of the planted vector unless it starts in the basin of that vector; its analysis of power iteration confirms this intuition for the algorithm it studies ([[montanari2014statistical]], Section 2.1 and Section 4).

## What it reproduces

**The statistical threshold is a constant.** The source proves that every estimator has an expected loss of at least a fixed amount when the signal-to-noise ratio is below a constant that depends on the order only, and that the maximum likelihood estimator attains a loss of order one over the ratio once the ratio exceeds a constant of order $\sqrt{k\log k}$.

![[No estimator recovers a spiked tensor below a constant signal-to-noise ratio]]

![[The maximum likelihood estimator of a spiked tensor recovers the spike above a constant signal-to-noise ratio]]

The two statements bound the same threshold from both sides, up to the constants that separate the square root of $k/10$ from $\mu_k$: below it no computation helps, above it computation without a limit succeeds. The lower bound holds for every estimator; the upper bound is the loss of the maximum likelihood estimator. The loss at a ratio of order $\mu_k$ is itself a constant, of order $\mu_k/\beta$; it is only as the ratio grows that the loss tends to zero.

**Tensor unfolding needs a ratio that grows.** The polynomial-time procedure is the one that matricizes the tensor and takes its leading singular vector, and the source proves that it succeeds once the ratio exceeds a power of the dimension, with an exponent that is $1/2$ for tensors of order three and four and grows with the order.

![[Tensor unfolding recovers the spike above a polynomial signal-to-noise ratio]]

The estimate of that theorem is the vectorized planted tensor of order $\lfloor k/2 \rfloor$: for $k = 3$ this is $v^\star$ itself, and in general it is $\operatorname{vec}((v^\star)^{\otimes\lfloor k/2\rfloor})$. For orders from four on, the source's recursive unfolding takes a second matricization to obtain an estimate of $v^\star$ in $\mathbb{R}^d$, and proves that it converges for even $k$ under asymmetric noise ([[montanari2014statistical]], Theorem 5).

**The sharp threshold of unfolding is conjectured, and the gap with it.** The source argues that for odd orders the exponent of the proof is too large, and that unfolding succeeds exactly above the dimension to the power $(k-2)/4$, which is the fourth root for tensors of order three.

![[Tensor unfolding succeeds exactly above the dimension to the power (k minus 2) over 4]]

For tensors of order three under the symmetric noise of the model, Hopkins, Shi and Steurer attain the conjectured rate with a randomized modification of unfolding that rotates the coordinates and splits them into three blocks, not with the plain squarest unfolding.

![[Randomized block unfolding recovers a symmetric order-three spiked tensor above the dimension to the power one quarter]]

With this conjecture the two thresholds of the model are a constant and a fractional power of the dimension, and their ratio is a power of the dimension: the same observation that is recoverable in principle is not recoverable by the efficient procedure below a ratio that grows without bound.

## What it leaves out

**No lower bound for polynomial-time algorithms.** The growing threshold is proved for unfolding, and the source's other algorithms have their own thresholds; the paper does not prove that no polynomial-time algorithm succeeds below the conjectured one. It writes that the gap is "possibly related to a fundamental limitation of computationally tractable estimators for this problem" (Abstract), which is a suggestion and not a theorem. A reader who wants a hardness statement for all efficient algorithms does not get one here.

**The sharp threshold is a conjecture.** Montanari and Richard prove the two-sided threshold at exponent $(k-2)/4$ for even $k$ under asymmetric noise (Theorem 5), and state the threshold for the symmetric noise of the model as a conjecture in Section 4.2, supported by a heuristic argument and by simulations for $k = 3$; for symmetric noise of order three, Hopkins, Shi and Steurer prove the sufficient direction at the same rate with a randomized block unfolding (Theorem 5.17). The proved exponent of Theorem 4 is larger by a factor $d^{1/4}$ when $k$ is odd.

**The maximum likelihood estimator is not computable in general.** The estimator that attains the constant threshold is the exact maximizer of the tensor PCA problem, which the source notes is in general NP hard (Section 1). The constant threshold is therefore a statement about what unbounded computation achieves, not a guarantee for any algorithm that runs in polynomial time.

**No samples, no network, no training.** The model observes one tensor and estimates one vector; it has no sample size, no loss over parameters and no gradient descent. The source's iterative algorithms are power iteration and message passing on the tensor, and its spectral algorithm is a singular value decomposition of a matrix, not training ([[montanari2014statistical]], Sections 3 to 5). The page states the thresholds of the maximum likelihood estimator and of unfolding; the thresholds that the source also derives for power iteration (Section 4) and for approximate message passing (Section 5) are not stated here.

**The asymptotics are in the dimension, with constants that are not explicit.** Theorem 2 holds for $d$ large enough, while Theorem 1 holds for every $d \ge 4$ and Theorem 4 for every $d$. The constant in the loss bound of Theorem 4 depends on $k$ and is not given.

## Relation to other ideas

- **The matrix analogue.** [[Spiked covariance model]] is the model in which the same rank-one signal is observed in a covariance matrix; there the efficient procedure is ordinary PCA, and the tensor model is the case in which the efficient procedure falls short of the statistical threshold ([[montanari2014statistical]], Section 2).
- **Computational-statistical gaps.** [[Computational-statistical gap]] is the property that a problem has when its statistically sufficient sample size is polynomially smaller than what a restricted class of algorithms needs. The tensor model shows the same phenomenon with the signal-to-noise ratio in place of the sample size, and with a specific procedure in place of a class: the comparison is between the maximum likelihood estimator and unfolding.
- **Recovery through factors.** [[Matrix factorization]] recovers a low-rank matrix through its factors, a different parametrization of the same kind of object; the spiked tensor model observes the low-rank object itself, in noise, and asks how strong the signal must be for it to be recoverable.
- **The order of the tensor.** Everything on this page is for a fixed order $k \ge 2$, and the thresholds depend on $k$ through $\mu_k$ and through the exponent $(k-2)/4$. The model says nothing about a tensor whose order grows with the dimension.
